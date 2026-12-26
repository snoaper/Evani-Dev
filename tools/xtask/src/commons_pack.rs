//! `cargo xtask commons pack --round <bundle.json>`: one round, packed from its
//! own record (docs/EVANI_COMMONS.md "Pack a round"; the clean rebuild's DESIGN
//! 5.7 and BUGS F-39, F-41, F-45).
//!
//! The **bundle** is the round record Evani.App keeps for a round (DESIGN 2.3)
//! plus `paths`: where the round's files lie, beside the bundle file. The
//! package is made from that record and nothing else:
//!
//! - the code is the change from the round's engine to `build.commit`. The
//!   engine is `build.merge_base`, moved forward to the newest commit of the
//!   main branch's first-parent line the round has merged in since
//!   ([`engine_base`]): a round that merged a newer main branch carries only
//!   its own change, never what the main branch changed meanwhile (the fault
//!   of 2026-11-25, column 95: main's `apps/material-view/Cargo.toml` refused
//!   as the round's new dependency). A fold merges the round `--no-ff`, so it
//!   never puts the round on that line, and the same bundle packs to the same
//!   package before and after its fold (F-39);
//! - the triangle count is `build.stats.triangles`. A round without one is
//!   refused (`no-stats`); nothing is ever counted here (F-41);
//! - every picture, and the reference, is the file whose SHA-256 the record
//!   names. Another file is refused (`picture-hash-mismatch`);
//! - the review is the record's receipt: the reviewer's model as Evani.App
//!   confirmed it (`review.reviewer.attested`), the picture and the locked
//!   reference it was scored against.
//!
//! `--dry-run` on a bundle with no review yet is the **build's preflight**: the
//! triangle budget, the patch rules and the licence, with nothing kept and no
//! version named. Without `--dry-run` only a reviewed round is packed. There is
//! no local mode: a pack for Load in Evani.dev is `commons export --local-only`,
//! another command's output, never a hand-in (F-45).
//!
//! `--legacy-folded` ([`legacy_folded`]) is the one other way in: a round
//! folded into the main branch before the rebuild has no record to pack from,
//! so it packs as the old export does and answers as this command does.

use crate::commons::{ExportOpts, export, sha_hex};
use crate::commons_outcome::{Cmd, Outcome};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub const USAGE: &str = "commons pack --round <bundle.json> [--out <folder>] [--dry-run] [--require-closeup] [--json]  |  commons pack --legacy-folded <commons export's arguments> [--json] (a round folded before the rebuild)";

pub struct PackOpts {
    pub root: PathBuf,
    pub bundle: PathBuf,
    /// Where the package folder goes (default `<project>/.evani/commons/out`).
    pub out: Option<PathBuf>,
    pub dry_run: bool,
    /// The commit that brought in the server's render app (tests name their own).
    pub render_app: Option<String>,
    /// `--require-closeup`: the round must carry its close-up match evidence
    /// even when its bundle doesn't say so (commons_closeup.rs).
    pub require_closeup: bool,
}

fn bad(words: String) -> Outcome {
    Outcome::no("bad-bundle", words)
}

/// A round's bundle: the record, and the folder its files lie in.
pub struct Bundle {
    pub file: PathBuf,
    pub dir: PathBuf,
    pub v: Value,
}

impl Bundle {
    pub fn read(file: &Path) -> Result<Bundle, Outcome> {
        let text = std::fs::read_to_string(file).map_err(|e| bad(format!("the round bundle {} can't be read: {e}", file.display())))?;
        let v: Value = serde_json::from_str(&text).map_err(|e| bad(format!("the round bundle {} is not JSON: {e}", file.display())))?;
        if v["v"].as_u64() != Some(1) || !v.is_object() {
            return Err(bad(format!("the round bundle {} is not a round record this engine reads (\"v\": 1)", file.display())));
        }
        let dir = file.parent().map(Path::to_path_buf).unwrap_or_default();
        Ok(Bundle { file: file.to_path_buf(), dir, v })
    }

