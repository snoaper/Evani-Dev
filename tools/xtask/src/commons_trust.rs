//! Evani.commons: trusted models replace the server's scoring (docs/EVANI_COMMONS.md
//! section 4, docs/EVANI_COMMONS_SUBMIT.md, DECISIONS.md "Trusted models replace server
//! scoring" and "The reviewer is what must be trusted; certified reference prompts").
//!
//! A version is packed only when it is CERTIFIED (tab 1.5.89): the model that REVIEWED the
//! round (`--reviewer-model`, the tab's own record of its reviewer helper) is on the one
//! allowlist, whoever authored it (`--author-model` is recorded, never required: the owner,
//! 2026-11-17, "It doesn't matter who builds the model. It's that at least those models are
//! reviewed by these ones that we identify"), and it was scored against the item's CERTIFIED
//! reference prompt (`--prompt-id`, `--prompt-version`, `--prompt-sha256`, Evani.app's) and its
//! LOCKED reference image (`--reference` with `--locked-sha256`). Anything else is an own
//! version and stays local. Nothing is ever published without the owner's approval on the
//! website; this never approves.
//!
//! `commons submission <folder>` is the check Evani.App's submit tool runs before it uploads a
//! package as pending the owner's approval: it verifies the package and prints the submission
//! record (`evani-commons-submission/1`, with the trust block v2), or refuses with the reason.
//!
//! The allowlist is ONE file, `tools/evani-commons-tab/trusted-models.js` (the tab loads
//! it as a script); this module reads the JSON object in it from the workspace when it runs.

use serde_json::{Value, json};
use std::path::Path;

/// The one list, read from the workspace at run time (not built in: the engine pack carries no tab files).
const LIST_PATH: &str = "tools/evani-commons-tab/trusted-models.js";
const MARK: &str = "EVANI_TRUSTED_MODELS =";

#[derive(Debug, Clone, PartialEq)]
pub struct Trusted {
    pub provider: String,
    pub family: String,
    pub name: String,
    /// The lowest trusted version; empty: every version of the family.
    pub min: Vec<u32>,
}

/// The allowlist's JSON object, cut out of the tab's script.
fn json_of(src: &str) -> Result<Value, String> {
    let at = src.find(MARK).ok_or("trusted-models.js: no `EVANI_TRUSTED_MODELS =`")?;
    let rest = &src[at + MARK.len()..];
    let open = rest.find('{').ok_or("trusted-models.js: no `{` after `EVANI_TRUSTED_MODELS =`")?;
    let close = rest.find("\n};").ok_or("trusted-models.js: the object must end with `};` on its own line")?;
    if close < open {
        return Err("trusted-models.js: the object must end with `};` on its own line".into());
    }
    serde_json::from_str(&rest[open..=close + 1]).map_err(|e| format!("trusted-models.js: its object is not strict JSON: {e}"))
}

fn version_of(s: &str) -> Result<Vec<u32>, String> {
    let s = s.trim();
    if s.is_empty() {
        return Ok(Vec::new());
    }
    s.split('.').map(|p| p.parse::<u32>().map_err(|_| format!("trusted-models.js: version `{s}` is not major.minor"))).collect()
}

/// The allowlist from a script's text (the tests give their own).
pub fn parse(src: &str) -> Result<Vec<Trusted>, String> {
    let v = json_of(src)?;
    let models = v["models"].as_array().ok_or("trusted-models.js: `models` must be a list")?;
    let mut out = Vec::new();
    for m in models {
        let s = |k: &str| m[k].as_str().map(str::to_string).ok_or_else(|| format!("trusted-models.js: every model needs `{k}` (a string)"));
        let provider = s("provider")?;
        if provider != "anthropic" && provider != "openai" {
            return Err(format!("trusted-models.js: provider `{provider}`: only anthropic and openai are trusted providers"));
        }
        let family = s("family")?;
        if family.is_empty() || !family.bytes().all(|b| b.is_ascii_lowercase()) {
            return Err(format!("trusted-models.js: family `{family}`: lower-case letters only"));
        }
        out.push(Trusted { provider, family, name: s("name")?, min: version_of(&s("min")?)? });
    }
    if out.is_empty() {
        return Err("trusted-models.js: the list is empty".into());
    }
    Ok(out)
}

/// The repository's allowlist.
pub fn list() -> Result<Vec<Trusted>, String> {
    let p = crate::workspace_root().join(LIST_PATH);
    let src = std::fs::read_to_string(&p).map_err(|e| format!("the trusted-model list {}: {e} (Evani.commons packs only rounds made and scored by the models it lists)", p.display()))?;
    parse(&src)
}

