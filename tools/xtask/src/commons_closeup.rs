//! The close-up match evidence a round carries before its hand-in
//! (docs/ASSET_STUDIO_GUIDE.md "Close-up match before hand-in").
//!
//! The owner, 2026-12-03: "Stop treating submit as done. Start from existing
//! parts where they truly match, but within your capabilities you must improve
//! materials, geometry, or lighting until close-up crops align with the
//! reference, then submit." Rounds went from one acceptable picture straight to
//! the hand-in, and nothing sent one back for lacking a close-up comparison.
//!
//! A round's author writes `round<N>-closeup.json` with
//! `tools/studio/closeup-crops.mjs` (the same rules, `problemsOf`); Evani.App
//! keeps it beside the round's bundle as `paths.closeup`, its crop pictures
//! beside it by the plain names the evidence gives. `commons pack` (and so the
//! build's preflight, and fold's dry run) checks it:
//!
//! - **required** for a bundle with `closeup_required: true` (Evani.App sets it
//!   for rounds started under the rule) or a pack run with `--require-closeup`:
//!   no evidence, or evidence that breaks a rule, is refused `no-closeup`
//!   (final: the round goes back to its author to complete);
//! - **optional** otherwise: rounds handed in before the rule (queued on disk)
//!   have no evidence and pack exactly as before; evidence that is present is
//!   still checked;
//! - never part of the package: the content hash is the same with or without it.
//!   The proof names it (`closeup`: outcome, crop count, verdicts) for the
//!   reviewer, the audit and the column's events.

use crate::commons::sha_hex;
use crate::commons_outcome::Outcome;
use crate::commons_pack::Bundle;
use serde_json::{Value, json};
use std::path::Path;

pub const FORMAT: &str = "evani-closeup/1";
pub const MIN_CROPS: usize = 3;
pub const MAX_CROPS: usize = 5;
const LINE_MAX: usize = 200;
const REGION_MAX: usize = 80;
const LIST_MAX: usize = 12;
const MIN_BOX: u64 = 16;
const COVERS: [&str; 2] = ["material", "detail"];
const VERDICTS: [&str; 3] = ["match", "close", "differs"];
const OUTCOMES: [&str; 2] = ["matched", "best-effort"];

