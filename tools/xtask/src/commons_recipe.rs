//! `cargo xtask commons recipe apply|check`: the owner's pinned blocks as a
//! game's hard list (docs/EVANI_COMMONS.md "Pinned recipes").
//!
//! Evani.App writes the recipe (`.evani/recipes/current.json`, the blocks the
//! owner pinned to the chat, each at the version approved on evani.app).
//! `apply` turns it into the game: every block is resolved and verified first
//! (the approved version must be exactly the version this engine checkout
//! holds, by its short hash and its full content hash), and only then are the
//! game's `evani.toml`, its crate features and its lock `evani-commons.lock`
//! written, all through temporary files with undo; run twice it answers
//! `already` and writes nothing. `check` never writes: it is the same check
//! `cargo xtask check` runs on a game that has a lock or a recipe
//! (`evani_guide::recipe::check`).
//!
//! The rule is Cargo's `--locked` and Go's `go.sum`, as ideas only: the recipe
//! is the manifest, the lock is what the game got, a disagreement fails with a
//! fix line, the lock is never changed silently, and nothing here downloads
//! anything (slice 1 is offline; a fetch into a cache is a later slice).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use evani_guide::recipe::{self as rc, Block, Engine, RecipeBlock, RecipeError};
use serde_json::{Map, Value, json};

use crate::commons_outcome::Outcome;

pub const USAGE: &str = "commons recipe apply <recipe.json> [<game id> | --app-dir <app folder>] [--strict] [--prune] [--offline] [--dry-run] [--json]   (the owner's pinned blocks into the game: each verified as the approved version this engine holds, all or nothing; a block not live yet is left out and named, --strict refuses the whole recipe for it; writes evani.toml, the crate features and evani-commons.lock; twice is `already`)\n  cargo xtask commons recipe check [<game id> | --app-dir <app folder>] [--json]   (read only: the game, its lock and its recipe agree; `cargo xtask check` runs the same check)";

/// `cargo xtask commons recipe <apply|check> ...`.
pub fn run(root: &Path, args: &[String]) -> (Outcome, String) {
    let rest = args.get(1..).unwrap_or(&[]);
    match args.first().map(String::as_str) {
        Some("apply") => run_apply(root, rest),
        Some("check") => run_check(root, rest),
        _ => (Outcome::no("bad-arguments", format!("usage: cargo xtask {USAGE}")), String::new()),
    }
}

// ---------- arguments and the game ----------

struct Args {
    pos: Vec<String>,
    app_dir: Option<String>,
    flags: BTreeSet<String>,
}

fn args(rest: &[String], flags: &[&str]) -> Result<Args, Outcome> {
    let mut a = Args { pos: Vec::new(), app_dir: None, flags: BTreeSet::new() };
    let mut i = 0;
    while i < rest.len() {
        let s = rest[i].as_str();
        if s == "--app-dir" {
            a.app_dir = Some(rest.get(i + 1).cloned().ok_or_else(|| Outcome::no("bad-arguments", "--app-dir needs the game's app folder"))?);
            i += 2;
            continue;
        }
        if s.starts_with("--") {
            if !flags.contains(&s) {
                return Err(Outcome::no("unknown-flag", format!("commons recipe: `{s}` is not an option (usage: cargo xtask {USAGE})")));
            }
            a.flags.insert(s.to_string());
        } else {
            a.pos.push(s.to_string());
        }
        i += 1;
    }
    Ok(a)
}

/// One game the recipe is for.
#[derive(Debug, Clone)]
pub struct Target {
    pub id: String,
    /// The app folder (`evani.toml`, `Cargo.toml`).
    pub dir: PathBuf,
    pub kit_dir: PathBuf,
    /// Where the lock and the game's own recipe live.
    pub lock_dir: PathBuf,
    pub shown: String,
    pub arg: String,
    pub outside: bool,
}

fn kit_of(dir: &Path) -> Result<String, String> {
    let t = std::fs::read_to_string(dir.join("evani.toml")).map_err(|e| format!("{}: {e}", dir.join("evani.toml").display()))?;
    evani_guide::manifest::Modules::parse(&t).map(|m| m.kit)
}

/// The game `id` in this engine's apps/, or the app folder `app_dir` (a game outside it).
pub fn target(root: &Path, id: Option<&str>, app_dir: Option<&str>) -> Result<Target, String> {
    if let Some(d) = app_dir {
        let o = evani_guide::app_dir::resolve(Path::new(d), root)?;
        let shown = o.dir.display().to_string();
        return Ok(Target { id: o.id, kit_dir: o.kit_dir, lock_dir: o.root.clone(), arg: format!("--app-dir {shown}"), shown, dir: o.dir, outside: true });
    }
    let games = evani_guide::targets::games(root);
    let id = id.ok_or_else(|| format!("name the game: `<game id>` (one of {}) or `--app-dir <app folder>`", games.join(", ")))?;
    if !games.iter().any(|g| g == id) {
        return Err(format!("no game `{id}` here (apps/{id}/evani.toml); the games are {}", games.join(", ")));
    }
    let dir = root.join("apps").join(id);
    let kit = kit_of(&dir)?;
    Ok(Target { id: id.to_string(), kit_dir: root.join("kits").join(format!("evani-kit-{kit}")), lock_dir: dir.clone(), shown: format!("apps/{id}"), arg: id.to_string(), dir, outside: false })
}

/// The game a recipe inside an app folder (`apps/<id>/.evani/recipes/current.json`) is for.
fn game_of_recipe(root: &Path, recipe: &Path) -> Option<String> {
    let abs = std::path::absolute(recipe).ok()?;
    let apps = std::path::absolute(root.join("apps")).ok()?;
    let rel = abs.strip_prefix(&apps).ok()?;
    rel.components().next().map(|c| c.as_os_str().to_string_lossy().into_owned())
}

