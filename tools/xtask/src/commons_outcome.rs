//! One answer for every Evani.commons engine command (docs/EVANI_COMMONS.md
//! "One answer"; the clean rebuild's DESIGN 5.2 and 5.7).
//!
//! Evani.App's hand-in and sync modules run `cargo xtask commons
//! pack|fold|import|status ... --json` as hidden child processes and read ONE
//! thing: the last line of standard output, a JSON object of this shape.
//! Everything a person would read goes to standard error.
//!
//! ```text
//! { "ok": true,  "proof": {...} }                                   done
//! { "ok": true,  "already": true, "proof": {...} }                  done before: running it twice is once
//! { "ok": false, "wait":    { "reason", "words", "retry_after_s" } } not now: a wait, never a failed try
//! { "ok": false, "refused": { "code", "words", "final" } }          no, with one plain reason
//! ```
//!
//! `final: true` means the same call can never succeed (the round itself must
//! change): the caller makes the same call no more. When the round's own author
//! can change it (a merge, a close-up match, a check), the refusal also says
//! `"next": "author"`: the round goes back to that author as its next task and
//! comes back as a new hand-in; it is never the end of the round's road (the
//! owner, 2026-12-04: "anything that's finished ... needs to get submitted").
//! Without `next`, the caller stops once, with that one reason, and offers no
//! retry. `final: false` means something around the call failed (git, cargo,
//! the disk) and the same call may work later.
//!
//! Exit codes, as `cargo xtask tidy`'s: 0 done or already, 2 refused, 4 wait
//! (1 stays "the tool itself could not run": bad usage outside `--json`).
//!
//! The older commands (`export`, `import`, `verify`) answer in sentences;
//! [`classify`] gives each of those sentences its code, so a caller never has
//! to read words to know what happened.

use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::path::Path;

pub const EXIT_OK: i32 = 0;
pub const EXIT_REFUSED: i32 = 2;
pub const EXIT_WAIT: i32 = 4;

/// One code a commons command can answer with.
pub struct Code {
    pub code: &'static str,
    /// A wait (try again later), not a refusal.
    pub wait: bool,
    /// A refusal the same call can never get past.
    pub is_final: bool,
    /// A final refusal the round's own author can clear (a merge, a close-up
    /// match, a check): answered with `"next": "author"`, so the caller sends
    /// the round back to its author instead of ending it.
    pub to_author: bool,
    pub means: &'static str,
}

const fn refusal(code: &'static str, is_final: bool, means: &'static str) -> Code {
    Code { code, wait: false, is_final, to_author: false, means }
}

/// A final refusal whose fix is the round author's next task.
const fn author(code: &'static str, means: &'static str) -> Code {
    Code { code, wait: false, is_final: true, to_author: true, means }
}

const fn wait(code: &'static str, means: &'static str) -> Code {
    Code { code, wait: true, is_final: false, to_author: false, means }
}