    /// A text field (trimmed, not empty), by its path in the record.
    pub fn text(&self, path: &[&str]) -> Option<&str> {
        path.iter().try_fold(&self.v, |v, k| v.get(*k)).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty())
    }

    pub fn need(&self, path: &[&str]) -> Result<&str, Outcome> {
        self.text(path).ok_or_else(|| bad(format!("the round bundle {} has no `{}`", self.file.display(), path.join("."))))
    }

    /// `<asset>`, `<style>` of `block`.
    pub fn block(&self) -> Result<(&str, &str), Outcome> {
        let b = self.need(&["block"])?;
        b.split_once('@').filter(|(a, s)| !a.is_empty() && !s.is_empty()).ok_or_else(|| bad(format!("the round bundle's block `{b}` is not <asset>@<style>")))
    }

    /// A file of the round: a plain relative name under the bundle's folder.
    fn rel(&self, what: &str, name: &str) -> Result<PathBuf, Outcome> {
        let n = name.trim().replace('\\', "/");
        let plain = !n.is_empty() && !n.starts_with('/') && !n.contains(':') && n.split('/').all(|p| !p.is_empty() && p != "." && p != "..");
        if !plain {
            return Err(bad(format!("the round bundle's paths.{what} `{name}` is not a plain file name beside the bundle")));
        }
        Ok(self.dir.join(n))
    }

    /// `paths.<key>` as a file, or None when the bundle names none.
    pub fn path(&self, key: &str) -> Result<Option<PathBuf>, Outcome> {
        match self.v["paths"].get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(s)) => self.rel(key, s).map(Some),
            Some(_) => Err(bad(format!("the round bundle's paths.{key} is not a file name"))),
        }
    }
}

fn short(h: &str) -> &str {
    &h[..12.min(h.len())]
}

/// The file is the one the record names, by SHA-256. A file that can't be read
/// is an `error` (Evani.App writes the round's files out again); another file
/// is a final refusal.
fn hashed(what: &str, file: &Path, want: &str) -> Result<(), Outcome> {
    let bytes = std::fs::read(file).map_err(|e| Outcome::no("error", format!("the round's {what} {} can't be read ({e}): write the round's files out again, then pack again", file.display())))?;
    let got = sha_hex(&bytes);
    if !got.eq_ignore_ascii_case(want.trim()) {
        return Err(Outcome::no(
            "picture-hash-mismatch",
            format!("the round's {what} {} is not the file the round recorded (it is {}, the record says {}): pack the round's own files, or have these reviewed as a new round", file.display(), short(&got), short(want.trim())),
        ));
    }
    Ok(())
}

/// A helper seat as the package's thread field takes it (letters, digits, `.`, `_`, `:`, `-`; at most 80).
fn seat(s: Option<&str>) -> String {
    s.unwrap_or("").trim().chars().map(|c| if c.is_ascii_alphanumeric() || "._:-".contains(c) { c } else { '-' }).take(80).collect()
}