// ---------- apply ----------

#[derive(Debug, Clone, Default)]
pub struct ApplyOpts {
    pub strict: bool,
    pub prune: bool,
    pub dry_run: bool,
    pub offline: bool,
    /// The time written as a new entry's `since` (UTC, ISO 8601).
    pub now: String,
}

fn run_apply(root: &Path, rest: &[String]) -> (Outcome, String) {
    let a = match args(rest, &["--strict", "--prune", "--offline", "--dry-run", "--json"]) {
        Ok(a) => a,
        Err(o) => return (o, String::new()),
    };
    let Some(recipe) = a.pos.first() else {
        return (Outcome::no("bad-arguments", format!("usage: cargo xtask {USAGE}")), String::new());
    };
    let recipe = PathBuf::from(recipe);
    let id = a.pos.get(1).cloned().or_else(|| if a.app_dir.is_none() { game_of_recipe(root, &recipe) } else { None });
    let t = match target(root, id.as_deref(), a.app_dir.as_deref()) {
        Ok(t) => t,
        Err(e) => return (Outcome::no("bad-arguments", format!("commons recipe apply: {e}")), String::new()),
    };
    let o = ApplyOpts {
        strict: a.flags.contains("--strict"),
        prune: a.flags.contains("--prune"),
        dry_run: a.flags.contains("--dry-run"),
        offline: a.flags.contains("--offline"),
        now: crate::model_import::iso_utc(std::time::SystemTime::now()),
    };
    let out = apply(root, &recipe, &t, &o);
    let text = words(&out);
    (out, text)
}

/// What a person reads: Used / Not used, then what was written.
fn words(o: &Outcome) -> String {
    let Some(p) = o.proof() else { return String::new() };
    let mut s = Vec::new();
    for u in p["used"].as_array().into_iter().flatten() {
        s.push(format!("Used: {} at {} ({})", u["id"].as_str().unwrap_or("?"), u["version"].as_str().unwrap_or("?"), u["via"].as_str().unwrap_or("")));
    }
    for u in p["not_used"].as_array().into_iter().flatten() {
        s.push(format!("Not used: {} ({})", u["id"].as_str().unwrap_or("?"), u["why"].as_str().unwrap_or("")));
    }
    for r in p["removed"].as_array().into_iter().flatten() {
        s.push(format!("Taken out of evani.toml: {} (no pinned block needs it)", r.as_str().unwrap_or("?")));
    }
    for r in p["stale"].as_array().into_iter().flatten() {
        s.push(format!("Still in the lock but no longer pinned: {} (run again with --prune to take it out)", r.as_str().unwrap_or("?")));
    }
    for r in p["unlisted_mechanics"].as_array().into_iter().flatten() {
        s.push(format!("The kit switches on the mechanic {} that the recipe doesn't pin: take it out of the kit or pin it", r.as_str().unwrap_or("?")));
    }
    let n = p["written"].as_array().map_or(0, Vec::len);
    s.push(if p["dry_run"] == json!(true) {
        format!("commons recipe apply --dry-run: would write {n} file(s), wrote nothing")
    } else if matches!(o, Outcome::Already(_)) {
        "commons recipe apply: already applied, nothing written".to_string()
    } else {
        format!("commons recipe apply: {n} file(s) written")
    });
    s.join("\n")
}

/// One block the game will use.
#[derive(Debug, Clone)]
struct Use {
    blk: Block,
    rb: Option<RecipeBlock>,
    version: String,
    content_hash: Option<String>,
    spec_hash: Option<String>,
    /// `recipe`, or `part-of:<composite>`.
    via: String,
}

/// The version a composite was built with for one of its blocks: its round's
/// own stats (`.evani/commons/rounds/<round>/`, the `linked` list `commons
/// stats` wrote) when this PC still has them, else `None`.
fn built_with(root: &Path, composite: &Value, part: &str) -> Option<(String, &'static str)> {
    let round = composite["round"].as_str()?;
    let dir = root.join(".evani").join("commons").join("rounds").join(round);
    let bundle: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("bundle.json")).ok()?).ok()?;
    let stats: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(bundle["paths"]["stats"].as_str()?)).ok()?).ok()?;
    let row = stats["linked"].as_array()?.iter().find(|l| l["key"].as_str() == Some(part))?;
    Some((row["version"].as_str()?.to_string(), "round"))
}

/// A package folder this PC holds for `<asset>@<style>-<hash12>` (made or downloaded earlier), never fetched.
fn package_folder(root: &Path, b: &Block, hash: &str) -> Option<PathBuf> {
    let name = format!("{}@{}-{hash}", b.asset, b.style);
    [".evani/commons/out", ".evani/commons/cache", "evani/commons/out"].iter().map(|d| root.join(d).join(&name)).find(|p| p.join("commons.json").is_file())
}

fn same_block(e: &Engine, a: &str, b: &str) -> bool {
    a == b || matches!((e.resolve(a), e.resolve(b)), (Ok(x), Ok(y)) if x.id == y.id)
}