/// Every code, in one place (docs/EVANI_COMMONS.md lists the same table).
pub const CODES: &[Code] = &[
    // pack
    refusal("over-triangle-budget", true, "the round has more triangles than its kind may have"),
    refusal("no-stats", true, "the round has no triangle count"),
    refusal("path-not-allowed", true, "the round changes a file a version may not carry"),
    refusal("new-dependency", true, "the round adds a crate or changes a Cargo.toml beyond its features"),
    refusal("unsafe-code", true, "the round's code does something shared code may not"),
    refusal("server-rules", true, "the round's change breaks a rule Evani.App and the website check before they take it"),
    refusal("no-change", true, "the round changes no code"),
    refusal("not-certified", true, "the round was not reviewed by a trusted model against the certified prompt and locked reference"),
    refusal("not-independent", true, "the score is not an independent review"),
    refusal("picture-hash-mismatch", true, "a picture, stats or reference file is not the one the round recorded"),
    refusal("reference-mismatch", true, "the round was scored against another picture than the locked reference"),
    refusal("bad-picture", true, "a picture can't be read as PNG or JPEG"),
    refusal("bad-setup", true, "the round's scene set-up record is not one the website accepts"),
    refusal("engine-too-old", true, "the round's engine base is older than the website can build"),
    refusal("folded-changed-since", true, "the main branch no longer holds what was scored (legacy folded rounds)"),
    refusal("would-not-import", true, "the package made would not import at its own engine commit"),
    refusal("local-only", true, "a local pack is never a hand-in"),
    refusal("bad-bundle", true, "the round bundle can't be read or lacks a field"),
    refusal("kept-local", true, "a kept-local version is this PC's copy kept over live, not a reviewed round: it is never packed or sent"),
    author("no-closeup", "a new round has no close-up match evidence, or its evidence is refused: it goes back to its author to complete"),
    refusal("own-copy", true, "an own-copy version is this PC's own copy of a block's files, not a reviewed round: it is never packed or sent"),
    refusal("fly-module-undrawn", true, "`commons fly`: a scene has a part an engine module draws (grass, a sea, a lake) that the fly build can't show: its feature isn't in the plan, or the library has no hand-over or grass call for it there"),
    refusal("fly-round-no-scene", true, "`commons fly`: the round's own scene (the feature that took its pictures) can't be found from its package or its engine commit, so its fly site can't be built from the round"),
    refusal("fly-round-unbuildable", true, "`commons fly`: the round's own build can't be made (the engine commit or the patch, carrying free-fly onto it, or the web build of its render app), so its fly site isn't built (never from the library instead)"),
    author("no-free-fly","a scene round's engine can't load it into the free-fly camera (an engine from before free-fly, or a round that takes it out); it goes back to its author to merge the main branch in"),
    // Voxel blocks (docs/VOXEL_STYLE.md "Only the four sizes, never scaled", "The voxel registry"; the owner, 2026-12-10).
    author("voxel-size", "a voxel round has a cube other than 1 m, 25 cm, 6.25 cm or 3.125 cm, or a scaled one: its block file is not a plain block record of one of the four sizes, or it changes the engine's voxel drawing; it goes back to its author"),
    refusal("voxel-unregistered", true, "a voxel round's block is not in catalog/voxel-registry.json; a new voxel block or material id comes in only through Evani.App's block.needed call"),
    // fold
    author("merge-conflict", "the round does not merge into the main branch; it goes back to its author to merge the main branch in (`one_time_merge`: only the shared registration lines clash, the one-time merge of a round made before 2026-12-04)"),
    author("check-failed", "the project's check is not clean with the round merged in; it goes back to its author"),
    wait("main-checkout-overlap", "the fold would change a file the owner has uncommitted in the main checkout"),
    wait("lock-held", "another fold is running"),
    wait("main-moved", "the main branch moved while the fold ran"),
    // import
    refusal("conflict", true, "the version does not merge into this project's files"),
    refusal("not-a-package", true, "the folder is not a usable Evani.commons package"),
    refusal("changes-no-code", true, "the package changes no code, so importing it would change nothing"),
    refusal("local-uncommitted", false, "a file the version would take over this project's copy of has uncommitted changes in the main checkout"),
    refusal("shared-file", true, "--over-local would replace a copy of a file other blocks or crates use; --shared allows it"),
    // own-copy (docs/EVANI_COMMONS.md "This PC's own copy")
    refusal("not-own-file", true, "own-copy: a file is not the block's own (a shared file, a crate root or manifest, another block's file)"),
    refusal("known-version", true, "own-copy: the copy's id is one the block already has (the live version, a round, an import or a package)"),
    refusal("same-as-recorded", true, "own-copy: the block's own files are still as the round its record names left them; a recorded round is never relabelled an own copy"),
    refusal("own-copy-recorded", true, "fold --round: the block's record is this PC's own copy, and a round already in the main history is never recorded over it; fold a new round"),
    // scene (community scenes, docs/SCENES.md "Community scenes")
    refusal("invalid-scene", true, "the scene definition is broken: a block, a placement or a setting the engine can't use"),
    refusal("scene-exists", true, "a scene file is already there and --force was not given"),
    refusal("built-in", true, "the built-in Evani scenes and the catalogue are read-only"),
    refusal("bad-op", true, "a scene edit names something the scene doesn't have, or an op the engine doesn't know"),
    refusal("build-failed", false, "the scene's web build failed; the same call may work later"),
    wait("build-busy", "another compose of the same scene is running"),
    // recipe (docs/EVANI_COMMONS.md "Pinned recipes")
    refusal("recipe-not-live", false, "--strict: a pinned block has no approved version on evani.app yet; it may pass once it is live"),
    refusal("recipe-unknown-block", true, "the recipe names an id that is no block, or a block this engine doesn't hold"),
    refusal("recipe-engine-differs", false, "this engine holds another version of a pinned block (a newer local fold, a kept-local copy, a turned-down round still folded, or none); fold the approved one first"),
    refusal("recipe-hash-mismatch", true, "a pinned version's hashes disagree: its ref names another block, or the full content hash is not that version's"),
    refusal("recipe-unversioned-part", false, "a pinned composite's block has no recorded version, so what it was built with is unknown"),
    refusal("recipe-part-conflict", true, "the recipe pins a composite's block at another version than the composite was built with"),
    refusal("recipe-bad-format", true, "the recipe is not an evani-recipe/1 file this engine can read (format, a kind word, an approved ref)"),
    refusal("recipe-app-not-ready", false, "the game's crate has no procedural feature (or kit) to switch the pinned blocks on in yet"),
    refusal("lock-mismatch", false, "the game, its evani-commons.lock and its recipe disagree (recipe check), or the lock does not parse"),
    // any command
    refusal("bad-arguments", true, "the command was called with arguments it can't use"),
    refusal("unknown-flag", true, "the command was given an option it doesn't know (an older engine, or a typo)"),
    refusal("no-library", true, "this folder is not an Evani.Dev checkout with a procedural library"),
    refusal("count-failed", false, "the triangle count could not be made (the build or the counter failed)"),
    refusal("error", false, "git, cargo or the disk failed; the same call may work later"),
];