static PACK_N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// A scratch folder of this call's own, removed when the call ends.
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Result<Scratch, Outcome> {
        let d = std::env::temp_dir().join(format!("evani-commons-pack-{}-{}", std::process::id(), PACK_N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        std::fs::create_dir_all(&d).map_err(|e| Outcome::no("error", format!("{}: {e}", d.display())))?;
        Ok(Scratch(d))
    }
    fn write(&self, name: &str, v: &Value) -> Result<PathBuf, Outcome> {
        let p = self.0.join(name);
        std::fs::write(&p, format!("{v}\n")).map_err(|e| Outcome::no("error", format!("{}: {e}", p.display())))?;
        Ok(p)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The engine a round's change is measured on: the recorded `merge_base`, or
/// the newest commit after it on the main branch's first-parent line that the
/// round's commit holds (the main branch the round merged in since it was
/// started). Only that line counts: a side branch the round merged is part of
/// the round's change, so every guard still reads it. The recorded base is
/// kept as it is when git can't tell, when it is not on that line, or when
/// the round's commit is itself on it (nothing newer can be vouched for).
pub(crate) fn engine_base(root: &Path, recorded: &str, commit: &str) -> String {
    let full = |c: &str| crate::commons::git_s(root, &["rev-parse", "--verify", "--quiet", &format!("{c}^{{commit}}")]).ok();
    let (Some(rec), Some(tip)) = (full(recorded), full(commit)) else {
        return recorded.to_string();
    };
    let Ok(main) = crate::commons::default_onto(root) else {
        return recorded.to_string();
    };
    let Ok(line) = crate::commons::git_s(root, &["rev-list", "--first-parent", "--reverse", &main]) else {
        return recorded.to_string();
    };
    let line: Vec<&str> = line.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let Some(from) = line.iter().position(|c| *c == rec) else {
        return recorded.to_string();
    };
    if line.contains(&tip.as_str()) {
        return recorded.to_string();
    }
    // Every commit the round holds; the line's commits it holds are a prefix
    // (each one's first parent is the one before it).
    let Ok(held) = crate::commons::git_s(root, &["rev-list", &tip]) else {
        return recorded.to_string();
    };
    let held: BTreeSet<&str> = held.lines().map(str::trim).collect();
    line[from..].iter().take_while(|c| held.contains(*c)).last().map_or(recorded.to_string(), |c| (*c).to_string())
}

/// Pack the round a bundle describes. See the module's words for the rules.
pub fn pack(o: &PackOpts) -> (Outcome, String) {
    match pack_inner(o) {
        Ok(done) => done,
        Err(no) => (no, String::new()),
    }
}

fn pack_inner(o: &PackOpts) -> Result<(Outcome, String), Outcome> {
    let b = Bundle::read(&o.bundle)?;
    let round = b.need(&["round"])?.to_string();
    let (given_asset, style) = b.block()?;
    // One name per block: the bundle's id as given, its one name, and the package's key.
    let ids = crate::commons_ids::Ids::at(&o.root);
    let block_id = ids.named(&format!("{given_asset}@{style}"));
    let asset = ids.asset(given_asset);
    let asset = asset.as_str();
    let block = format!("{asset}@{style}");
    // A kept-local version (`commons keep-local`) is this PC's copy kept over live, never a reviewed round.
    let named = ["version", "version_id"].iter().find_map(|k| b.text(&[k])).map(str::to_string);
    if b.v["kept_local"] == json!(true) || b.v["source"].as_str() == Some("kept-local") {
        let store = crate::commons_registry_cli::load_store(&o.root).unwrap_or(Value::Null);
        let e = crate::commons_keep::kept_record(&store, &ids, &block).cloned().unwrap_or_else(|| json!({ "version": named, "reason": "the bundle says it is a kept copy" }));
        return Err(crate::commons_keep::refusal(&block, &e));
    }
    if let Some(no) = named.as_deref().and_then(|v| crate::commons_keep::is_kept(&o.root, &block, v)) {
        return Err(no);
    }
    // An own-copy version (`commons own-copy`) is this PC's own copy, never a reviewed round:
    // a bundle that says so, or one that names the version of a recorded own-copy row.
    if b.v["own_copy"] == json!(true) || b.v["source"].as_str() == Some(crate::commons_own::SOURCE) {
        return Err(crate::commons_own::refusal(&block, named.as_deref().unwrap_or("?")));
    }
    if let Some(no) = named.as_deref().and_then(|v| crate::commons_own::is_own(&o.root, &block, v)) {
        return Err(no);
    }
    let commit = b.need(&["build", "commit"])?.to_string();
    let merge_base = b.need(&["build", "merge_base"])?.to_string();
    let build = &b.v["build"];
    // The count the build recorded: never counted here.
    let Some(triangles) = build["stats"]["triangles"].as_u64() else {
        return Err(Outcome::no(
            "no-stats",
            format!("round {round} of {block} has no triangle count (build.stats.triangles): a build is not done without its stats, so the round is not packed"),
        ));
    };
    let review = &b.v["review"];
    let preflight = review.is_null();
    if preflight && !o.dry_run {
        return Err(Outcome::no(
            "not-certified",
            format!("round {round} of {block} has no review yet: only a round reviewed by a trusted model is packed (`commons pack --dry-run` is the build's own preflight)"),
        ));
    }
    let scratch = Scratch::new()?;
    let mut x = ExportOpts::from_args(&o.root, &["--asset".to_string(), asset.to_string()]).map_err(bad)?;
    x.style = style.to_string();
    x.commit = commit.clone();
    let base = engine_base(&o.root, &merge_base, &commit);
    x.base = Some(base.clone());
    x.onto = None;
    x.dry_run = o.dry_run;
    if let Some(out) = &o.out {
        x.out = out.clone();
    }
    if let Some(r) = &o.render_app {
        x.render_app = r.clone();
    }
    x.round = b.v["n"].as_u64().and_then(|n| u32::try_from(n).ok());
    x.column = match &b.v["column"] {
        Value::Number(n) => n.as_u64().and_then(|n| u32::try_from(n).ok()),
        Value::String(s) => s.rsplit(':').next().and_then(|n| n.trim().parse().ok()),
        _ => None,
    };
    x.author_model = b.text(&["build", "author", "model"]).unwrap_or("unknown").to_string();
    x.author_thread = seat(b.text(&["build", "author", "seat"]));
    x.author = b.text(&["author"]).map(str::to_string);
    x.area = b.text(&["area"]).map(str::to_string);
    if b.text(&["base", "kind"]) == Some("live") {
        x.based_on = b.text(&["base", "version"]).map(str::to_string);
    }
    x.stats = Some(scratch.write("stats.json", &json!({ "triangles": triangles }))?);
    if let Some(f) = b.path("stats")? {
        // The stats file beside the bundle is the record's: another count is another round's.
        let said = std::fs::read_to_string(&f).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v["triangles"].as_u64());
        if said.is_some_and(|n| n != triangles) {
            return Err(Outcome::no(
                "picture-hash-mismatch",
                format!("the round's stats file {} says {} triangles and the round recorded {triangles}: pack the round's own files", f.display(), said.unwrap_or(0)),
            ));
        }
    }
    x.triangle_budget = b.v["budget"]["triangles"].as_u64().filter(|n| *n > 0);
    x.budget_kind = b.text(&["budget", "kind"]).map(str::to_string);
    if let Some(k) = x.budget_kind.as_deref().filter(|k| !crate::commons::TRIANGLE_BUDGETS.iter().any(|(n, _)| n == k)) {
        return Err(bad(format!("the round bundle's budget.kind `{k}` is not object, landscape or sky-water")));
    }
    x.judged_as = b.text(&["judged_as"]).map(str::to_string);
    if let Some(j) = x.judged_as.as_deref().filter(|j| !["object", "scene", "behaviour"].contains(j)) {
        return Err(bad(format!("the round bundle's judged_as `{j}` is not object, scene or behaviour")));
    }
    // Every scene loads into the engine's free-fly camera (docs/SCENES.md "Free-fly").
    crate::commons_fly::require_free_fly(&o.root, &commit, &round, &block, asset, x.judged_as.as_deref())?;
    // A voxel cube is one of four sizes, never scaled, and every voxel block is registered (docs/VOXEL_STYLE.md).
    crate::commons_voxel::check_voxel_block(&o.root, &base, &commit, &round, &block, asset)?;
    x.leave_out = b.v["leave_out"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|p| p.replace('\\', "/")).collect();
    x.scene = b.text(&["render", "scene"]).map(str::to_string);
    x.view_param = b.text(&["render", "view_param"]).map(str::to_string);
    x.views = b.v["render"]["views"].as_array().into_iter().flatten().filter_map(Value::as_u64).filter_map(|n| u32::try_from(n).ok()).collect();
    x.size = b.text(&["render", "size"]).map(str::to_string);
    x.params = b.path("params")?;
    x.setup = b.path("setup")?;
    x.item = b.path("item")?;
    // The round's pictures, each the file the build recorded.
    let picture = b.path("picture")?.ok_or_else(|| bad(format!("the round bundle {} has no `paths.picture`", b.file.display())))?;
    let picture_sha = b.need(&["build", "picture_sha256"])?.to_ascii_lowercase();
    hashed("picture", &picture, &picture_sha)?;
    // The close-up match evidence (docs/ASSET_STUDIO_GUIDE.md "Close-up match before hand-in"):
    // required for a round marked `closeup_required` (or --require-closeup), checked when present,
    // never part of the package.
    let closeup = crate::commons_closeup::check(&b, o.require_closeup, &picture_sha)?;
    x.pictures = vec![(x.round, Some(0), picture)];
    let views: Vec<&str> = b.v["paths"]["views"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let view_shas: Vec<&str> = build["views_sha256"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if views.len() != view_shas.len() {
        return Err(bad(format!("the round bundle names {} view picture(s) (paths.views) and {} hash(es) (build.views_sha256)", views.len(), view_shas.len())));
    }
    for (i, (name, sha)) in views.iter().zip(&view_shas).enumerate() {
        let f = b.rel("views", name)?;
        hashed("view picture", &f, sha)?;
        x.pictures.push((x.round, u32::try_from(i + 1).ok(), f));
    }
    if preflight {
        // The build's preflight: every rule on the change itself. The review's
        // part (the score, the reviewer, the locked reference) has no say yet,
        // and the answer names no version.
        x.local_only = true;
        x.dry_run = true;
        x.independent = true;
        x.score = Some(0.0);
        x.reviewer_model = "none (the build's preflight)".into();
    } else {
        let stars = review["stars"].as_f64().filter(|s| (0.0..=5.0).contains(s) && (s * 2.0).fract() == 0.0).ok_or_else(|| bad("the round bundle's review.stars is not a score from 0 to 5 in half stars".to_string()))?;
        let reviewer = &review["reviewer"];
        let Some(model) = b.text(&["review", "reviewer", "model"]) else {
            return Err(Outcome::no("not-certified", format!("round {round} of {block}: its review names no reviewer model, so it is an own version and is not packed")));
        };
        if reviewer["attested"].as_bool() != Some(true) {
            return Err(Outcome::no(
                "not-certified",
                format!("round {round} of {block}: Evani.App did not confirm the reviewer's model from its own session (review.reviewer.attested), so it is an own version and is not packed"),
            ));
        }
        x.reviewer_thread = seat(b.text(&["review", "reviewer", "seat"]));
        if x.reviewer_thread.is_empty() {
            return Err(Outcome::no("not-certified", format!("round {round} of {block}: its review names no reviewer seat, so Evani.App can't confirm who scored it")));
        }
        if x.reviewer_thread == x.author_thread {
            return Err(Outcome::no("not-independent", format!("round {round} of {block}: the reviewer's seat is the author's own: not an independent review")));
        }
        x.score = Some(stars);
        x.independent = true;
        x.reviewer_model = model.to_string();
        x.reviewer_account = b.text(&["review", "reviewer", "account"]).or_else(|| b.text(&["review", "reviewer", "provider"])).unwrap_or("").to_string();
        x.reviewed_at = b.text(&["review", "at"]).unwrap_or("").to_string();
        x.summary = b.text(&["verdict", "why"]).unwrap_or("").to_string();
        // The chain: the picture scored is the build's; the reference is the locked one.
        let against = &review["against"];
        let scored = b.need(&["review", "against", "picture_sha256"])?;
        if !scored.eq_ignore_ascii_case(&picture_sha) {
            return Err(Outcome::no(
                "picture-hash-mismatch",
                format!("round {round} of {block}: the review scored another picture ({}) than the round's ({}): the round needs a new review", short(scored), short(&picture_sha)),
            ));
        }
        let Some(locked) = b.text(&["review", "against", "reference_sha256"]).map(str::to_ascii_lowercase) else {
            return Err(Outcome::no("not-certified", format!("round {round} of {block}: its review names no locked reference picture (review.against.reference_sha256)")));
        };
        if locked.len() != 64 || !locked.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(bad("the round bundle's review.against.reference_sha256 is not 64 hex digits".to_string()));
        }
        let reference = b.path("reference")?.ok_or_else(|| bad(format!("the round bundle {} has no `paths.reference` (the locked reference picture the round was scored against)", b.file.display())))?;
        hashed("reference picture", &reference, &locked)?;
        x.reference = Some(reference);
        x.locked_sha256 = Some(locked);
        x.reference_original = b.path("reference_original")?;
        x.reference_generator = b.text(&["reference", "generator"]).unwrap_or("").to_string();
        x.reference_made = b.text(&["reference", "made"]).unwrap_or("").to_string();
        x.reference_prompt = match b.path("prompt")? {
            Some(f) => std::fs::read_to_string(&f).map_err(|e| Outcome::no("error", format!("the round's reference prompt {} can't be read ({e}): write the round's files out again, then pack again", f.display())))?.trim().to_string(),
            None => String::new(),
        };
        let version = match &against["prompt_version"] {
            Value::Number(n) => Some(n.to_string()),
            Value::String(s) => Some(s.clone()),
            _ => None,
        };
        x.prompt = crate::commons_trust::PromptRef::from_parts(b.text(&["review", "against", "prompt_id"]).map(str::to_string), version, b.text(&["review", "against", "prompt_sha256"]).map(str::to_string))
            .map_err(|e| bad(format!("the round bundle's review.against prompt (prompt_id, prompt_version, prompt_sha256): {}", e.replace("--prompt-", "prompt_"))))?;
        // The five category scores, when the review has them (the radar chart's data).
        if review["cats"].is_object() {
            let cats = json!({ "scores": review["cats"], "reasons": review["reasons"], "total": review["total"] });
            crate::commons::categories_value(&cats.to_string(), Some(stars)).map_err(|e| bad(e.replace("--categories", "the round bundle's review (cats, total, stars)").replace("--score", "review.stars")))?;
            x.categories = Some(scratch.write("categories.json", &cats)?);
        }
    }
    // Was this package here already? (Running it twice is once.)
    let before: BTreeSet<String> = std::fs::read_dir(&x.out).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    let r = match export(&x) {
        Ok(r) => r,
        // The older command's sentence, with its code (the rules read the reason, not the command's name).
        Err(words) => return Err(Outcome::from_words(Cmd::Pack, &words.replace("commons export", "commons pack"))),
    };
    let name = r.dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut proof = json!({
        "round": round, "block": block, "block_id": block_id, "commit": commit, "merge_base": merge_base, "engine_base": base,
        "triangles": triangles, "code_sha256": r.code_sha256, "files": r.files, "dry_run": o.dry_run,
    });
    if let Some(c) = closeup {
        proof["closeup"] = c;
    }
    let text = if preflight {
        proof["preflight"] = json!(true);
        format!("{}\ncommons pack --dry-run: round {round} of {block} passes the build's preflight ({} file(s), {triangles} triangles); no review yet, so no version is named and nothing is kept", r.report, r.files)
    } else {
        let hex = r.content_hash.trim_start_matches("sha256:");
        proof["version"] = json!(short(hex));
        proof["content_hash"] = json!(r.content_hash);
        proof["bytes"] = json!(r.bytes);
        proof["dir"] = if o.dry_run { Value::Null } else { json!(r.dir.to_string_lossy().replace('\\', "/")) };
        if o.dry_run {
            format!("{}\ncommons pack --dry-run: {name} ({}), not kept", r.report, r.content_hash)
        } else {
            format!("{}\ncommons pack: {} ({})", r.report, r.dir.display(), r.content_hash)
        }
    };
    let already = !o.dry_run && before.contains(&name);
    Ok((if already { Outcome::Already(proof) } else { Outcome::Done(proof) }, text))
}

/// `commons pack --legacy-folded <the old export's arguments>`: a round folded
/// into the main branch before the rebuild. It has no round record to pack
/// from, so it packs as the old export does (the main-branch commit that still
/// holds what was scored: docs/EVANI_COMMONS.md "A round already folded"), and
/// answers as every commons command does. New rounds never come this way.
pub fn legacy_folded(o: &ExportOpts) -> (Outcome, String) {
    const NAME: &str = "commons pack --legacy-folded";
    let before: BTreeSet<String> = std::fs::read_dir(&o.out).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    let r = match export(o) {
        Ok(r) => r,
        // The older command's sentence under this name; its code comes from the sentence as it was said.
        Err(words) => return (Outcome::no(crate::commons_outcome::classify(Cmd::Pack, &words), words.replace("commons export", NAME)), String::new()),
    };
    let name = r.dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let proof = json!({
        "legacy_folded": true, "block": format!("{}@{}", o.asset, o.style), "fold": r.fold,
        "version": short(r.content_hash.trim_start_matches("sha256:")), "content_hash": r.content_hash, "bytes": r.bytes,
        "code_sha256": r.code_sha256, "files": r.files, "dry_run": o.dry_run,
        "dir": if o.dry_run { Value::Null } else { json!(r.dir.to_string_lossy().replace('\\', "/")) },
    });
    let text = if o.dry_run { format!("{}\n{NAME} --dry-run: {name} ({}), not kept", r.report, r.content_hash) } else { format!("{}\n{NAME}: {} ({})", r.report, r.dir.display(), r.content_hash) };
    let already = !o.dry_run && before.contains(&name);
    (if already { Outcome::Already(proof) } else { Outcome::Done(proof) }, text)
}

/// `cargo xtask commons pack ...`: the answer and the words for a person.
pub fn run(root: &Path, rest: &[String]) -> (Outcome, String) {
    let has = |k: &str| rest.iter().any(|a| a == k);
    let opt = |k: &str| rest.iter().position(|a| a == k).and_then(|i| rest.get(i + 1)).filter(|v| !v.starts_with("--")).cloned();
    if has("--local-only") {
        return (
            Outcome::no("local-only", "commons pack makes hand-in packages only: a local pack (`commons export --local-only`, for Load in Evani.dev) is another command's output and is never a hand-in"),
            String::new(),
        );
    }
    if has("--legacy-folded") {
        // Every other argument is the old export's own (`--round` there is the round's number).
        let args: Vec<String> = rest.iter().filter(|a| *a != "--legacy-folded" && *a != "--json").cloned().collect();
        return match ExportOpts::from_args(root, &args) {
            Ok(o) => legacy_folded(&o),
            Err(words) => (Outcome::no("bad-arguments", words.replace("commons export", "commons pack --legacy-folded")), String::new()),
        };
    }
    let Some(bundle) = opt("--round") else {
        return (Outcome::no("bad-arguments", format!("usage: cargo xtask {USAGE}")), String::new());
    };
    pack(&PackOpts { root: root.to_path_buf(), bundle: PathBuf::from(bundle), out: opt("--out").map(PathBuf::from), dry_run: has("--dry-run"), render_app: None, require_closeup: has("--require-closeup") })
}