/// Apply `recipe` to the game `t`. All or nothing.
pub fn apply(root: &Path, recipe: &Path, t: &Target, o: &ApplyOpts) -> Outcome {
    let text = match std::fs::read_to_string(recipe) {
        Ok(x) => x,
        Err(e) => return Outcome::no("bad-arguments", format!("the recipe {} can't be read: {e}", recipe.display())),
    };
    let r = match rc::parse_recipe(&text) {
        Ok(r) => r,
        Err(RecipeError::Format(e)) => return Outcome::no("recipe-bad-format", format!("{}: {e}; nothing was written", recipe.display())),
        Err(RecipeError::Ids(ids)) => return Outcome::no("recipe-unknown-block", format!("the recipe names {} id(s) that are no block ids: {}; nothing was written", ids.len(), ids.join(", "))),
    };
    let e = Engine::load(root);
    let head = crate::commons::git_s(root, &["rev-parse", "HEAD"]).ok().map(|s| s.trim().to_string()).filter(|s| s.len() == 40);

    let mut not_live: Vec<Value> = Vec::new();
    let mut unknown: Vec<String> = Vec::new();
    let mut mismatch: Vec<String> = Vec::new();
    let mut differs: Vec<String> = Vec::new();
    let mut unversioned: Vec<String> = Vec::new();
    let mut conflict: Vec<String> = Vec::new();
    let mut uses: BTreeMap<String, Use> = BTreeMap::new();
    let mut kinds_noted: Vec<String> = Vec::new();

    // 1. Every block resolved and verified before anything is touched.
    for rb in &r.blocks {
        let blk = match e.resolve(&rb.id) {
            Ok(b) => b,
            Err(why) => {
                if rb.approved.is_none() && !rb.is_mechanic() {
                    not_live.push(json!({ "id": rb.id, "name": rb.name, "why": "not live yet" }));
                } else {
                    unknown.push(why);
                }
                continue;
            }
        };
        let allowed = rc::KINDS.iter().find(|(w, _)| *w == rb.kind).map_or(&[][..], |(_, k)| *k);
        if !allowed.contains(&blk.kind) {
            kinds_noted.push(format!("{} is a {} in this engine (the recipe said \"{}\")", rb.id, blk.kind, rb.kind));
        }
        if blk.kind == "mechanic" {
            // An engine block: no approved version, so it is tied to this engine's spec and code.
            let me = e.mechanic(&blk.feature);
            match me.and_then(|m| m.spec_hash.clone()) {
                Some(spec) => {
                    let commit12 = head.as_deref().unwrap_or(spec.as_str()).get(..12).unwrap_or("").to_string();
                    uses.insert(blk.id.clone(), Use { content_hash: e.mechanic_source_hash(&blk.feature), spec_hash: Some(format!("sha256:{}", rc::bare_hash(&spec))), version: commit12, rb: Some(rb.clone()), via: "recipe".into(), blk });
                }
                None => differs.push(format!("{}: this engine's mechanic data has no spec hash for `{}` (fix: `node tools/mechanics/gen-mechdata.mjs`)", rb.id, blk.feature)),
            }
            continue;
        }
        let Some(approved) = rb.approved.as_deref() else {
            not_live.push(json!({ "id": rb.id, "name": rb.name, "why": "not live yet" }));
            continue;
        };
        let Some((names, hash)) = rc::split_ref(approved) else { continue };
        if !same_block(&e, names, &blk.id) {
            mismatch.push(format!("{}: its approved version names another block ({approved})", rb.id));
            continue;
        }
        match e.record(&blk) {
            None => differs.push(format!("{}: the recipe's approved version is {hash}; this engine holds no recorded version of it (only the library's own copy)", rb.id)),
            Some(rec) if rec["kept_local"] == json!(true) => differs.push(format!("{}: the recipe's approved version is {hash}; this engine holds this PC's own kept copy {} instead", rb.id, rc::record_version(rec).unwrap_or("?"))),
            Some(rec) if rc::record_version(rec) != Some(hash) => differs.push(format!("{}: the recipe's approved version is {hash}; this engine holds {}", rb.id, rc::record_version(rec).unwrap_or("?"))),
            Some(rec) => {
                let full = rec["content_hash"].as_str().map(str::to_string);
                if let Some(f) = &full
                    && !f.starts_with(&format!("sha256:{hash}"))
                {
                    mismatch.push(format!("{}: the engine's record of {hash} has the full content hash {f}, which is not that version", rb.id));
                    continue;
                }
                if let Some(dir) = package_folder(root, &blk, hash) {
                    match crate::commons::verify(&dir) {
                        Ok(p) if full.as_deref().is_some_and(|f| f != p.content_hash) => {
                            mismatch.push(format!("{}: the package {} has the content hash {}, the engine's record {}", rb.id, dir.display(), p.content_hash, full.as_deref().unwrap_or("?")));
                            continue;
                        }
                        Ok(_) => {}
                        Err(why) => {
                            mismatch.push(format!("{}: the package {} does not verify ({why})", rb.id, dir.display()));
                            continue;
                        }
                    }
                }
                // A composite: each of its blocks at the version it was built with.
                for part in e.parts(&blk) {
                    let pb = match part {
                        Ok(pb) => pb,
                        Err(why) => {
                            unversioned.push(format!("{}: one of its blocks can't be used ({why})", rb.id));
                            continue;
                        }
                    };
                    let rec_p = e.record(&pb);
                    let engine_v = rec_p.and_then(rc::record_version).map(str::to_string);
                    let (version, from) = match built_with(root, rec, &pb.id) {
                        Some((v, f)) => (Some(v), f),
                        None => (engine_v.clone(), "engine-record"),
                    };
                    let Some(version) = version else {
                        unversioned.push(format!("{}: its block {} has no recorded version, so the version it was built with is unknown", rb.id, pb.id));
                        continue;
                    };
                    if from == "round" && engine_v.as_deref() != Some(version.as_str()) {
                        differs.push(format!("{}: it was built with {} {version}; this engine holds {}", rb.id, pb.id, engine_v.as_deref().unwrap_or("no recorded version")));
                        continue;
                    }
                    if let Some(other) = r.blocks.iter().find(|x| same_block(&e, &x.id, &pb.id))
                        && let Some(h) = other.approved_hash()
                        && h != version
                    {
                        conflict.push(format!("{} pins {} at {h}, but {} was built with it at {version}", other.id, pb.id, rb.id));
                        continue;
                    }
                    uses.entry(pb.id.clone()).or_insert(Use { content_hash: rec_p.and_then(|x| x["content_hash"].as_str()).map(str::to_string), spec_hash: None, version, rb: None, via: format!("part-of:{}", blk.id), blk: pb });
                }
                // A direct pin is the block's own entry, even when a composite also pulls it in.
                uses.insert(blk.id.clone(), Use { content_hash: full, spec_hash: None, version: hash.to_string(), rb: Some(rb.clone()), via: "recipe".into(), blk });
            }
        }
    }
    let names = |v: &[Value]| v.iter().filter_map(|x| x["id"].as_str()).collect::<Vec<_>>().join(", ");
    if o.strict && !not_live.is_empty() {
        return Outcome::no("recipe-not-live", format!("--strict: {} block(s) are not live yet: {}; nothing was written (never a stand-in). It may pass once they are live.", not_live.len(), names(&not_live)));
    }
    for (code, list, fix) in [
        ("recipe-unknown-block", &unknown, "take them out of the recipe in Evani.App, or use an engine that has them"),
        ("recipe-hash-mismatch", &mismatch, "the recipe or the engine's record is not what it says: pin the block again in Evani.App; never edit catalog/procedural/commons.json by hand"),
        ("recipe-part-conflict", &conflict, "pin the part at the version the composite was built with, or leave the part out of the recipe"),
        ("recipe-unversioned-part", &unversioned, "the composite's block needs a recorded version first (fold or import it), then apply again"),
        ("recipe-engine-differs", &differs, "take the approved version into the engine with `cargo xtask commons fold --package <its package folder>` (`--over-local` over this PC's own copy); apply never changes the engine by itself"),
    ] {
        if !list.is_empty() {
            let others = unknown.len() + mismatch.len() + differs.len() + unversioned.len() + conflict.len() - list.len();
            let also = if others > 0 { format!(" ({others} other problem(s) too)") } else { String::new() };
            return Outcome::no(code, format!("{}; fix: {fix}; nothing was written{also}", list.join("; ")));
        }
    }

    // 2. The plan: what the game switches on, its features, its lock.
    match plan_and_write(root, recipe, &r, t, o, &e, head.as_deref(), &uses) {
        Ok(mut proof) => {
            proof["not_used"] = Value::Array(not_live);
            proof["kinds"] = json!(kinds_noted);
            let already = proof["written"].as_array().is_some_and(Vec::is_empty) && !o.dry_run;
            if already { Outcome::Already(proof) } else { Outcome::Done(proof) }
        }
        Err(out) => out,
    }
}