pub fn code(c: &str) -> Option<&'static Code> {
    CODES.iter().find(|x| x.code == c)
}

/// What a command answers.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Done(Value),
    Already(Value),
    Wait { reason: &'static str, words: String, retry_after_s: u64 },
    /// `extra`: more fields for the refusal's JSON object (`Value::Null` or an
    /// object), such as a merge conflict's `files` and `one_time_merge`.
    Refused { code: &'static str, words: String, is_final: bool, extra: Value },
}

impl Outcome {
    /// A refusal or a wait by its code (an unknown code is an `error`, so a
    /// slip in the tool never reads as a final refusal).
    pub fn no(c: &str, words: impl Into<String>) -> Outcome {
        let words = one_line(&words.into());
        match code(c) {
            Some(k) if k.wait => Outcome::Wait { reason: k.code, words, retry_after_s: 60 },
            Some(k) => Outcome::Refused { code: k.code, words, is_final: k.is_final, extra: Value::Null },
            None => Outcome::Refused { code: "error", words, is_final: false, extra: Value::Null },
        }
    }

    /// A refusal with one more field in its JSON object (a wait or a done is
    /// returned as it is). `code`, `words`, `final` and `next` are never
    /// replaced.
    pub fn with(self, key: &str, value: Value) -> Outcome {
        match self {
            Outcome::Refused { code, words, is_final, mut extra } => {
                if !["code", "words", "final", "next"].contains(&key) {
                    if !extra.is_object() {
                        extra = json!({});
                    }
                    extra[key] = value;
                }
                Outcome::Refused { code, words, is_final, extra }
            }
            other => other,
        }
    }

    /// Whether the round goes back to its own author (a final refusal the
    /// author can clear: `"next": "author"`).
    pub fn to_author(&self) -> bool {
        matches!(self, Outcome::Refused { code: c, is_final: true, .. } if code(c).is_some_and(|k| k.to_author))
    }

    /// A wait with its own time.
    pub fn wait(c: &str, words: impl Into<String>, retry_after_s: u64) -> Outcome {
        match Outcome::no(c, words) {
            Outcome::Wait { reason, words, .. } => Outcome::Wait { reason, words, retry_after_s },
            other => other,
        }
    }

    /// One of the older commands' sentences as a refusal with its code.
    pub fn from_words(cmd: Cmd, words: &str) -> Outcome {
        Outcome::no(classify(cmd, words), words)
    }

    pub fn ok(&self) -> bool {
        matches!(self, Outcome::Done(_) | Outcome::Already(_))
    }

    /// The refusal's or the wait's code.
    pub fn code(&self) -> Option<&'static str> {
        match self {
            Outcome::Refused { code, .. } => Some(code),
            Outcome::Wait { reason, .. } => Some(reason),
            _ => None,
        }
    }

    /// The plain sentence of a refusal or a wait.
    pub fn words(&self) -> Option<&str> {
        match self {
            Outcome::Refused { words, .. } | Outcome::Wait { words, .. } => Some(words),
            _ => None,
        }
    }

    pub fn proof(&self) -> Option<&Value> {
        match self {
            Outcome::Done(p) | Outcome::Already(p) => Some(p),
            _ => None,
        }
    }

    pub fn json(&self) -> Value {
        match self {
            Outcome::Done(p) => json!({ "ok": true, "proof": p }),
            Outcome::Already(p) => json!({ "ok": true, "already": true, "proof": p }),
            Outcome::Wait { reason, words, retry_after_s } => json!({ "ok": false, "wait": { "reason": reason, "words": words, "retry_after_s": retry_after_s } }),
            Outcome::Refused { code, words, is_final, extra } => {
                let mut r = json!({ "code": code, "words": words, "final": is_final });
                if self.to_author() {
                    r["next"] = json!("author");
                }
                if let Some(m) = extra.as_object() {
                    for (k, v) in m {
                        r[k.as_str()] = v.clone();
                    }
                }
                json!({ "ok": false, "refused": r })
            }
        }
    }

    pub fn exit_code(&self) -> i32 {
        match self {
            Outcome::Done(_) | Outcome::Already(_) => EXIT_OK,
            Outcome::Wait { .. } => EXIT_WAIT,
            Outcome::Refused { .. } => EXIT_REFUSED,
        }
    }
}