fn words(list: &[Trusted]) -> String {
    list.iter()
        .map(|t| {
            if t.min.is_empty() {
                format!("{} (any version)", t.name)
            } else {
                format!("{} {} or newer", t.name, t.min.iter().map(u32::to_string).collect::<Vec<_>>().join("."))
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Is this model name on the list? The same reading as the tab's certify.js `tmTrustOf`:
/// the family word, then the run of numbers right after it (else right before it),
/// compared part by part; a date-like number (1000 or more) ends the run.
pub fn trust_of(model: &str, list: &[Trusted]) -> Result<Trusted, String> {
    let raw = model.trim();
    if raw.is_empty() {
        return Err("no model recorded".into());
    }
    let mut spaced = String::new();
    let mut prev: Option<char> = None;
    for c in raw.to_lowercase().replace('@', " ").chars() {
        if let Some(p) = prev
            && ((p.is_ascii_lowercase() && c.is_ascii_digit()) || (p.is_ascii_digit() && c.is_ascii_lowercase()))
        {
            spaced.push(' ');
        }
        spaced.push(c);
        prev = Some(c);
    }
    let toks: Vec<&str> = spaced.split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.')).filter(|t| !t.is_empty()).collect();
    let Some(fi) = toks.iter().position(|t| list.iter().any(|x| x.family == *t)) else {
        return Err(format!("model {raw} isn't on the trusted list ({})", words(list)));
    };
    let t = list.iter().find(|x| x.family == toks[fi]).cloned().ok_or("unreachable")?;
    let is_num = |s: &str| !s.is_empty() && s.split('.').all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    let run = |forward: bool| -> Vec<u32> {
        let mut out: Vec<u32> = Vec::new();
        let mut i = fi as i64 + if forward { 1 } else { -1 };
        while i >= 0 && (i as usize) < toks.len() && is_num(toks[i as usize]) {
            let parts: Vec<u32> = toks[i as usize].split('.').filter_map(|p| p.parse().ok()).collect();
            if parts.iter().any(|n| *n >= 1000) {
                break;
            }
            if forward {
                out.extend(parts);
            } else {
                let mut p = parts;
                p.extend(out);
                out = p;
            }
            i += if forward { 1 } else { -1 };
        }
        out
    };
    let mut ver = run(true);
    if ver.is_empty() {
        ver = run(false);
    }
    ver.truncate(3);
    if t.min.is_empty() {
        return Ok(t);
    }
    let min_words = t.min.iter().map(u32::to_string).collect::<Vec<_>>().join(".");
    if ver.is_empty() {
        return Err(format!("model {raw}: its version is unknown, so it can't count ({} {min_words} or newer)", t.name));
    }
    let cmp = (0..ver.len().max(t.min.len())).map(|i| ver.get(i).copied().unwrap_or(0).cmp(&t.min.get(i).copied().unwrap_or(0))).find(|o| o.is_ne());
    if cmp == Some(std::cmp::Ordering::Less) {
        return Err(format!("model {raw} is older than {} {min_words} (trusted: {})", t.name, words(list)));
    }
    Ok(t)
}

/// The item's certified reference prompt, as Evani.app's card names it.
#[derive(Debug, Clone, PartialEq)]
pub struct PromptRef {
    pub id: String,
    pub version: u32,
    pub sha256: String,
}

fn is_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

impl PromptRef {
    /// From the three export arguments (all three or none).
    pub fn from_parts(id: Option<String>, version: Option<String>, sha256: Option<String>) -> Result<Option<PromptRef>, String> {
        match (id, version, sha256) {
            (None, None, None) => Ok(None),
            (Some(id), Some(v), Some(sha)) => {
                let id = id.trim().to_string();
                if id.is_empty() || id.len() > 160 || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b"._:@/-".contains(&b)) {
                    return Err(format!("--prompt-id `{id}`: the certified prompt id exactly as the item card gives it (letters, digits, . _ : @ / -)"));
                }
                let version = v.trim().parse::<u32>().ok().filter(|n| *n >= 1).ok_or_else(|| format!("--prompt-version {v}: a whole number, 1 or more"))?;
                let sha256 = sha.trim().to_ascii_lowercase();
                if !is_hex64(&sha256) {
                    return Err(format!("--prompt-sha256 {sha}: 64 hex digits"));
                }
                Ok(Some(PromptRef { id, version, sha256 }))
            }
            _ => Err("--prompt-id, --prompt-version and --prompt-sha256 go together (the item's certified reference prompt, as the tab's packer brief gives them)".into()),
        }
    }
}

/// The longest reference prompt Evani.app takes, in characters (its own refusal text; the tab's check is commons-text-limits.mjs).
pub const REFERENCE_PROMPT_MAX: usize = 1500;

/// Why a round is not certified (an own version, never packed for Evani.app), or None.
/// Only the reviewer's model must be trusted; the author's is recorded, never checked here.
/// A reference prompt over Evani.app's limit is refused here too, before anything is packed.
pub fn certify_problem(reviewer_model: &str, prompt: Option<&PromptRef>, prompt_text: &str, locked_sha256: Option<&str>, reference_given: bool, list: &[Trusted]) -> Option<String> {
    let own = |why: String| Some(format!("commons export refused: an own version, not certified: {why}. Only a round reviewed by a trusted model (tools/evani-commons-tab/trusted-models.js), whoever made it, against the item's certified reference prompt and locked reference image is packed for Evani.app; this one stays in the project"));
    if let Err(why) = trust_of(reviewer_model, list) {
        return own(format!("reviewer: {why}"));
    }
    if prompt.is_none() {
        return own("no certified reference prompt (--prompt-id, --prompt-version, --prompt-sha256 from Evani.app's item card)".into());
    }
    if prompt_text.trim().is_empty() {
        return own("no reference prompt text (--reference-prompt: the certified prompt's words)".into());
    }
    // Evani.app takes a reference prompt of plain text, at most 1500 characters (tools/studio/commons-text-limits.mjs);
    // a longer one is refused at the send and the column lands on the owner's Attention list (Gothic Cloud layers, 1,603).
    let n = prompt_text.trim().chars().count();
    if n > REFERENCE_PROMPT_MAX {
        return Some(format!("commons export refused: the reference prompt is {n} characters and Evani.app takes plain text of 40 to {REFERENCE_PROMPT_MAX} characters. Shorten the item's wording in catalog/procedural/ref_classes.json (then node tools/procedural/gen_ref_classes.mjs) and make the reference again; nothing was packed"));
    }
    if !reference_given {
        return own("no reference picture (--reference): a certified round is scored against the item's locked reference image".into());
    }
    if locked_sha256.is_none() {
        return own("no locked reference image (--locked-sha256 from Evani.app's item card)".into());
    }
    None
}

// ---------- the submission record (what Evani.App's submit tool uploads as pending approval) ----------

fn s_of<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}

/// The pending-approval submission record of a verified package, or why it can't be submitted.
pub fn submission_of(dir: &Path, list: &[Trusted]) -> Result<Value, String> {
    let p = crate::commons::verify(dir)?;
    let m = &p.manifest;
    let (score, reference) = (&m["score"], &m["reference"]);
    let no = |why: String| -> Result<Value, String> { Err(format!("commons submission refused: {why}. Nothing is uploaded; only a round reviewed by a trusted model against the item's certified prompt and locked reference goes to Evani.app, and it waits for the owner's approval there")) };
    if m["local_only"].as_bool() == Some(true) {
        return no("it was packed with --local-only (for this project's Load in Evani.dev): a local pack is never sent".into());
    }
    if score["independent"].as_bool() != Some(true) {
        return no("the score is not an independent review".into());
    }
    let reviewer = s_of(score, "reviewer_model");
    let rt = match trust_of(reviewer, list) {
        Ok(t) => t,
        Err(why) => return no(format!("reviewer: {why}")),
    };
    let reviewer_thread = s_of(score, "reviewer_thread");
    if reviewer_thread.is_empty() {
        return no("the package names no reviewer helper thread (score.reviewer_thread): Evani.App can't confirm the reviewer's model from its own session".into());
    }
    let prompt = PromptRef::from_parts(
        reference["prompt_id"].as_str().map(str::to_string),
        reference["prompt_version"].as_u64().map(|v| v.to_string()),
        reference["prompt_sha256"].as_str().map(str::to_string),
    )
    .map_err(|e| format!("commons submission refused: the package's reference prompt: {e}"))?;
    let Some(prompt) = prompt else {
        return no("the package names no certified reference prompt (reference.prompt_id, prompt_version, prompt_sha256)".into());
    };
    let ref_sha = s_of(reference, "sha256").to_ascii_lowercase();
    if !is_hex64(&ref_sha) || reference["locked"].as_bool() != Some(true) {
        return no("the package's reference is not the item's locked reference image (reference.locked)".into());
    }
    let author = s_of(score, "author_model");
    let at = trust_of(author, list).ok();
    let asset = &m["asset"];
    let item = format!("{}@{}", s_of(asset, "key"), s_of(asset, "style"));
    Ok(json!({
        "format": "evani-commons-submission/1",
        "state": "pending-approval",
        "approval": "owner",
        "folder": dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        "content_hash": p.content_hash,
        "item": item,
        "column": m["version"]["column"],
        "round": m["version"]["round"],
        "trust": {
            "v": 2, "certified": true, "rule": "reviewer-trusted", "policy": "trusted-models/1",
            "reviewer_model": reviewer, "reviewer_provider": rt.provider, "reviewer_model_source": "package", "reviewer_thread": reviewer_thread,
            "author_model": if author.is_empty() { "unknown" } else { author }, "author_provider": at.as_ref().map(|t| t.provider.clone()).unwrap_or_default(),
            "author_trusted": at.is_some(), "author_thread": s_of(score, "author_thread"),
            "prompt_id": prompt.id, "prompt_version": prompt.version, "prompt_sha256": prompt.sha256,
            "reference_sha256": ref_sha, "reference_locked": true,
            "approval": "owner", "round": m["version"]["round"],
        },
    }))
}

/// [`submission_of`] plus the check the library build depends on: the package imports at its own
/// engine commit (`commons importable`), so a version the library can't take in is never sent.
pub fn submission_checked(root: &Path, dir: &Path, list: &[Trusted]) -> Result<Value, String> {
    // A kept-local version (`commons keep-local`) is never sent as if it were a reviewed round.
    if let Some(m) = std::fs::read_to_string(dir.join("commons.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
        let block = format!("{}@{}", m["asset"]["key"].as_str().unwrap_or("?"), m["asset"]["style"].as_str().unwrap_or("?"));
        let version: String = m["content_hash"].as_str().unwrap_or("").trim_start_matches("sha256:").chars().take(12).collect();
        let kept = if m["kept_local"] == json!(true) { Some(crate::commons_keep::refusal(&block, &json!({ "version": version, "reason": "the package says it is a kept copy" }))) } else { crate::commons_keep::is_kept(root, &block, &version) };
        // An own-copy version (`commons own-copy`) is never sent either: a package that says so,
        // or one whose version is a recorded own-copy row's.
        let says_own = m["own_copy"] == json!(true) || [&m["source"], &m["version"]["source"]].iter().any(|s| s.as_str() == Some(crate::commons_own::SOURCE));
        let kept = kept.or_else(|| if says_own { Some(crate::commons_own::refusal(&block, &version)) } else { crate::commons_own::is_own(root, &block, &version) });
        if let Some(no) = kept {
            return Err(format!("commons submission refused: {}. Nothing is uploaded", no.words().unwrap_or("a kept-local or own-copy version is never sent")));
        }
    }
    let mut rec = submission_of(dir, list).map_err(|e| {
        if e.starts_with("commons submission refused") { e } else { format!("commons submission refused: {}. Nothing is uploaded", e.replace('\n', " ")) }
    })?;
    let i = crate::commons::importable(root, dir, None).map_err(|e| {
        // one line: Evani.App reads the first line after "commons submission refused:"
        let e = e.replace("\n  ", "; ").replace('\n', " ");
        format!("commons submission refused: it would not import ({e}). Nothing is uploaded; a version the library build can't take in is never sent")
    })?;
    rec["import"] = json!({ "importable": true, "at": i.at, "files": i.written.len() + i.already.len() });
    Ok(rec)
}

/// `cargo xtask commons submission <folder> [--write] [--json]`: the check, the record printed (and
/// written beside the package as `<folder>.submission.json` with `--write`). Never uploads.
pub fn cmd_submission(root: &Path, rest: &[String]) -> Result<(), String> {
    let dir = rest.iter().find(|a| !a.starts_with("--")).ok_or("commons submission <package folder> [--write] [--json]")?;
    let dir = Path::new(dir);
    let rec = submission_checked(root, dir, &list()?)?;
    let text = serde_json::to_string_pretty(&rec).map_err(|e| e.to_string())?;
    let (write, as_json) = (rest.iter().any(|a| a == "--write"), rest.iter().any(|a| a == "--json"));
    if write {
        let name = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let at = dir.with_file_name(format!("{name}.submission.json"));
        std::fs::write(&at, format!("{text}\n")).map_err(|e| format!("{}: {e}", at.display()))?;
        if !as_json {
            println!("commons submission: {} (pending the owner's approval once uploaded; nothing was uploaded)", at.display());
        }
    }
    if as_json {
        println!("{}", serde_json::to_string(&rec).map_err(|e| e.to_string())?);
    } else if !write {
        println!("{text}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_one_list_is_the_owners_default() {
        let l = list().unwrap();
        let names: Vec<(String, String, Vec<u32>)> = l.iter().map(|t| (t.provider.clone(), t.family.clone(), t.min.clone())).collect();
        assert_eq!(
            names,
            vec![
                ("anthropic".into(), "opus".into(), vec![5, 5]),
                ("anthropic".into(), "fable".into(), vec![5, 1]),
                ("openai".into(), "sol".into(), vec![6, 1]),
                ("openai".into(), "astra".into(), vec![]),
            ]
        );
    }

    #[test]
    fn trusted_models_pass_and_others_do_not() {
        let l = list().unwrap();
        for ok in ["claude-opus-5-5", "Opus 5.5 xhigh", "opus@5.5", "Opus 6", "claude-opus-5-5-20261101", "Fable 5.2", "fable@5.1", "gpt-6.1-sol", "Sol 6.1 high", "gpt-7-sol", "Astra", "gpt-6-astra"] {
            assert!(trust_of(ok, &l).is_ok(), "{ok}: {:?}", trust_of(ok, &l));
        }
        for no in ["", "unknown", "opus-xhigh", "Opus 5.4", "claude-opus-5-0", "Fable 5.0", "gpt-6.0-sol", "claude-sonnet-5-5", "Haiku 5", "gemini-3-pro", "gpt-6.1-terra"] {
            assert!(trust_of(no, &l).is_err(), "{no} passed");
        }
        assert!(trust_of("opus-xhigh", &l).unwrap_err().contains("version is unknown"));
    }

    fn pr() -> PromptRef {
        PromptRef { id: "geometry-cone@photoreal/prompt".into(), version: 2, sha256: "a".repeat(64) }
    }

    #[test]
    fn only_the_reviewer_must_be_trusted_and_the_certified_prompt_and_lock_are_needed() {
        let l = list().unwrap();
        let (p, lock) = (pr(), "b".repeat(64));
        // the author is never checked here: certify_problem has no author argument at all
        assert_eq!(certify_problem("gpt-6.1-sol", Some(&p), "words", Some(&lock), true, &l), None);
        let e = certify_problem("claude-sonnet-5-5", Some(&p), "words", Some(&lock), true, &l).unwrap();
        assert!(e.contains("reviewer:") && e.contains("isn't on the trusted list"), "{e}");
        let e = certify_problem("gpt-6.1-sol", None, "words", Some(&lock), true, &l).unwrap();
        assert!(e.contains("no certified reference prompt"), "{e}");
        let e = certify_problem("gpt-6.1-sol", Some(&p), " ", Some(&lock), true, &l).unwrap();
        assert!(e.contains("no reference prompt text"), "{e}");
        let e = certify_problem("gpt-6.1-sol", Some(&p), "words", Some(&lock), false, &l).unwrap();
        assert!(e.contains("no reference picture"), "{e}");
        let e = certify_problem("gpt-6.1-sol", Some(&p), "words", None, true, &l).unwrap();
        assert!(e.contains("no locked reference image"), "{e}");
    }

    #[test]
    fn the_prompt_arguments_go_together_and_are_checked() {
        let s = |v: &str| Some(v.to_string());
        assert_eq!(PromptRef::from_parts(None, None, None), Ok(None));
        assert_eq!(PromptRef::from_parts(s("geometry-cone@photoreal/prompt"), s("2"), s(&"A".repeat(64))).unwrap(), Some(pr()));
        assert!(PromptRef::from_parts(s("x/prompt"), None, None).unwrap_err().contains("go together"));
        assert!(PromptRef::from_parts(s("x/prompt"), s("0"), s(&"a".repeat(64))).unwrap_err().contains("1 or more"));
        assert!(PromptRef::from_parts(s("x/prompt"), s("1"), s("abc")).unwrap_err().contains("64 hex"));
        assert!(PromptRef::from_parts(s("x prompt;rm"), s("1"), s(&"a".repeat(64))).unwrap_err().contains("--prompt-id"));
    }

    #[test]
    fn a_broken_list_is_refused_in_plain_words() {
        assert!(parse("const X = 1;").unwrap_err().contains("EVANI_TRUSTED_MODELS"));
        let bad = "const EVANI_TRUSTED_MODELS = {\n  \"version\": 1,\n  \"models\": [{ \"provider\": \"acme\", \"family\": \"x\", \"name\": \"X\", \"min\": \"\" }]\n};\n";
        assert!(parse(bad).unwrap_err().contains("only anthropic and openai"));
        let empty = "const EVANI_TRUSTED_MODELS = {\n  \"version\": 1,\n  \"models\": []\n};\n";
        assert!(parse(empty).unwrap_err().contains("empty"));
    }
}