/// The lock's `used_in` path of the game's evani.toml, from the lock's folder.
fn toml_from_lock(t: &Target) -> String {
    let p = t.dir.join("evani.toml");
    p.strip_prefix(&t.lock_dir).map_or_else(|_| p.display().to_string(), |r| r.display().to_string()).replace('\\', "/")
}

fn kind_word(b: &Block, rb: Option<&RecipeBlock>) -> String {
    match rb.map(|r| r.kind.as_str()).filter(|k| !k.is_empty()) {
        Some(k) => k.to_string(),
        None => match b.kind {
            "scene" => "model".to_string(),
            k => k.to_string(),
        },
    }
}

#[allow(clippy::too_many_arguments)]
fn plan_and_write(root: &Path, recipe: &Path, r: &rc::Recipe, t: &Target, o: &ApplyOpts, e: &Engine, head: Option<&str>, uses: &BTreeMap<String, Use>) -> Result<Value, Outcome> {
    let err = |w: String| Outcome::no("error", w);
    let toml_path = t.dir.join("evani.toml");
    let cargo_path = t.dir.join("Cargo.toml");
    let kit_path = t.kit_dir.join("Cargo.toml");
    let lock_path = t.lock_dir.join(rc::LOCK_FILE);
    let toml0 = std::fs::read_to_string(&toml_path).map_err(|x| err(format!("{}: {x}", toml_path.display())))?;
    let cargo0 = std::fs::read_to_string(&cargo_path).map_err(|x| err(format!("{}: {x}", cargo_path.display())))?;
    let kit0 = std::fs::read_to_string(&kit_path).unwrap_or_default();
    let m0 = evani_guide::manifest::Modules::parse(&toml0).map_err(|x| Outcome::no("bad-arguments", format!("{}/evani.toml: {x}", t.shown)))?;
    let lock0 = match std::fs::read_to_string(&lock_path) {
        Ok(x) => Some(rc::parse_lock(&x).map_err(|w| Outcome::no("lock-mismatch", format!("{} does not parse ({w}); it is never written by hand: put it back with `git checkout`, then apply again; nothing was written", lock_path.display())))?),
        Err(_) => None,
    };

    // Our entries, the lock's other writers' entries, the recipe's entries no longer pinned.
    let ours: BTreeSet<&str> = uses.keys().map(String::as_str).collect();
    let mut keep: BTreeSet<String> = BTreeSet::new();
    let mut keep_mechs: BTreeSet<String> = BTreeSet::new();
    let mut stale: Vec<String> = Vec::new();
    let mut composite = false;
    for u in uses.values() {
        if u.blk.kind == "mechanic" {
            keep_mechs.insert(u.blk.feature.clone());
        } else {
            keep.insert(u.blk.feature.clone());
        }
        composite |= u.via.starts_with("part-of:");
    }
    for x in lock0.iter().flat_map(|l| l.items.iter()) {
        let id = x["id"].as_str().unwrap_or("");
        if ours.contains(id) {
            continue;
        }
        let via = x.get("via").and_then(Value::as_str).unwrap_or("");
        let recipe_owned = rc::via_is_recipe(via);
        if recipe_owned {
            stale.push(id.to_string());
            if o.prune {
                continue;
            }
        }
        if let Ok(b) = e.resolve(id) {
            if b.kind == "mechanic" {
                keep_mechs.insert(b.feature.clone());
            } else {
                keep.insert(b.feature.clone());
                composite |= !e.parts(&b).is_empty();
            }
        }
    }
    if composite {
        keep.insert("compose".to_string());
    }
    let pruned: Vec<String> = if o.prune { stale.clone() } else { Vec::new() };
    let stale_left: Vec<String> = if o.prune { Vec::new() } else { stale.clone() };

    // evani.toml: exactly the parts the pinned blocks need (in the order the game had them, then the recipe's).
    let had: Vec<String> = m0.procedural.clone().unwrap_or_default();
    let mut parts: Vec<String> = had.iter().filter(|p| keep.contains(*p)).cloned().collect();
    let mut order: Vec<&Use> = uses.values().collect();
    order.sort_by_key(|u| (u.via != "recipe", r.blocks.iter().position(|b| u.rb.as_ref().is_some_and(|x| x.id == b.id)).unwrap_or(usize::MAX)));
    for f in order.iter().filter(|u| u.blk.kind != "mechanic").map(|u| u.blk.feature.clone()).chain(composite.then(|| "compose".to_string())) {
        if !parts.contains(&f) {
            parts.push(f);
        }
    }
    for k in &keep {
        if !parts.contains(k) && !k.is_empty() {
            parts.push(k.clone());
        }
    }
    let removed: Vec<String> = had.iter().filter(|p| !parts.contains(*p)).cloned().collect();
    let want_parts = if parts.is_empty() && m0.procedural.is_none() { None } else { Some(parts.clone()) };
    let toml1 = if want_parts.as_deref() == m0.procedural.as_deref() { toml0.clone() } else { edit::set_array(&toml0, "modules", "procedural", want_parts.as_deref().filter(|p| !p.is_empty()), false) };
    let m1 = evani_guide::manifest::Modules::parse(&toml1).map_err(|x| err(format!("the new evani.toml would not read ({x})")))?;

    // The app crate: a `procedural-<part>` feature for each part, and `default` mirroring the list.
    let mut cargo1 = cargo0.clone();
    if !parts.is_empty() {
        if !edit::has_key(&cargo1, "features", "procedural") {
            return Err(Outcome::no("recipe-app-not-ready", format!("{}/Cargo.toml has no `procedural` feature, so the game can't take library blocks yet; fix: add the optional `evani-procedural-lib` dependency and the `procedural` feature as apps/scene-sunmoon-meadow/Cargo.toml has them, then apply again; nothing was written", t.shown)));
        }
        for p in &parts {
            let key = format!("procedural-{p}");
            if !edit::has_key(&cargo1, "features", &key) {
                cargo1 = edit::add_feature(&cargo1, &key, &format!("[\"procedural\", \"evani-procedural-lib/{p}\"]"));
            }
        }
    }
    if edit::has_key(&cargo1, "features", "default") {
        let old = edit::get_array(&cargo1, "features", "default").unwrap_or_default();
        let feats = m1.features();
        let proc_new: Vec<String> = feats.iter().filter(|f| *f == "procedural" || f.starts_with("procedural-")).cloned().collect();
        let mut new: Vec<String> = Vec::new();
        let mut put = false;
        for f in &old {
            if f == "procedural" || f.starts_with("procedural-") {
                if !put {
                    new.extend(proc_new.iter().cloned());
                    put = true;
                }
            } else {
                new.push(f.clone());
            }
        }
        if !put {
            new.extend(proc_new.iter().cloned());
        }
        if new != old {
            let multi = edit::array_is_multiline(&cargo1, "features", "default");
            cargo1 = edit::set_array(&cargo1, "features", "default", Some(&new), multi);
        }
    }

    // The kit: each pinned mechanic as an evani-mechanics feature (never one taken out: kit code uses them).
    let mechs_had = rc::kit_mechanics(&kit0);
    let mut kit1 = kit0.clone();
    let want_mechs: Vec<String> = order.iter().filter(|u| u.blk.kind == "mechanic").map(|u| u.blk.feature.clone()).filter(|f| !mechs_had.contains(f)).collect();
    if !want_mechs.is_empty() {
        if kit0.is_empty() {
            return Err(Outcome::no("recipe-app-not-ready", format!("the kit crate {} has no Cargo.toml to switch the mechanics on in; nothing was written", t.kit_dir.display())));
        }
        kit1 = edit::add_mechanics(&kit0, &want_mechs);
    }
    let unlisted_mechs: Vec<String> = mechs_had.iter().filter(|m| !keep_mechs.contains(*m)).cloned().collect();

    // The lock: our entries upserted into whatever is there when we write.
    let used_in = toml_from_lock(t);
    // An entry whose revision is unchanged keeps the engine commit it was first verified at
    // (and a mechanic its ref), so applying again on a later commit writes nothing.
    let before = |id: &str| lock0.as_ref().and_then(|l| l.items.iter().find(|x| x["id"].as_str() == Some(id)));
    let entries: Vec<Map<String, Value>> = uses
        .values()
        .map(|u| {
            let mut m = Map::new();
            let mut reference = format!("{}#{}", u.blk.id, u.version);
            let mut commit = head.map(str::to_string);
            if let Some(old) = before(&u.blk.id) {
                let same = if u.blk.kind == "mechanic" {
                    old.get("spec_hash").and_then(Value::as_str).map(rc::bare_hash) == u.spec_hash.as_deref().map(rc::bare_hash) && old.get("content_hash").and_then(Value::as_str) == u.content_hash.as_deref()
                } else {
                    old.get("ref").and_then(Value::as_str) == Some(reference.as_str())
                };
                if same {
                    if let Some(r) = old.get("ref").and_then(Value::as_str).filter(|_| u.blk.kind == "mechanic") {
                        reference = r.to_string();
                    }
                    if let Some(c) = old.get("engine_commit").and_then(Value::as_str) {
                        commit = Some(c.to_string());
                    }
                }
            }
            m.insert("id".into(), json!(u.blk.id));
            m.insert("ref".into(), json!(reference));
            m.insert("name".into(), json!(u.rb.as_ref().map(|x| x.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| u.blk.name.clone())));
            m.insert("kind".into(), json!(kind_word(&u.blk, u.rb.as_ref())));
            // A mechanic is an engine block: source "engine", no approval (as Evani.App's register writes it).
            let mech = u.blk.kind == "mechanic";
            m.insert("source".into(), json!(if mech { "engine" } else { "official" }));
            m.insert("approved".into(), if mech { Value::Null } else { json!(true) });
            m.insert("since".into(), json!(o.now));
            m.insert("via".into(), json!(u.via));
            m.insert("used_in".into(), json!([used_in]));
            if let Some(n) = &r.name {
                m.insert("recipe".into(), json!(n));
            }
            if let Some(c) = &u.content_hash {
                m.insert("content_hash".into(), json!(c));
            }
            if let Some(h) = &commit {
                m.insert("engine_commit".into(), json!(h));
            }
            if let Some(s) = &u.spec_hash {
                m.insert("spec_hash".into(), json!(s));
            }
            m
        })
        .collect();
    let drop: BTreeSet<String> = pruned.iter().cloned().collect();
    let lock_text_for = |existing: Option<rc::Lock>| -> String {
        let mut l = existing.unwrap_or_default();
        rc::merge(&mut l, entries.clone(), &drop);
        rc::lock_text(&l)
    };
    let lock_old_text = std::fs::read_to_string(&lock_path).ok();
    let mut lock1 = lock_text_for(lock0.clone());
    // `since` of an unchanged entry is kept, so an unchanged lock is the same bytes; a lock
    // whose only difference is formatting is left as it is when nothing else changed.
    if let (Some(old), Some(l0)) = (&lock_old_text, &lock0)
        && rc::parse_lock(&lock1).ok().map(|l| l.items) == Some(l0.items.clone())
    {
        lock1 = old.clone();
    }

    let crlf = |s: &str| s.contains("\r\n");
    let fix_eol = |orig: &str, new: String| if crlf(orig) && !crlf(&new) { new.replace('\n', "\r\n") } else { new };
    let mut plan: Vec<(PathBuf, String, Option<String>)> = Vec::new();
    for (p, old, new) in [(&toml_path, Some(toml0.clone()), fix_eol(&toml0, toml1)), (&cargo_path, Some(cargo0.clone()), fix_eol(&cargo0, cargo1)), (&kit_path, Some(kit0.clone()), fix_eol(&kit0, kit1)), (&lock_path, lock_old_text.clone(), lock1)] {
        if old.as_deref() != Some(new.as_str()) {
            plan.push((p.clone(), new, old));
        }
    }
    let shown = |p: &Path| p.strip_prefix(root).map_or_else(|_| p.display().to_string(), |x| x.display().to_string()).replace('\\', "/");
    let written: Vec<String> = plan.iter().map(|(p, _, _)| shown(p)).collect();
    let used: Vec<Value> = uses
        .values()
        .map(|u| json!({ "id": u.blk.id, "ref": format!("{}#{}", u.blk.id, u.version), "version": u.version, "kind": u.blk.kind, "via": u.via, "feature": u.blk.feature, "content_hash": u.content_hash, "spec_hash": u.spec_hash }))
        .collect();
    let proof = json!({
        "recipe": recipe.display().to_string(), "recipe_name": r.name, "game": t.id, "app": t.shown,
        "lock": shown(&lock_path), "used": used, "parts": parts, "removed": removed, "stale": stale_left, "pruned": pruned,
        "unlisted_mechanics": unlisted_mechs, "written": if o.dry_run { json!([]) } else { json!(written) }, "would_write": written,
        "dry_run": o.dry_run, "offline": true, "network": "none (slice 1 uses only what this engine checkout holds)",
        "engine_commit": head, "outside": t.outside, "offline_asked": o.offline,
    });
    if o.dry_run || plan.is_empty() {
        return Ok(proof);
    }
    // 3. Write: each through a temporary file; the lock re-read and merged again just before
    // its write (Evani.App's register writes it too); any failure puts every file back.
    let mut undo: Vec<(PathBuf, Option<String>)> = Vec::new();
    let res = (|| -> Result<(), String> {
        for (p, new, old) in &plan {
            let mut new = new.clone();
            if *p == lock_path {
                let now = std::fs::read_to_string(&lock_path).ok();
                if now != lock_old_text {
                    let l = now.as_deref().map(rc::parse_lock).transpose().map_err(|w| format!("{} changed while applying and no longer parses ({w})", lock_path.display()))?;
                    new = lock_text_for(l);
                }
            }
            undo.push((p.clone(), old.clone()));
            let tmp = p.with_extension("recipe-tmp");
            std::fs::write(&tmp, new.as_bytes()).map_err(|x| format!("{}: {x}", tmp.display()))?;
            std::fs::rename(&tmp, p).map_err(|x| format!("{}: {x}", p.display()))?;
        }
        Ok(())
    })();
    if let Err(w) = res {
        for (p, old) in undo.iter().rev() {
            let _ = match old {
                Some(b) => std::fs::write(p, b),
                None => std::fs::remove_file(p),
            };
        }
        return Err(err(format!("commons recipe apply failed and was undone (nothing changed): {w}")));
    }
    Ok(proof)
}