/// A sentence on one line (a refusal is one reason, said once).
fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Print an answer and give its exit code. With `as_json`: the one JSON line
/// on standard output (the plain words on standard error, for a log). Without:
/// `text` (or the proof) on standard output when it went through, the reason
/// on standard error when it didn't.
pub fn finish(o: &Outcome, as_json: bool, text: &str) -> i32 {
    if as_json {
        if !text.is_empty() {
            eprintln!("{text}");
        }
        if let Some(w) = o.words() {
            let c = o.code().unwrap_or("");
            eprintln!("commons: {w} ({c}: {})", code(c).map_or("", |k| k.means));
        }
        println!("{}", o.json());
    } else if o.ok() {
        println!("{text}");
    } else if let Some(w) = o.words() {
        eprintln!("commons: {w}");
    }
    o.exit_code()
}

/// Which command a sentence came from (the same sentence about an empty change
/// is `no-change` for a pack and `changes-no-code` for an import).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cmd {
    Pack,
    Import,
}

/// The code of one of the older commands' refusal sentences (`export`,
/// `verify`, `import`, `importable`, `submission`). First match wins; a
/// sentence none of the rules know is an `error` (not final). The test
/// `every_refusal_of_export_and_import_has_a_code` holds every sentence those
/// commands can say to a code other than `error`.
pub fn classify(cmd: Cmd, words: &str) -> &'static str {
    let w = words.to_lowercase();
    let has = |n: &str| w.contains(n);
    let no_change = if cmd == Cmd::Import { "changes-no-code" } else { "no-change" };
    // The package itself (verify), most specific reason first.
    if has("it changes no code") || has("would change no file") {
        return no_change;
    }
    if has("is not a usable package") || has("can't be checked for import") {
        return "not-a-package";
    }
    // Import.
    if has("can't be adopted into this project") || has("this project's copy differs") || has("can't be imported at engine") {
        return "conflict";
    }
    if has("this version was undone") {
        return "check-failed";
    }
    if has("commons import failed and was undone") {
        return "error";
    }
    // Pack: the triangle gate.
    if has("the native count failed") {
        return "count-failed";
    }
    if has("no triangle count") || has("--stats") {
        return "no-stats";
    }
    if has("triangles; the limit for") {
        return "over-triangle-budget";
    }
    // Pack: trust.
    if has("an own version, not certified") || has("submission refused: reviewer") || has("no certified reference prompt") || has("not the item's locked reference image") || has("no reviewer helper thread") {
        return "not-certified";
    }
    if has("--local-only") {
        return "local-only";
    }
    if has("independent") {
        return "not-independent";
    }
    if has("made against a different reference") {
        return "reference-mismatch";
    }
    // Pack: what the change may hold.
    if has("it would not import") {
        return "would-not-import";
    }
    if has("still holds what was scored") {
        return "folded-changed-since";
    }
    if has("older than the server's render app") || has("doesn't have the server's render app yet") {
        return "engine-too-old";
    }
    if has("scene set-up") || has("--setup") || has("--item") {
        return "bad-setup";
    }
    if has("may not bring new dependencies") || has("[features] table") || has("add or remove a crate") || has("not a readable cargo.toml") {
        return "new-dependency";
    }
    if has("which shared library code may not do") || has("unsafe or out-of-bounds code") {
        return "unsafe-code";
    }
    // The reference prompt's length is the website's rule (40 to 1,500 characters; commons_trust.rs).
    if has("server preflight: evani.app and the server would refuse it") || (has("the reference prompt is") && has("characters and evani.app takes")) {
        return "server-rules";
    }
    if has("the diff is not utf-8 text") || has("never travel") || has("only text source files travel") || has("outside the procedural library") || has("not a plain relative path") || has("not a usable path") || has("only plain letters, digits") {
        return "path-not-allowed";
    }
    if has("has no change of its own") || has("nothing in the procedural library or material crates changed") || has("there is no engine under it") {
        return "no-change";
    }
    if has("only png or jpeg") || has("--picture") || has("--reference") || has("png:") || has("jpeg") || has("an empty picture") {
        return "bad-picture";
    }
    // Arguments: a flag named, a usage line, or a value that can't be read.
    if has("history") && has("isn't in") {
        return "bad-arguments";
    }
    if has("--") || has("usage:") || has("params.json") || has("at most") || has("two pictures for round") || has("a library key") || has("an art style id") || has("score `") {
        return "bad-arguments";
    }
    "error"
}