fn hex64(v: &Value) -> Option<String> {
    v.as_str().map(str::to_ascii_lowercase).filter(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
}

fn plain(name: &str) -> bool {
    !name.trim().is_empty() && !name.contains(['/', '\\', ':']) && name != "." && name != ".."
}

fn line(p: &mut Vec<String>, at: &str, v: &Value, max: usize, required: bool) {
    match v {
        Value::Null => {
            if required {
                p.push(format!("{at} is missing"));
            }
        }
        Value::String(s) if s.is_empty() && !required => {}
        Value::String(s) if !s.trim().is_empty() => {
            if s.contains(['\r', '\n']) {
                p.push(format!("{at} is more than one line"));
            }
            let n = s.chars().count();
            if n > max {
                p.push(format!("{at} is {n} characters (at most {max})"));
            }
        }
        _ => p.push(format!("{at} is not text")),
    }
}

fn lines(p: &mut Vec<String>, at: &str, v: &Value, min: usize) -> usize {
    let Some(list) = v.as_array() else {
        if v.is_null() {
            if min > 0 {
                p.push(format!("{at} is missing"));
            }
        } else {
            p.push(format!("{at} is not a list"));
        }
        return 0;
    };
    if list.len() < min {
        p.push(format!("{at} has {} line(s) (at least {min})", list.len()));
    }
    if list.len() > LIST_MAX {
        p.push(format!("{at} has {} lines (at most {LIST_MAX})", list.len()));
    }
    for (i, x) in list.iter().enumerate() {
        line(p, &format!("{at} line {}", i + 1), x, LINE_MAX, true);
    }
    list.len()
}

fn bbox(p: &mut Vec<String>, at: &str, v: &Value) {
    let nums: Option<Vec<u64>> = v.as_array().filter(|a| a.len() == 4).and_then(|a| a.iter().map(Value::as_u64).collect());
    match nums {
        None => p.push(format!("{at} is not [x, y, w, h] in whole pixels")),
        Some(b) if b[2] < MIN_BOX || b[3] < MIN_BOX => p.push(format!("{at} is {}x{} px (a close-up is at least {MIN_BOX}x{MIN_BOX})", b[2], b[3])),
        Some(_) => {}
    }
}

/// Every problem with one evidence record (empty: clean), worded as
/// `closeup-crops.mjs` words them. `dir`: where its crop files lie (each is
/// checked by its SHA-256); `picture_sha`: the round's own picture.
pub fn problems(ev: &Value, dir: Option<&Path>, picture_sha: Option<&str>) -> Vec<String> {
    let mut p = Vec::new();
    if !ev.is_object() {
        return vec!["the close-up evidence is not a JSON object".into()];
    }
    if ev["format"].as_str() != Some(FORMAT) {
        p.push(format!("format is {} (it must be \"{FORMAT}\")", ev["format"]));
    }
    if ev["round"].as_u64().is_none_or(|n| n < 1) {
        p.push("round is not a round number".into());
    }
    if ev.get("picture").is_some_and(|v| !v.is_null() && !v.as_str().is_some_and(plain)) {
        p.push("picture is not a plain file name".into());
    }
    for k in ["picture_sha256", "reference_sha256"] {
        if hex64(&ev[k]).is_none() {
            p.push(format!("{k} is not 64 hex digits"));
        }
    }
    if let (Some(said), Some(want)) = (hex64(&ev["picture_sha256"]), picture_sha)
        && !said.eq_ignore_ascii_case(want)
    {
        let short: String = want.chars().take(12).collect();
        p.push(format!("the crops were cut from another picture ({}) than the round's ({short}): cut them again from this round's picture", &said[..12]));
    }
    let crops = ev["crops"].as_array();
    match crops {
        None => p.push(format!("crops is missing ({MIN_CROPS} to {MAX_CROPS} close-up crops)")),
        Some(crops) => {
            if !(MIN_CROPS..=MAX_CROPS).contains(&crops.len()) {
                p.push(format!("crops has {} crop(s) ({MIN_CROPS} to {MAX_CROPS})", crops.len()));
            }
            let mut files = std::collections::BTreeSet::new();
            for (i, c) in crops.iter().enumerate() {
                let at = format!("crop {}", i + 1);
                if !c.is_object() {
                    p.push(format!("{at} is not an object"));
                    continue;
                }
                line(&mut p, &format!("{at} region"), &c["region"], REGION_MAX, true);
                if !c["covers"].as_str().is_some_and(|s| COVERS.contains(&s)) {
                    p.push(format!("{at} covers is {} (material or detail)", c["covers"]));
                }
                bbox(&mut p, &format!("{at} reference_box"), &c["reference_box"]);
                bbox(&mut p, &format!("{at} render_box"), &c["render_box"]);
                if !c["verdict"].as_str().is_some_and(|s| VERDICTS.contains(&s)) {
                    p.push(format!("{at} verdict is {} (match, close or differs)", c["verdict"]));
                }
                line(&mut p, &format!("{at} note"), &c["note"], LINE_MAX, false);
                let file = c["file"].as_str().filter(|f| plain(f));
                match file {
                    None => p.push(format!("{at} file is not a plain file name beside the evidence")),
                    Some(f) if !files.insert(f.to_string()) => p.push(format!("{at} file {f} is used by another crop")),
                    Some(_) => {}
                }
                match hex64(&c["sha256"]) {
                    None => p.push(format!("{at} sha256 is not 64 hex digits")),
                    Some(want) => {
                        if let (Some(dir), Some(f)) = (dir, file) {
                            match std::fs::read(dir.join(f)) {
                                Err(_) => p.push(format!("{at} file {f} is not there")),
                                Ok(bytes) if sha_hex(&bytes) != want => p.push(format!("{at} file {f} is not the crop the evidence names (its SHA-256 differs)")),
                                Ok(_) => {}
                            }
                        }
                    }
                }
            }
            if !crops.is_empty() && !crops.iter().any(|c| c["covers"] == "material") {
                p.push("no crop covers a main material (covers: material)".into());
            }
            if !crops.is_empty() && !crops.iter().any(|c| c["covers"] == "detail") {
                p.push("no crop covers the most detailed part (covers: detail)".into());
            }
        }
    }
    lines(&mut p, "changes", &ev["changes"], 1);
    lines(&mut p, "reused", &ev["reused"], 0);
    let differs = crops.is_some_and(|c| c.iter().any(|c| c["verdict"] == "differs"));
    let outcome = ev["outcome"].as_str().filter(|o| OUTCOMES.contains(o));
    if outcome.is_none() {
        p.push(format!("outcome is {} (matched or best-effort)", ev["outcome"]));
    }
    let rest = lines(&mut p, "remaining_differences", &ev["remaining_differences"], 0);
    if outcome == Some("matched") && differs {
        p.push("outcome is matched but a crop still differs: keep improving, or hand in as best-effort with what still differs".into());
    }
    if (outcome == Some("best-effort") || differs) && rest == 0 {
        p.push("remaining_differences is empty: name what still differs from the reference".into());
    }
    if outcome == Some("best-effort") {
        line(&mut p, "stopped_because", &ev["stopped_because"], LINE_MAX, true);
    }
    p
}

fn refuse(round: &str, block: &str, why: String) -> Outcome {
    Outcome::no(
        "no-closeup",
        format!("round {round} of {block} {why}: the round goes back to its author to compare 3 to 5 close-up crops with the reference and improve until they match (docs/ASSET_STUDIO_GUIDE.md \"Close-up match before hand-in\")"),
    )
}

/// The bundle's close-up evidence, checked: `Ok(None)` when it has none and
/// none is required, `Ok(Some(summary))` when it passes, `Err(no-closeup)`
/// otherwise. `require`: the pack run's `--require-closeup`.
pub fn check(b: &Bundle, require: bool, picture_sha: &str) -> Result<Option<Value>, Outcome> {
    let required = require || b.v["closeup_required"].as_bool() == Some(true);
    let round = b.text(&["round"]).unwrap_or("?");
    let block = b.text(&["block"]).unwrap_or("?");
    let Some(file) = b.path("closeup")? else {
        return if required { Err(refuse(round, block, "was handed in without close-up match evidence (paths.closeup)".into())) } else { Ok(None) };
    };
    let text = match std::fs::read_to_string(&file) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(refuse(round, block, format!("names close-up evidence {} that is not there", file.display()))),
        Err(e) => return Err(Outcome::no("error", format!("the round's close-up evidence {} can't be read ({e}): write the round's files out again, then pack again", file.display()))),
    };
    let ev: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let found = problems(&ev, Some(&b.dir), Some(picture_sha));
    if !found.is_empty() {
        return Err(refuse(round, block, format!("has close-up evidence that is refused ({})", found.join("; "))));
    }
    let verdicts: Vec<&str> = ev["crops"].as_array().into_iter().flatten().filter_map(|c| c["verdict"].as_str()).collect();
    Ok(Some(json!({
        "format": FORMAT,
        "outcome": ev["outcome"],
        "crops": verdicts.len(),
        "verdicts": verdicts,
        "evidence_sha256": sha_hex(text.as_bytes()),
        "remaining_differences": ev["remaining_differences"].as_array().map_or(0, Vec::len),
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn good() -> Value {
        let crop = |covers: &str, i: u32| json!({ "region": format!("part {i}"), "covers": covers, "reference_box": [0, 0, 32, 32], "render_box": [10, 10, 48, 48], "file": format!("round4-crop{i}.png"), "sha256": "a".repeat(64), "verdict": "match" });
        json!({
            "format": FORMAT, "round": 4, "picture": "round4.png", "picture_sha256": "b".repeat(64), "reference_sha256": "c".repeat(64),
            "crops": [crop("material", 1), crop("material", 2), crop("detail", 3)],
            "changes": ["Raised the mortar joints 2 mm"], "outcome": "matched",
        })
    }

    #[test]
    fn a_good_record_is_clean_and_each_rule_is_named() {
        assert_eq!(problems(&good(), None, Some(&"b".repeat(64))), Vec::<String>::new());
        let with = |f: &dyn Fn(&mut Value)| {
            let mut v = good();
            f(&mut v);
            problems(&v, None, None).join("; ")
        };
        assert!(with(&|v| v["crops"].as_array_mut().unwrap().truncate(2)).contains("2 crop(s) (3 to 5)"));
        assert!(with(&|v| v["crops"][2]["covers"] = json!("material")).contains("no crop covers the most detailed part"));
        assert!(with(&|v| v["crops"][0]["verdict"] = json!("ok")).contains("crop 1 verdict"));
        assert!(with(&|v| v["crops"][0]["render_box"] = json!([0, 0, 8, 8])).contains("8x8 px"));
        assert!(with(&|v| v["crops"][1]["file"] = json!("../x.png")).contains("crop 2 file is not a plain file name"));
        assert!(with(&|v| v["changes"] = json!([])).contains("changes has 0 line(s)"));
        assert!(with(&|v| v["changes"] = json!(["a\nb"])).contains("more than one line"));
        assert!(with(&|v| v["crops"][0]["verdict"] = json!("differs")).contains("outcome is matched but a crop still differs"));
        let be = with(&|v| {
            v["crops"][0]["verdict"] = json!("differs");
            v["outcome"] = json!("best-effort");
        });
        assert!(be.contains("remaining_differences is empty") && be.contains("stopped_because is missing"), "{be}");
        assert_eq!(
            with(&|v| {
                v["crops"][0]["verdict"] = json!("differs");
                v["outcome"] = json!("best-effort");
                v["remaining_differences"] = json!(["Mortar crop still 8% too light"]);
                v["stopped_because"] = json!("round 6 of 6");
            }),
            ""
        );
        assert!(problems(&good(), None, Some(&"d".repeat(64))).join("; ").contains("another picture"));
        assert_eq!(problems(&Value::Null, None, None), vec!["the close-up evidence is not a JSON object".to_string()]);
    }

    #[test]
    fn the_rules_match_the_authors_tool() {
        // One set of rules, two copies: the numbers in closeup-crops.mjs are these.
        let tool = std::fs::read_to_string(crate::workspace_root().join("tools/studio/closeup-crops.mjs")).unwrap();
        for (name, n) in [("MIN_CROPS", MIN_CROPS), ("MAX_CROPS", MAX_CROPS), ("LINE_MAX", LINE_MAX), ("REGION_MAX", REGION_MAX), ("LIST_MAX", LIST_MAX)] {
            assert!(tool.contains(&format!("export const {name} = {n};")), "closeup-crops.mjs {name} is not {n}");
        }
        assert!(tool.contains(&format!("export const MIN_BOX = {MIN_BOX};")));
        assert!(tool.contains(&format!("export const FORMAT = \"{FORMAT}\";")));
    }
}