// ---------- check ----------

/// The recipe check of one game (the same as `cargo xtask check`'s).
#[cfg(test)]
pub fn check_target(root: &Path, t: &Target) -> Result<Vec<rc::Finding>, String> {
    Ok(check_and_list(root, t)?.0)
}

/// The check, and the game's commons items with their revisions and whether each is on
/// (`listed` in `recipe check --json`: what Evani.App's reconcile reads).
pub fn check_and_list(root: &Path, t: &Target) -> Result<(Vec<rc::Finding>, Vec<Value>), String> {
    let text = std::fs::read_to_string(t.dir.join("evani.toml")).map_err(|e| format!("{}/evani.toml: {e}", t.shown))?;
    let m = evani_guide::manifest::Modules::parse(&text)?;
    let kit = std::fs::read_to_string(t.kit_dir.join("Cargo.toml")).unwrap_or_default();
    let g = rc::Game { root, lock_dir: &t.lock_dir, shown: &t.shown, arg: &t.arg, procedural: m.procedural.as_deref(), families: &m.materials.recipes, kit_cargo: &kit };
    Ok((rc::check(&g), rc::listing(&g)))
}

fn run_check(root: &Path, rest: &[String]) -> (Outcome, String) {
    let a = match args(rest, &["--json"]) {
        Ok(a) => a,
        Err(o) => return (o, String::new()),
    };
    let targets: Vec<Target> = if a.app_dir.is_some() || !a.pos.is_empty() {
        match target(root, a.pos.first().map(String::as_str), a.app_dir.as_deref()) {
            Ok(t) => vec![t],
            Err(e) => return (Outcome::no("bad-arguments", format!("commons recipe check: {e}")), String::new()),
        }
    } else {
        evani_guide::targets::games(root).iter().filter_map(|g| target(root, Some(g), None).ok()).filter(|t| rc::active(&t.lock_dir)).collect()
    };
    let mut lines = Vec::new();
    let mut errors = Vec::new();
    let mut notes = Vec::new();
    let mut listed = Vec::new();
    for t in &targets {
        match check_and_list(root, t) {
            Ok((fs, items)) => {
                listed.push(json!({ "game": t.id, "lock": t.lock_dir.join(rc::LOCK_FILE).display().to_string(), "items": items }));
                for f in fs {
                    lines.push(format!("{} [{}] {} ({})\n  fix: {}", if f.error { "ERROR" } else if f.warn { "WARN" } else { "note" }, t.id, f.what, f.code, f.fix));
                    if f.error {
                        errors.push(format!("{}: {} ({})", t.id, f.what, f.code));
                    } else {
                        notes.push(json!({ "game": t.id, "code": f.code, "warn": f.warn, "what": f.what }));
                    }
                }
            }
            Err(e) => errors.push(format!("{}: {e}", t.id)),
        }
    }
    let games: Vec<&str> = targets.iter().map(|t| t.id.as_str()).collect();
    lines.push(format!("commons recipe check: {} game(s) with a recipe or lock, {} problem(s)", games.len(), errors.len()));
    let text = lines.join("\n");
    if errors.is_empty() {
        (Outcome::Done(json!({ "games": games, "problems": 0, "notes": notes, "listed": listed })), text)
    } else {
        let first = errors[0].clone();
        (Outcome::no("lock-mismatch", format!("{} problem(s); the first: {first}", errors.len())), text)
    }
}