// ---------- commons status ----------

const LIBRARY: &str = "catalog/procedural/library.json";
const REFERENCES: &str = "catalog/procedural/references.json";
const BLOCKS: &str = "catalog/procedural/blocks.json";
pub const STATUS_FORMAT: &str = "evani-commons-status/1";
/// The style a library asset's own score is in (the realism pass's).
pub const LIBRARY_STYLE: &str = "photoreal";

fn read_json(root: &Path, rel: &str) -> Result<Option<Value>, String> {
    let p = root.join(rel);
    if !p.is_file() {
        return Ok(None);
    }
    let t = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&t).map(Some).map_err(|e| format!("{}: {e}", p.display()))
}

/// `material` for a catalogue material's item, `scene` for a whole place, else `model`.
fn kind_of(asset: &str, blocks: Option<&Value>) -> &'static str {
    if asset.starts_with("material-") {
        "material"
    } else if blocks.is_some_and(|b| b["landscapes"].get(asset).is_some()) {
        "scene"
    } else {
        "model"
    }
}

fn needs_of(asset: &str, blocks: Option<&Value>) -> Vec<Value> {
    blocks
        .and_then(|b| b["needs"].get(asset))
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|n| n.get("block").cloned()).collect())
        .unwrap_or_default()
}

/// `cargo xtask commons status [--json]`: the local index the heartbeat
/// compares with Evani.app. Read only. Every block the library holds, one row
/// each: a block with a recorded local version (`catalog/procedural/commons.json`:
/// `local`, written by `commons fold` and `commons import`; `adopted`, the
/// importer's older record) carries its version, content hash, round and the
/// main-branch commit that holds it; a library asset with no recorded version
/// is listed with `version: null` and the library's own score, in the
/// library's base style.
pub fn status(root: &Path) -> Outcome {
    match status_proof(root) {
        Ok(p) => Outcome::Done(p),
        Err((c, w)) => Outcome::no(c, w),
    }
}