// ---------- small, careful text edits of evani.toml and Cargo.toml ----------

/// Line-based edits that keep every other byte of the file (comments, order,
/// spacing): find a key's array in a table, replace it, add a feature line.
pub mod edit {
    /// (start of the key's line, start of `[`, just after the matching `]`) of `key = [..]` in `[table]`.
    fn span(text: &str, table: &str, key: &str) -> Option<(usize, usize, usize)> {
        let mut cur = String::new();
        let mut off = 0;
        for line in text.split_inclusive('\n') {
            let t = line.trim();
            if t.starts_with('[') && !t.starts_with("[[") {
                cur = t.trim_start_matches('[').split(']').next().unwrap_or("").trim().to_string();
            } else if cur == table
                && let Some(after) = t.strip_prefix(key)
                && after.trim_start().starts_with('=')
            {
                let eq = off + line.find('=')?;
                let open = eq + text[eq..].find('[')?;
                if text[eq + 1..open].trim().is_empty() {
                    let close = matching(text, open)?;
                    return Some((off, open, close));
                }
                return None;
            }
            off += line.len();
        }
        None
    }

    /// Just after the `]` that closes the `[` at `open` (strings and comments skipped).
    fn matching(text: &str, open: usize) -> Option<usize> {
        let b = text.as_bytes();
        let (mut depth, mut i, mut in_str, mut in_comment) = (0i32, open, false, false);
        while i < b.len() {
            let c = b[i];
            if in_comment {
                in_comment = c != b'\n';
            } else if in_str {
                if c == b'\\' {
                    i += 1;
                } else if c == b'"' {
                    in_str = false;
                }
            } else {
                match c {
                    b'"' => in_str = true,
                    b'#' => in_comment = true,
                    b'[' => depth += 1,
                    b']' => {
                        depth -= 1;
                        if depth == 0 {
                            return Some(i + 1);
                        }
                    }
                    _ => {}
                }
            }
            i += 1;
        }
        None
    }

    pub fn has_key(text: &str, table: &str, key: &str) -> bool {
        let mut cur = String::new();
        for line in text.lines() {
            let t = line.trim();
            if t.starts_with('[') && !t.starts_with("[[") {
                cur = t.trim_start_matches('[').split(']').next().unwrap_or("").trim().to_string();
            } else if cur == table && t.strip_prefix(key).is_some_and(|a| a.trim_start().starts_with('=')) {
                return true;
            }
        }
        false
    }

    pub fn get_array(text: &str, table: &str, key: &str) -> Option<Vec<String>> {
        let (_, open, close) = span(text, table, key)?;
        let v: toml::Value = format!("x = {}", &text[open..close]).parse::<toml::Table>().ok()?.remove("x")?;
        Some(v.as_array()?.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
    }

    pub fn array_is_multiline(text: &str, table: &str, key: &str) -> bool {
        span(text, table, key).is_some_and(|(_, o, c)| text[o..c].contains('\n'))
    }

    fn render(items: &[String], multi: bool) -> String {
        let q: Vec<String> = items.iter().map(|s| format!("\"{s}\"")).collect();
        if multi && !q.is_empty() { format!("[\n    {},\n]", q.join(", ")) } else { format!("[{}]", q.join(", ")) }
    }

    /// `key = [items]` in `[table]`: replaced in place, added at the table's end
    /// (the table made when missing), or with `None` taken out (its line).
    pub fn set_array(text: &str, table: &str, key: &str, items: Option<&[String]>, multi: bool) -> String {
        match (span(text, table, key), items) {
            (Some((_, o, c)), Some(items)) => format!("{}{}{}", &text[..o], render(items, multi), &text[c..]),
            (Some((l, _, c)), None) => {
                let end = text[c..].find('\n').map_or(text.len(), |n| c + n + 1);
                format!("{}{}", &text[..l], &text[end..])
            }
            (None, None) => text.to_string(),
            (None, Some(items)) => {
                let line = format!("{key} = {}\n", render(items, multi));
                match table_end(text, table) {
                    Some(at) => insert_line(text, at, &line),
                    None => format!("{}{}\n[{table}]\n{line}", text, if text.ends_with('\n') { "" } else { "\n" }),
                }
            }
        }
    }

    /// Just after the last non-blank line of `[table]` (None: no such table).
    fn table_end(text: &str, table: &str) -> Option<usize> {
        let mut cur = String::new();
        let (mut off, mut found, mut end) = (0, false, 0);
        for line in text.split_inclusive('\n') {
            let t = line.trim();
            if t.starts_with('[') && !t.starts_with("[[") {
                cur = t.trim_start_matches('[').split(']').next().unwrap_or("").trim().to_string();
                if cur == table {
                    found = true;
                    end = off + line.len();
                }
            } else if cur == table && !t.is_empty() {
                end = off + line.len();
            }
            off += line.len();
        }
        found.then_some(end)
    }

    /// `line` put in at byte `at`, on a line of its own.
    fn insert_line(text: &str, at: usize, line: &str) -> String {
        let nl = if at > 0 && !text[..at].ends_with('\n') { "\n" } else { "" };
        format!("{}{nl}{line}{}", &text[..at], &text[at..])
    }

    /// A feature line in `[features]`, after the last `procedural…` key (else at the table's end).
    pub fn add_feature(text: &str, key: &str, value: &str) -> String {
        let line = format!("{key} = {value}\n");
        let mut cur = String::new();
        let (mut off, mut after) = (0, None);
        for l in text.split_inclusive('\n') {
            let t = l.trim();
            if t.starts_with('[') && !t.starts_with("[[") {
                cur = t.trim_start_matches('[').split(']').next().unwrap_or("").trim().to_string();
            } else if cur == "features" && t.starts_with("procedural") && t.contains('=') {
                let k = t.split('=').next().unwrap_or("").trim().to_string();
                after = Some(span(text, "features", &k).map_or(off + l.len(), |(_, _, c)| text[c..].find('\n').map_or(text.len(), |n| c + n + 1)));
            }
            off += l.len();
        }
        let at = after.or_else(|| table_end(text, "features"));
        match at {
            Some(at) => insert_line(text, at, &line),
            None => format!("{text}\n[features]\n{line}"),
        }
    }

    /// Each starter as a feature of the kit's `evani-mechanics` dependency (the line made when missing).
    pub fn add_mechanics(text: &str, add: &[String]) -> String {
        let mut off = 0;
        let mut cur = String::new();
        for l in text.split_inclusive('\n') {
            let t = l.trim();
            if t.starts_with('[') && !t.starts_with("[[") {
                cur = t.trim_start_matches('[').split(']').next().unwrap_or("").trim().to_string();
            } else if cur == "dependencies" && t.starts_with("evani-mechanics") && t.contains('{') {
                let line_end = off + l.trim_end_matches(['\r', '\n']).len();
                let seg = &text[off..line_end];
                if let Some(f) = seg.find("features")
                    && let Some(o) = seg[f..].find('[')
                    && let Some(c) = matching(text, off + f + o)
                {
                    let inner = text[off + f + o + 1..c - 1].trim().trim_end_matches(',').to_string();
                    let extra: Vec<String> = add.iter().map(|m| format!("\"{m}\"")).collect();
                    let joined = if inner.is_empty() { extra.join(", ") } else { format!("{inner}, {}", extra.join(", ")) };
                    return format!("{}[{joined}]{}", &text[..off + f + o], &text[c..]);
                }
                if let Some(b) = seg.rfind('}') {
                    let extra: Vec<String> = add.iter().map(|m| format!("\"{m}\"")).collect();
                    return format!("{}, features = [{}] {}", text[..off + b].trim_end(), extra.join(", "), &text[off + b..]);
                }
            }
            off += l.len();
        }
        let extra: Vec<String> = add.iter().map(|m| format!("\"{m}\"")).collect();
        let line = format!("evani-mechanics = {{ workspace = true, features = [{}] }}\n", extra.join(", "));
        match table_end(text, "dependencies") {
            Some(at) => insert_line(text, at, &line),
            None => format!("{text}\n[dependencies]\n{line}"),
        }
    }
}

#[cfg(test)]
#[path = "commons_recipe_tests.rs"]
mod tests;