fn status_proof(root: &Path) -> Result<Value, (&'static str, String)> {
    let err = |e: String| ("error", e);
    let Some(lib) = read_json(root, LIBRARY).map_err(err)? else {
        return Err(("no-library", format!("{} has no {LIBRARY}: commons status reads an Evani.Dev checkout's procedural library", root.display())));
    };
    let refs = read_json(root, REFERENCES).map_err(err)?;
    let blocks = read_json(root, BLOCKS).map_err(err)?;
    // One name per block: the record read with every block under its long id; a
    // block still recorded under two names shows once, its better record current.
    let ids = crate::commons_ids::Ids::at(root);
    let raw = crate::commons_registry_cli::load_store(root).map_err(err)?;
    let (store, _) = crate::commons_ids::canonical_store(&raw, &ids, "", crate::commons_ids::WHY);
    let head = crate::commons::git_s(root, &["rev-parse", "HEAD"]).ok();
    let branch = crate::commons::git_s(root, &["rev-parse", "--abbrev-ref", "HEAD"]).ok();
    // The main line, oldest first: where a folded round joined it is "the commit that holds it".
    // Read once (one git process), never a git call per block: see `MainLine`.
    let main = head.as_deref().map(|h| crate::commons::MainLine::read(root, h));
    let holds = |round_commit: &str| -> Option<String> { main.as_ref().and_then(|m| m.holder(root, round_commit)) };

    let mut rows: BTreeMap<String, Value> = BTreeMap::new();
    // 1. Every asset the library lists, with the library's own score.
    for c in lib["categories"].as_array().into_iter().flatten() {
        for a in c["assets"].as_array().into_iter().flatten() {
            let Some(asset) = a["feature"].as_str() else { continue };
            let stars = refs.as_ref().and_then(|r| r["assets"][asset]["score"].as_f64()).or_else(|| a["realism"]["score"].as_f64());
            let block = format!("{asset}@{LIBRARY_STYLE}");
            rows.insert(
                block.clone(),
                json!({
                    "block": block, "asset": asset, "style": LIBRARY_STYLE, "name": a["name"], "category": c["id"],
                    "kind": kind_of(asset, blocks.as_ref()), "needs": needs_of(asset, blocks.as_ref()), "in_library": true,
                    "version": null, "content_hash": null, "commit": null, "round": null, "source": "library",
                    "score": stars.map(|s| json!({ "stars": s })),
                }),
            );
        }
    }
    // 2. Every recorded local version: the importer's older record first, then `local` (the newer record wins).
    let empty = Map::new();
    let recorded = store["adopted"].as_object().unwrap_or(&empty).iter().map(|(k, v)| (k, v, "import")).chain(store["local"].as_object().unwrap_or(&empty).iter().map(|(k, v)| (k, v, "")));
    for (block, e, legacy_source) in recorded {
        let Some((asset, style)) = block.split_once('@') else { continue };
        let version = e["version"].as_str().or_else(|| e["version_id"].as_str());
        let score = if e["score"].is_object() {
            e["score"].clone()
        } else {
            e["server_score"].as_f64().or_else(|| e["score"].as_f64()).map_or(Value::Null, |s| json!({ "stars": s }))
        };
        let round_commit = e["round_commit"].as_str();
        let commit = e["commit"].as_str().map(str::to_string).or_else(|| round_commit.and_then(holds));
        let base = rows.get(&format!("{asset}@{LIBRARY_STYLE}")).cloned();
        let field = |k: &str| base.as_ref().map_or(Value::Null, |b| b[k].clone());
        // A kept-local record (`commons keep-local`): this PC's copy kept over live, never sent.
        let kept = (e["kept_local"] == json!(true)).then(|| {
            let b = &e["local_before"];
            json!({
                "over_live": e["over_live"]["version"], "reason": e["reason"],
                "local_before": if b.is_null() { Value::Null } else { json!({ "version": b["version"].as_str().or_else(|| b["version_id"].as_str()), "round": b["round"], "source": b["source"], "score": b["score"] }) },
            })
        });
        rows.insert(
            block.clone(),
            json!({
                "kept_local": kept.is_some(), "kept": kept,
                "block": block, "asset": asset, "style": style, "name": field("name"), "category": field("category"),
                "kind": kind_of(asset, blocks.as_ref()), "needs": needs_of(asset, blocks.as_ref()), "in_library": base.is_some(),
                "version": version, "content_hash": e["content_hash"], "commit": commit, "round": e["round"],
                "round_commit": round_commit, "source": e["source"].as_str().unwrap_or(legacy_source), "at": e["at"].as_str().or_else(|| e["adopted_at"].as_str()),
                "score": score,
            }),
        );
    }
    // Every block's other names, and the records merged into it (`migrated: false`:
    // a double record `commons ids migrate` has not written yet).
    for row in rows.values_mut() {
        let block = row["block"].as_str().unwrap_or("").to_string();
        row["aliases"] = json!(ids.block_aliases(&block));
        let merged: Vec<Value> = store["merged"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|m| m["into"].as_str() == Some(block.as_str()))
            .map(|m| {
                let r = &m["record"];
                json!({
                    "block": m["block"], "table": m["table"], "version": r["version"].as_str().or_else(|| r["version_id"].as_str()).or_else(|| r["current"].as_str()),
                    "round": r["round"], "score": r["score"], "migrated": raw["merged"].as_array().is_some_and(|a| a.contains(m)),
                })
            })
            .collect();
        if !merged.is_empty() {
            row["merged"] = Value::Array(merged);
        }
    }
    let list: Vec<Value> = rows.into_values().collect();
    let with_version = list.iter().filter(|r| r["version"].is_string()).count();
    Ok(json!({
        "format": STATUS_FORMAT,
        "engine": { "commit": head, "branch": branch },
        "counts": { "blocks": list.len(), "with_version": with_version },
        "blocks": list,
    }))
}

/// The one line a person reads for a status.
pub fn status_words(o: &Outcome) -> String {
    match o.proof() {
        Some(p) => format!("commons status: {} block(s) in the library, {} with a recorded version", p["counts"]["blocks"], p["counts"]["with_version"]),
        None => String::new(),
    }
}
