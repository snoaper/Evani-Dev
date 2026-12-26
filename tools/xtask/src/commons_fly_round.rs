//! A scene's fly site built from its round (docs/SCENES.md "A fly site is
//! its round's own build", 2026-12-09). The owner: "The render that took the
//! image should be what we released in the fly around, and I would expect the
//! starting position of the camera to be the starting position of that
//! rendered image."
//!
//! A package's pictures come from its `render.app` (the field), built at its
//! `engine.commit` with its `patch.diff` applied, through the round's own
//! scene module (gtram.rs, gskydome.rs, fogstage.rs ...) at view 0. So the
//! fly site is that build: a scratch worktree at the commit, the patch
//! applied and checked file by file against the package, the round's scene
//! feature plus `fly`, and the engine's free-fly camera carried onto the
//! commit in the scratch build only (evani-core's `fly.rs` and `fly/run.rs`
//! when the commit has none, and `fly-carry/evani_fly_carry.rs` in the render
//! app). The carry never edits the scene's code: the scene draws and sets its
//! own view-0 camera every frame; until the first fly input the camera stays
//! the scene's, so the start frame is the round's picture, and from then on
//! the fly camera flies freely from there.
//!
//! The start pose is what the page reports (`evani-fly-start {...}`), read by
//! `tools/studio/scene-fly-check.mjs` at the round picture's size, which also
//! puts the start frame beside the round's picture and runs the likeness
//! check (`scene-look-check.mjs`). Nothing here falls back to composing the
//! scene from the library: an item that can't be built this way is refused
//! with its reason.

use crate::commons_outcome::Outcome;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The fly carry written into the render app of a scratch build.
pub const CARRY_RS: &str = include_str!("../fly-carry/evani_fly_carry.rs");
/// The engine commit whose page-style change (styles through the CSSOM, so a
/// page under the website's CSP keeps its canvas size) is carried onto an
/// older round's commit, and its files.
pub const STYLE_FIX: &str = "4ca886e0991358d5f2278831a7f5be9a30dc6e0f";
const STYLE_FIX_FILES: [&str; 5] = [
    "crates/evani-core/src/web/mod.rs",
    "crates/evani-core/src/web/runner.rs",
    "crates/evani-core/src/web/touch.rs",
    "crates/evani-core/src/web/touch/look.rs",
    "crates/evani-render/src/gpu/mod.rs",
];
/// Where the carry's start params go in it.
const PARAMS_MARK: &str = "/*EVANI_FLY_START_PARAMS*/";

/// The refusal when the round's scene can't be found in its package or its engine.
pub const CODE_NO_SCENE: &str = "fly-round-no-scene";
/// The refusal when the round's own build can't be made (the commit or patch,
/// the carry, the web build).
pub const CODE_UNBUILDABLE: &str = "fly-round-unbuildable";

/// What a package says of the round that made its pictures.
#[derive(Debug, Clone)]
pub struct Round {
    pub key: String,
    pub style: String,
    pub name: String,
    /// The render app (`examples/proc-field/apps/proc-field`).
    pub app: String,
    /// The engine commit (40 hex).
    pub commit: String,
    pub version: String,
    /// The package's patch file and its recorded sha256 (`code.sha256`).
    pub patch: Option<PathBuf>,
    pub patch_sha256: Option<String>,
    /// `(path, sha256 after)` of every file the patch makes (None: deleted).
    pub files: Vec<(String, Option<String>, String)>,
    /// `render.scene_feature` when recorded.
    pub scene_feature: Option<String>,
    /// The view-0 picture: (file, width, height).
    pub picture: Option<(PathBuf, u32, u32)>,
    /// `staging.setup.camera.pose`, when recorded.
    pub recorded_pose: Option<Value>,
    pub content_hash: String,
    /// The tier the round's pictures were shot at (`render.tier`, else [`ROUND_TIER`]).
    pub tier: String,
    /// The sim time of the round's view-0 picture (`render.capture_seconds`), when recorded.
    pub capture_seconds: Option<f64>,
    /// The height in px the round's pictures were drawn at before they were
    /// packed down to their 1024 px JPEGs, and where that came from:
    /// `render.size` when recorded, else the reference's own PNG (asset-shoot.mjs
    /// shoots at the reference's size: guide "Capture at the reference's size").
    pub capture_height: Option<(u32, &'static str)>,
}

/// The tier every round was shot at (asset-shoot.mjs `--tier high`).
pub const ROUND_TIER: &str = "high";
/// The start hold's sim time when the package records none: about where a
/// round picture's clock stood (asset-shoot.mjs shoots on the engine's ready
/// answer, some 500 frames in).
pub const DEFAULT_CAPTURE_SECONDS: f64 = 8.0;
/// The page address switch of the start hold (fly-carry `HOLD_SWITCH`).
pub const HOLD_SWITCH: &str = "hold";
const HOLD_TIER_MARK: &str = "/*EVANI_FLY_HOLD_TIER*/\"high\"";
const HOLD_SECONDS_MARK: &str = "/*EVANI_FLY_HOLD_SECONDS*/8.0";

impl Round {
    /// The start hold's sim time.
    pub fn hold_seconds(&self) -> f64 {
        self.capture_seconds.unwrap_or(DEFAULT_CAPTURE_SECONDS)
    }
}

/// The carry's source for round `r` with its start params, tier and capture time.
pub fn carry_source(r: &Round, params: &[(String, f32)]) -> String {
    let list = params.iter().map(|(n, v)| format!("(\"{n}\", {v:?})")).collect::<Vec<_>>().join(", ");
    CARRY_RS
        .replace(PARAMS_MARK, &list)
        .replace(HOLD_TIER_MARK, &format!("{:?}", r.tier))
        .replace(HOLD_SECONDS_MARK, &format!("{:?}", r.hold_seconds()))
}

fn no(code: &str, words: String) -> Outcome {
    Outcome::no(code, words)
}

/// Read the round from a package folder.
pub fn read_round(dir: &Path) -> Result<Round, Outcome> {
    let m: Value = std::fs::read(dir.join("commons.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .ok_or_else(|| no("not-a-package", format!("{}: no readable commons.json", dir.display())))?;
    let s = |p: &str| m.pointer(p).and_then(Value::as_str).map(String::from);
    let key = s("/asset/key").ok_or_else(|| no("not-a-package", format!("{}: commons.json has no asset.key", dir.display())))?;
    let style = s("/asset/style").unwrap_or_default();
    let app = s("/render/app").ok_or_else(|| no(CODE_UNBUILDABLE, format!("{key}@{style}: the package names no render app (render.app)")))?;
    let commit = s("/engine/commit").unwrap_or_default();
    if commit.len() != 40 || !commit.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(no(CODE_UNBUILDABLE, format!("{key}@{style}: the package's engine.commit is `{commit}`, not a 40-hex commit")));
    }
    let code = m.get("code").filter(|c| !c.is_null());
    let patch = code.and_then(|c| c["patch"].as_str()).map(|p| dir.join(p));
    let files = code
        .and_then(|c| c["files"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|f| Some((f["path"].as_str()?.to_string(), f["after_sha256"].as_str().map(String::from), f["status"].as_str().unwrap_or("modified").to_string())))
        .collect();
    let picture = m["pictures"].as_array().into_iter().flatten().find(|p| p["view"].as_u64() == Some(0)).and_then(|p| {
        Some((dir.join(p["file"].as_str()?), p["width"].as_u64()? as u32, p["height"].as_u64()? as u32))
    });
    Ok(Round {
        name: s("/asset/name").unwrap_or_else(|| key.clone()),
        key,
        style,
        app,
        commit,
        version: s("/engine/version").unwrap_or_else(|| "0.1.0".into()),
        patch,
        patch_sha256: code.and_then(|c| c["sha256"].as_str()).map(String::from),
        files,
        scene_feature: s("/render/scene_feature").filter(|f| !f.is_empty()),
        picture,
        recorded_pose: m.pointer("/staging/setup/camera/pose").cloned(),
        content_hash: s("/content_hash").unwrap_or_default(),
        tier: s("/render/tier").filter(|t| !t.is_empty() && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')).unwrap_or_else(|| ROUND_TIER.to_string()),
        capture_seconds: m.pointer("/render/capture_seconds").and_then(Value::as_f64).filter(|t| t.is_finite() && (0.0..=3600.0).contains(t)),
        capture_height: capture_height(&m, dir),
    })
}

/// The height the round's pictures were drawn at (see [`Round::capture_height`]).
pub fn capture_height(m: &Value, dir: &Path) -> Option<(u32, &'static str)> {
    let ok = |h: u32| (64..=8192).contains(&h).then_some(h);
    let recorded = match m.pointer("/render/size") {
        Some(Value::String(s)) => s.split_once(['x', 'X']).and_then(|(_, h)| h.trim().parse::<u32>().ok()),
        Some(Value::Array(a)) if a.len() == 2 => a[1].as_u64().and_then(|h| u32::try_from(h).ok()),
        _ => None,
    };
    if let Some(h) = recorded.and_then(ok) {
        return Some((h, "render.size"));
    }
    let file = m.pointer("/reference/original").and_then(Value::as_str).unwrap_or("reference-original.png");
    let b = std::fs::read(dir.join(file)).ok()?;
    png_height(&b).and_then(ok).map(|h| (h, "reference-original.png"))
}

/// A PNG's height from its header.
pub fn png_height(b: &[u8]) -> Option<u32> {
    (b.len() >= 24 && b.starts_with(b"\x89PNG\r\n\x1a\n") && &b[12..16] == b"IHDR").then(|| u32::from_be_bytes([b[20], b[21], b[22], b[23]]))
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let d = Sha256::digest(bytes);
    d.iter().map(|b| format!("{b:02x}")).collect()
}

/// A file's sha256 as the package records it (line endings as LF: the
/// package is made from git's own blobs; a Windows checkout has CRLF).
pub fn lf_sha256(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().enumerate().filter(|(i, b)| !(*b == b'\r' && bytes.get(i + 1) == Some(&b'\n'))).map(|(_, b)| b).collect();
    sha256_hex(&lf)
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let o = Command::new("git").current_dir(dir).args(args).output().map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if !o.status.success() {
        return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&o.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&o.stdout).trim().to_string())
}

/// Make the scratch worktree `at` at the round's commit with its patch
/// applied, each patched file checked against the package.
pub fn prepare(root: &Path, r: &Round, at: &Path) -> Result<(), Outcome> {
    let item = format!("{}@{}", r.key, r.style);
    let bad = |w: String| no(CODE_UNBUILDABLE, format!("{item}: {w}"));
    if at.exists() {
        remove_scratch(root, at);
    }
    if let Some(p) = at.parent() {
        std::fs::create_dir_all(p).map_err(|e| bad(format!("{}: {e}", p.display())))?;
    }
    git(root, &["cat-file", "-e", &format!("{}^{{commit}}", r.commit)]).map_err(|_| bad(format!("the engine commit {} is not in this repository", r.commit)))?;
    git(root, &["worktree", "add", "--detach", &at.to_string_lossy(), &r.commit]).map_err(bad)?;
    if let Some(patch) = &r.patch {
        let body = std::fs::read(patch).map_err(|e| bad(format!("{}: {e}", patch.display())))?;
        if let Some(want) = &r.patch_sha256
            && &sha256_hex(&body) != want
        {
            return Err(bad(format!("patch.diff's sha256 is {}, not the package's code.sha256 {want}", sha256_hex(&body))));
        }
        git(at, &["apply", "--whitespace=nowarn", &patch.to_string_lossy()]).map_err(|e| bad(format!("the package's patch doesn't apply at {}: {e}", r.commit)))?;
    }
    for (path, after, status) in &r.files {
        let f = at.join(path);
        match after {
            None if status == "deleted" => {
                if f.exists() {
                    return Err(bad(format!("{path} should be deleted by the patch")));
                }
            }
            None => {}
            Some(want) => {
                let got = std::fs::read(&f).map(|b| lf_sha256(&b)).unwrap_or_default();
                if &got != want {
                    return Err(bad(format!("{path} after the patch is {got}, not the package's {want}")));
                }
            }
        }
    }
    Ok(())
}

/// Remove a scratch worktree this builder made (git's entry and its folder,
/// with its build folder inside it).
pub fn remove_scratch(root: &Path, at: &Path) {
    let _ = git(root, &["worktree", "remove", "--force", "--force", &at.to_string_lossy()]);
    if at.exists() {
        let _ = std::fs::remove_dir_all(at);
    }
    let _ = git(root, &["worktree", "prune"]);
}

const KIT_SRC: &str = "examples/proc-field/kits/evani-kit-proc-field/src/";

/// Whether the app's Cargo.toml (in the scratch) has feature `f`.
fn app_has_feature(app_toml: &str, f: &str) -> bool {
    app_toml.lines().any(|l| l.trim_start().strip_prefix(f).is_some_and(|r| r.trim_start().starts_with('=')))
}

/// The capture line the catalogue gives the round's author (ref_classes.json
/// `assets.<key>.staged.author`): its scene feature (`feature airstage of
/// examples/proc-field`) and its params (`kit.proc_field.fogstage_subject 3`).
pub fn author_capture(ref_classes: &Value, key: &str) -> (Option<String>, Vec<(String, f32)>) {
    let Some(text) = ref_classes.pointer(&format!("/assets/{key}/staged/author")).and_then(Value::as_str) else { return (None, Vec::new()) };
    let feature = text.split("feature ").nth(1).and_then(|r| {
        let w: String = r.trim_start_matches('`').chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
        r.contains("of examples/proc-field").then_some(w).filter(|w| !w.is_empty())
    });
    let mut params = Vec::new();
    for (i, _) in text.match_indices("kit.proc_field.") {
        let name: String = text[i..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.').collect();
        let rest = text[i + name.len()..].trim_start();
        let num: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
        if let Ok(v) = num.trim_end_matches('.').parse::<f32>()
            && !params.iter().any(|(n, _): &(String, f32)| *n == name)
        {
            params.push((name.trim_end_matches('.').to_string(), v));
        }
    }
    (feature, params)
}

/// The round's scene feature, read in the patched scratch `at`: the package's
/// `render.scene_feature`; else the catalogue's capture line for the item;
/// else the kit scene files the patch adds or changes (their `// evani-block
/// feature:` line, or the file's own name as a feature of the render app;
/// an added file first); else the kit feature that turns on the item's
/// library feature. `Err` when none or more than one fits.
pub fn scene_feature(r: &Round, at: &Path) -> Result<(String, String), Outcome> {
    let item = format!("{}@{}", r.key, r.style);
    let app_toml = std::fs::read_to_string(at.join(&r.app).join("Cargo.toml")).unwrap_or_default();
    if let Some(f) = &r.scene_feature {
        return Ok((f.clone(), "the package's render.scene_feature".into()));
    }
    let refs: Value = std::fs::read(at.join("catalog/procedural/ref_classes.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
    if let (Some(f), _) = author_capture(&refs, &r.key)
        && app_has_feature(&app_toml, &f)
    {
        return Ok((f, "the catalogue's capture line for the item (ref_classes.json staged.author)".into()));
    }
    let mut found: Vec<(String, bool)> = Vec::new();
    for (path, _, status) in &r.files {
        let Some(file) = path.strip_prefix(KIT_SRC).filter(|f| f.ends_with(".rs") && !f.contains('/')) else { continue };
        let text = std::fs::read_to_string(at.join(path)).unwrap_or_default();
        let header = text.lines().take(12).find_map(|l| l.trim().strip_prefix("// evani-block feature:").map(|f| f.trim().to_string()));
        // (The file's own feature: its header's, else its name.)
        let stem = header.clone().unwrap_or_else(|| file.trim_end_matches(".rs").to_string());
        // A Gothic round of a shared scene is shot in its Gothic variant:
        // `g<scene>`, an app feature built on the scene and chosen in the
        // scene's own file (`cfg!(feature = "gflat")`; the Gothic plain,
        // flat.rs, 2026-12-09: `flat` alone draws the photoreal meadow).
        // (Named `g<scene>` or `<scene>-gothic`: the Gothic wave foam's
        // `foam-gothic`, 2026-12-09.)
        let variant = [format!("g{stem}"), format!("{stem}-gothic")].into_iter().find(|v| {
            r.style == "gothic" && text.contains(&format!("feature = \"{v}\"")) && app_toml.lines().any(|l| l.trim_start().starts_with(&format!("{v} = [\"{stem}\"")))
        });
        let f = variant.unwrap_or(stem);
        if app_has_feature(&app_toml, &f) && !found.iter().any(|(x, _)| *x == f) {
            found.push((f, status == "added"));
        }
    }
    let added: Vec<&String> = found.iter().filter(|(_, a)| *a).map(|(f, _)| f).collect();
    match (added.len(), found.len()) {
        (1, _) => return Ok((added[0].clone(), "the kit scene file the round's patch adds".into())),
        (0, 1) => return Ok((found[0].0.clone(), "the kit scene file the round's patch changes".into())),
        (0, 0) => {}
        _ => return Err(no(CODE_NO_SCENE, format!("{item}: the patch touches more than one scene ({}); the package doesn't say which took its pictures (render.scene_feature)", found.iter().map(|(f, _)| f.as_str()).collect::<Vec<_>>().join(", ")))),
    }
    // A scene that was already in the engine: the kit feature that turns on the item.
    let kit_toml = std::fs::read_to_string(at.join("examples/proc-field/kits/evani-kit-proc-field/Cargo.toml")).unwrap_or_default();
    let lib = format!("\"evani-procedural-lib/{}\"", r.key);
    let kit: Vec<String> = kit_toml
        .lines()
        .filter(|l| l.contains(&lib))
        .filter_map(|l| l.split_once('=').map(|(n, _)| n.trim().to_string()))
        .filter(|n| !n.is_empty() && !n.starts_with('#') && !n.starts_with("procedural") && n != "default" && n != "community" && n != "commons" && app_has_feature(&app_toml, n))
        .collect();
    match kit.as_slice() {
        [one] => Ok((one.clone(), "the kit feature that turns the item on".into())),
        [] => Err(no(CODE_NO_SCENE, format!("{item}: no scene of its round found: the package has no render.scene_feature, the catalogue no capture line, the patch no kit scene file, and no kit feature turns {} on", r.key))),
        many => Err(no(CODE_NO_SCENE, format!("{item}: several scenes turn {} on ({}) and the package doesn't say which took its pictures (render.scene_feature)", r.key, many.join(", ")))),
    }
}

/// The round's start params: the catalogue's capture line's, and the scene's
/// `<scene>_style` (the round's art style's number) when the scene has one.
pub fn start_params(r: &Round, at: &Path, scene: &str, style_num: Option<u32>) -> Vec<(String, f32)> {
    let refs: Value = std::fs::read(at.join("catalog/procedural/ref_classes.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
    let (_, mut params) = author_capture(&refs, &r.key);
    // The scene's source (its feature's module, or the fog staging's).
    let module = if scene == "airstage" { "fogstage" } else { scene };
    let src = std::fs::read_to_string(at.join(KIT_SRC).join(format!("{module}.rs"))).unwrap_or_default();
    let style_param = format!("kit.proc_field.{module}_style");
    if let Some(n) = style_num
        && src.contains(&format!("\"{style_param}\""))
        && !params.iter().any(|(p, _)| *p == style_param)
    {
        params.push((style_param, n as f32));
    }
    // View 0 is the round's picture, whatever the scene's default.
    let view = format!("kit.proc_field.{module}_view");
    if src.contains(&format!("\"{view}\"")) {
        params.retain(|(p, _)| *p != view);
        params.push((view, 0.0));
    }
    params
}

/// Carry the engine's free-fly camera onto the scratch `at` (only what the
/// commit lacks) and put the carry into its render app. Returns what was
/// carried.
pub fn carry(root: &Path, r: &Round, at: &Path, params: &[(String, f32)]) -> Result<Vec<String>, Outcome> {
    let item = format!("{}@{}", r.key, r.style);
    let bad = |w: String| no(CODE_UNBUILDABLE, format!("{item}: carrying free-fly onto {}: {w}", &r.commit[..12]));
    let mut done = Vec::new();
    let core = at.join("crates/evani-core");
    if !core.join("src/fly.rs").is_file() {
        std::fs::create_dir_all(core.join("src/fly")).map_err(|e| bad(e.to_string()))?;
        for rel in ["src/fly.rs", "src/fly/run.rs"] {
            std::fs::copy(root.join("crates/evani-core").join(rel), core.join(rel)).map_err(|e| bad(format!("crates/evani-core/{rel}: {e}")))?;
        }
        let lib = std::fs::read_to_string(core.join("src/lib.rs")).map_err(|e| bad(e.to_string()))?;
        if !lib.lines().any(|l| l.trim() == "pub mod fly;") {
            let lib = lib.replacen("pub mod expr;", "pub mod expr;\npub mod fly;", 1);
            if !lib.contains("pub mod fly;") {
                return Err(bad("evani-core's lib.rs has no `pub mod expr;` to put `pub mod fly;` beside".into()));
            }
            std::fs::write(core.join("src/lib.rs"), lib).map_err(|e| bad(e.to_string()))?;
        }
        done.push("evani-core fly.rs and fly/run.rs (the engine's free-fly camera)".to_string());
    }
    // The page's own styles through the CSSOM (engine 4ca886e09, 2026-12-08):
    // the website's scene frame blocks style attributes, and an engine before
    // it set the canvas's size and the overlay that way. Page plumbing only:
    // nothing the scene draws changes.
    let web = std::fs::read_to_string(core.join("src/web/mod.rs")).unwrap_or_default();
    if !web.contains("fn set_style(") {
        let diff = Command::new("git")
            .current_dir(root)
            .args(["diff", "--no-color", &format!("{STYLE_FIX}^"), STYLE_FIX, "--"])
            .args(STYLE_FIX_FILES)
            .output()
            .map_err(|e| bad(format!("git diff {STYLE_FIX}: {e}")))?;
        if !diff.status.success() || diff.stdout.is_empty() {
            return Err(bad(format!("the engine's CSSOM style fix ({}) can't be read from this repository", &STYLE_FIX[..9])));
        }
        let file = at.join(".evani-style-fix.diff");
        std::fs::write(&file, &diff.stdout).map_err(|e| bad(e.to_string()))?;
        let applied = git(at, &["apply", "--3way", "--whitespace=nowarn", &file.to_string_lossy()]);
        let _ = std::fs::remove_file(&file);
        applied.map_err(|e| bad(format!("the engine's CSSOM style fix ({}) doesn't apply: {e}", &STYLE_FIX[..9])))?;
        done.push(format!("the engine's CSSOM page styles ({}: canvas, overlay and touch controls styled without style attributes)", &STYLE_FIX[..9]));
    }
    let core_toml = std::fs::read_to_string(core.join("Cargo.toml")).map_err(|e| bad(e.to_string()))?;
    if !app_has_feature(&core_toml, "fly") {
        if !app_has_feature(&core_toml, "pointer-lock") || !app_has_feature(&core_toml, "touch-look") {
            return Err(bad("evani-core has no `pointer-lock` or `touch-look` feature for the fly camera".into()));
        }
        let t = core_toml.replacen("pointer-lock = []", "pointer-lock = []\nfly = [\"pointer-lock\"]", 1);
        if !app_has_feature(&t, "fly") {
            return Err(bad("evani-core's Cargo.toml has no `pointer-lock = []` line to put `fly` beside".into()));
        }
        std::fs::write(core.join("Cargo.toml"), t).map_err(|e| bad(e.to_string()))?;
        done.push("evani-core's `fly` feature".to_string());
    }
    let app = at.join(&r.app);
    std::fs::write(app.join("src/evani_fly_carry.rs"), carry_source(r, params)).map_err(|e| bad(e.to_string()))?;
    let main_rs = std::fs::read_to_string(app.join("src/main.rs")).map_err(|e| bad(e.to_string()))?;
    const RUN: &str = "evani_core::web::run(build_app());";
    if !main_rs.contains(RUN) || !main_rs.contains("use evani_core::App;") {
        return Err(bad(format!("the render app's main.rs has no `{RUN}` (or no `use evani_core::App;`) to start the carry from")));
    }
    let main_rs = main_rs
        .replacen("use evani_core::App;", "#[cfg(feature = \"fly\")]\nmod evani_fly_carry;\nuse evani_core::App;", 1)
        .replacen(RUN, &format!("#[cfg(feature = \"fly\")]\n    evani_core::web::run(evani_fly_carry::carry(build_app()));\n    #[cfg(not(feature = \"fly\"))]\n    {RUN}"), 1);
    std::fs::write(app.join("src/main.rs"), main_rs).map_err(|e| bad(e.to_string()))?;
    let toml = std::fs::read_to_string(app.join("Cargo.toml")).map_err(|e| bad(e.to_string()))?;
    if app_has_feature(&toml, "fly") {
        return Err(bad("the render app already has a `fly` feature of its own".into()));
    }
    const WASM: &str = "[target.'cfg(target_arch = \"wasm32\")'.dependencies]";
    // (The carry's page flag uses web-sys's own js-sys: no new dependency.)
    if !toml.contains("[features]") || !toml.contains(WASM) || !toml.contains("web-sys") {
        return Err(bad("the render app's Cargo.toml has no [features], or no web-sys for wasm32".into()));
    }
    let toml = toml
        .replacen("[features]", "[features]\n# Free-fly carried onto this commit for its fly site (cargo xtask commons fly).\nfly = [\"evani-core/fly\", \"evani-core/touch\", \"evani-core/touch-look\"]", 1);
    std::fs::write(app.join("Cargo.toml"), toml).map_err(|e| bad(e.to_string()))?;
    done.push(format!("the render app's `fly` feature and evani_fly_carry.rs ({} start params; the start hold at the {} tier and {} s, `{HOLD_SWITCH}=0` turns it off)", params.len(), r.tier, r.hold_seconds()));
    Ok(done)
}

/// The web build of the scratch's render app with `features` into `out`.
pub fn web_build(r: &Round, at: &Path, features: &[String], out: &Path) -> Result<u64, Outcome> {
    let item = format!("{}@{}", r.key, r.style);
    let t0 = std::time::Instant::now();
    let mut cmd = Command::new("trunk");
    cmd.env_remove("NO_COLOR")
        .env("CARGO_TARGET_DIR", at.join("target"))
        .current_dir(at.join(&r.app))
        .args(["build", "--release", "--no-default-features", "--public-url", "./", "--features", &features.join(",")])
        .arg("--dist")
        .arg(out)
        .stdout(std::process::Stdio::from(std::io::stderr()))
        .stderr(std::process::Stdio::inherit());
    if std::env::var_os("CARGO_BUILD_JOBS").is_none() {
        cmd.env("CARGO_BUILD_JOBS", "6");
    }
    let status = cmd.status().map_err(|e| no(CODE_UNBUILDABLE, format!("{item}: trunk could not start: {e}")))?;
    if !status.success() || !out.join("index.html").is_file() {
        return Err(no(CODE_UNBUILDABLE, format!("{item}: the web build of {} at {} with `{}` failed (trunk exit {:?}); its output is above", r.app, &r.commit[..12], features.join(","), status.code())));
    }
    Ok(t0.elapsed().as_secs())
}

/// The tier file: the engine starts at the round's own tier (`high`, as
/// asset-shoot.mjs shot every round) unless the visitor saved one; and, for a
/// round with a known capture height, the round's pixel floor ([`pixel_floor_js`]).
pub const TIER_FILE: &str = "evani-tier.js";

/// The most the pixel floor multiplies the window's own pixels by.
pub const MAX_PIXEL_MULTIPLIER: f64 = 4.0;

/// The page's pixel floor (2026-12-10). A round's pictures were drawn at the
/// reference's size (the Gothic tram 1672 x 941, the mountains' two-view sheet
/// 1086 x 724 a view) and packed down to 1024 px wide; its scene's ink,
/// outlines and edge tests are in pixels, so a page drawn natively in a smaller
/// window drew them up to twice as heavy (the tram's dark flecks and cobble
/// joints, the mountains' black dashes, ridge line and rings). So the page never
/// draws under the round's capture height: the device pixel ratio the engine
/// reads is raised to `capture height / canvas CSS height` (at most
/// [`MAX_PIXEL_MULTIPLIER`] times the real one; the tier's DPR cap still applies) and
/// the browser scales the canvas down into the window, as the round picture
/// was. A window already that many device pixels tall is untouched.
pub fn pixel_floor_js(capture_h: u32) -> String {
    format!(
        "// The round's pixel floor: its pictures were drawn {capture_h} px tall; the page never draws under that (cargo xtask commons fly, docs/SCENES.md \"The pixel floor\").\n(() => {{ try {{ const H = {capture_h}, MAX = {MAX_PIXEL_MULTIPLIER:?}, w = window, d = Object.getOwnPropertyDescriptor(w, \"devicePixelRatio\"), g = d && d.get; if (!g || !d.configurable) return; Object.defineProperty(w, \"devicePixelRatio\", {{ configurable: true, enumerable: d.enumerable, get() {{ const real = Number(g.call(w)) || 1, c = document.getElementById(\"evani-canvas\"), h = (c && c.clientHeight) || w.innerHeight || H; return Math.max(real, Math.min(real * MAX, H / h)); }} }}); }} catch (e) {{ /* the browser's own ratio */ }} }})();\n"
    )
}

/// Put the tier file into `index.html` right after the loader (the loader stays first).
pub fn put_tier(site: &Path, tier: &str, capture_h: Option<u32>) -> Result<(), Outcome> {
    let tier: String = tier.chars().filter(char::is_ascii_alphanumeric).collect();
    let mut js = format!(
        "// The round's own tier ({tier}) when the visitor has saved none (cargo xtask commons fly).\n(() => {{ try {{ const R = /^evani:[^:]+:render\\.tier$/, P = Storage.prototype, g = P.getItem; P.getItem = function (k) {{ const v = g.call(this, k); return v === null && R.test(String(k)) ? {tier:?} : v; }}; }} catch (e) {{ /* no storage */ }} }})();\n"
    );
    if let Some(h) = capture_h {
        js.push_str(&pixel_floor_js(h));
    }
    std::fs::write(site.join(TIER_FILE), js).map_err(|e| no("build-failed", e.to_string()))?;
    let index = site.join("index.html");
    let html = std::fs::read_to_string(&index).map_err(|e| no("build-failed", e.to_string()))?;
    if html.contains(TIER_FILE) {
        return Ok(());
    }
    let tag = format!("<script src=\"./{TIER_FILE}\"></script>");
    let loader = format!("src=\"{}\"></script>", crate::publish::LOADER_FILE);
    let html = match html.find(&loader) {
        Some(i) => format!("{}{tag}{}", &html[..i + loader.len()], &html[i + loader.len()..]),
        None => html.replacen("</head>", &format!("{tag}</head>"), 1),
    };
    std::fs::write(&index, html).map_err(|e| no("build-failed", e.to_string()))
}

/// The start block of the stamp from the page's view-0 pose.
pub fn start_block(view0: &Value, aspect: f64) -> Option<Value> {
    let v3 = |k: &str| -> Option<Vec<f64>> {
        let a = view0[k].as_array()?;
        (a.len() == 3).then(|| a.iter().filter_map(Value::as_f64).collect::<Vec<_>>()).filter(|v| v.len() == 3)
    };
    let fov = view0["fov_y_deg"].as_f64()?;
    Some(json!({ "position": v3("position")?, "target": v3("target")?, "up": v3("up")?, "fov_y_deg": fov, "aspect": (aspect * 1e6).round() / 1e6, "from": "view0" }))
}

/// Why `start` differs from the package's recorded `staging.setup.camera.pose`
/// (beyond 1 mm and 0.01 degrees), if it does.
pub fn pose_mismatch(start: &Value, recorded: &Value) -> Option<String> {
    let v = |o: &Value, k: &[&str]| k.iter().find_map(|k| o[*k].as_array()).map(|a| a.iter().filter_map(Value::as_f64).collect::<Vec<f64>>());
    let (sp, rp) = (v(start, &["position"])?, v(recorded, &["position", "eye"])?);
    let dist = sp.iter().zip(&rp).map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt();
    if sp.len() != 3 || rp.len() != 3 || dist > 0.001 {
        return Some(format!("the start position {sp:?} is {dist:.4} m from the recorded {rp:?}"));
    }
    let dir = |o: &Value, p: &[f64]| v(o, &["target"]).map(|t| t.iter().zip(p).map(|(a, b)| a - b).collect::<Vec<f64>>());
    if let (Some(a), Some(b)) = (dir(start, &sp), dir(recorded, &rp)) {
        let n = |x: &[f64]| x.iter().map(|c| c * c).sum::<f64>().sqrt().max(1e-12);
        let cos = (a.iter().zip(&b).map(|(x, y)| x * y).sum::<f64>() / (n(&a) * n(&b))).clamp(-1.0, 1.0);
        let deg = cos.acos().to_degrees();
        if deg > 0.01 {
            return Some(format!("the start view is turned {deg:.4} degrees from the recorded one"));
        }
    }
    if let (Some(a), Some(b)) = (start["fov_y_deg"].as_f64(), recorded["fov_y_deg"].as_f64())
        && (a - b).abs() > 0.01
    {
        return Some(format!("the start field of view {a} is not the recorded {b}"));
    }
    None
}

/// The art style's catalogue number (`gothic` -> its `WK<n>`), when known.
pub fn style_number(root: &Path, style: &str) -> Option<u32> {
    let styles = std::fs::read(root.join(crate::commons_scene::STYLES_FILE)).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).map(|v| crate::commons_scene::read_styles(&v)).unwrap_or_default();
    let wk = if style.starts_with("WK") { style.to_string() } else { styles.iter().find(|s| s.id == style).map(|s| s.wk.clone())? };
    wk.trim_start_matches("WK").parse().ok()
}

/// How [`build`] runs.
#[derive(Debug, Clone)]
pub struct Opts {
    /// The folder scratch worktrees go in (`<scratch>/<key>@<style>`).
    pub scratch: PathBuf,
    /// Keep the scratch worktree and its build folder afterwards.
    pub keep_scratch: bool,
    /// The check's port (never 8096) and its pictures' folder.
    pub port: u16,
    pub checks: PathBuf,
    pub max_mb: f64,
    /// The live content hash the stamp must carry (`--all-live`).
    pub live_hash: Option<String>,
}

/// The default scratch folder: `EVANI_FLY_SCRATCH`, else the project's
/// `.evani/tmp/fly-scratch`.
pub fn default_scratch(root: &Path) -> PathBuf {
    std::env::var_os("EVANI_FLY_SCRATCH").map_or_else(|| root.join(".evani/tmp/fly-scratch"), PathBuf::from)
}

fn files_and_bytes(dir: &Path) -> (usize, u64) {
    let mut out = (0, 0);
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            let (f, b) = files_and_bytes(&p);
            out = (out.0 + f, out.1 + b);
        } else {
            out = (out.0 + 1, out.1 + std::fs::metadata(&p).map_or(0, |m| m.len()));
        }
    }
    out
}

/// Build package `pkg`'s fly site into `out` from its round (see the module
/// doc), check it headless and muted, and stamp it. `Ok` carries the build
/// and the check (whose `problems` say whether it passed); `Err` an item that
/// can't be built this way.
pub fn build(root: &Path, pkg: &Path, out: &Path, o: &Opts) -> Result<Value, Outcome> {
    let r = read_round(pkg)?;
    let item = format!("{}@{}", r.key, r.style);
    let at = o.scratch.join(&item);
    eprintln!("commons fly: {item}: its round's own build: {} at {} with its patch, in {}", r.app, &r.commit[..12], at.display());
    let t0 = std::time::Instant::now();
    let made = prepare(root, &r, &at).and_then(|()| {
        let (scene, why) = scene_feature(&r, &at)?;
        let params = start_params(&r, &at, &scene, style_number(root, &r.style));
        eprintln!("commons fly: {item}: scene `{scene}` ({why}); start params {params:?}");
        let carried = carry(root, &r, &at, &params)?;
        if out.exists() {
            std::fs::remove_dir_all(out).map_err(|e| no("error", format!("{}: {e}", out.display())))?;
        }
        std::fs::create_dir_all(out).map_err(|e| no("error", format!("{}: {e}", out.display())))?;
        web_build(&r, &at, &[scene.clone(), "fly".into()], out)?;
        Ok((scene, why, params, carried))
    });
    if !o.keep_scratch {
        remove_scratch(root, &at);
    }
    let (scene, why, params, carried) = made?;
    crate::commons_fly::loader(root, out, &r.name)?;
    put_tier(out, &r.tier, r.capture_height.map(|c| c.0))?;
    let moved = crate::commons_fly::externalise(out)?;
    let item_block = crate::commons_load::package_plan(root, pkg).ok().map(|p| p["item"].clone()).filter(Value::is_object).unwrap_or_else(|| json!({ "key": r.key, "name": r.name, "style": r.style, "kind": "scene" }));
    let folder = pkg.file_name().map(|n| n.to_string_lossy().into_owned());
    let mut stamp = json!({
        "format": crate::commons_fly::SITE_FORMAT, "item": item_block, "entry": "index.html", "mode": "free-fly", "character": false,
        "features": [scene, "fly"], "loader": crate::publish::LOADER_FILE, "tier": r.tier,
        "hold": { "switch": HOLD_SWITCH, "default": "on", "off": format!("?{HOLD_SWITCH}=0"), "tier": r.tier, "time_s": r.hold_seconds(), "time_from": if r.capture_seconds.is_some() { "render.capture_seconds" } else { "default" }, "release": "the first fly input, or 10 s after window.__engine.readyState().ready" },
        "pixels": r.capture_height.map_or(Value::Null, |(h, from)| json!({ "capture_height": h, "from": from, "floor": "the page draws at least this many px tall and the browser scales it down into the window (evani-tier.js)" })),
        "start_params": params.iter().map(|(n, v)| (n.clone(), json!(v))).collect::<serde_json::Map<String, Value>>(),
        "ready": { "console": "evani-fly {\"mode\":\"free-fly\",\"ready\":true,...}", "window": "window.__evaniFly.ready === true", "start": "evani-fly-start {\"position\":[..],\"target\":[..],\"up\":[..],\"fov_y_deg\":n}" },
        "controls": "WASD fly, mouse look (click locks the pointer; Esc lets go), Space up, Ctrl down, Shift faster, P pause",
        "package": { "content_hash": r.content_hash, "folder": folder },
        "engine": { "version": r.version, "commit": r.commit },
        "scene": { "app": r.app, "feature": scene, "engine_commit": r.commit, "patch_sha256": r.patch_sha256, "found_by": why },
        "start": Value::Null,
        "carried": carried, "built_with": crate::commons_fly::built_engine(root), "inline_moved": moved,
    });
    let write = |s: &Value| std::fs::write(out.join("evani-fly.json"), format!("{s:#}\n")).map_err(|e| no("error", e.to_string()));
    write(&stamp)?;
    let build_seconds = t0.elapsed().as_secs();
    // The check, at the round picture's size, beside its picture.
    let _ = std::fs::create_dir_all(&o.checks);
    let (w, h) = r.picture.as_ref().map_or((1280, 720), |p| (p.1, p.2));
    // A two-view round sheet (guide "Two views": view 0 left, view 1 right,
    // each half the width) holds view 0 in its left half, shot at that size.
    let panel = f64::from(w) >= 1.8 * f64::from(h);
    let (w, h) = if panel { (w / 2, h) } else { (w, h) };
    let mut cmd = Command::new("node");
    cmd.arg(root.join("tools/studio/scene-fly-check.mjs")).arg(out).args(["--port", &o.port.to_string(), "--timeout", "300", "--max-mb", &o.max_mb.to_string(), "--item", &item, "--size", &format!("{w}x{h}")]);
    if let Some(hh) = &o.live_hash {
        cmd.args(["--live-hash", hh]);
    }
    cmd.arg("--start").arg(o.checks.join("start.png")).arg("--log").arg(o.checks.join("console.log"));
    if let Some((pic, _, _)) = &r.picture {
        cmd.arg("--round").arg(pic).arg("--side").arg(o.checks.join("side-by-side.png")).args(["--round-panel", if panel { "left" } else { "whole" }]);
    }
    eprintln!("commons fly: {item}: checking it headless and muted on port {}, at its round picture's size {w}x{h}", o.port);
    let mut c = match cmd.output() {
        Ok(x) => crate::commons_fly_live::check_result(&String::from_utf8_lossy(&x.stdout)).unwrap_or_else(|| json!({ "ok": false, "problems": [format!("scene-fly-check gave no result (exit {:?}): {}", x.status.code(), String::from_utf8_lossy(&x.stderr).chars().take(400).collect::<String>())] })),
        Err(e) => json!({ "ok": false, "problems": [format!("node could not start: {e}")] }),
    };
    let mut extra: Vec<String> = Vec::new();
    if r.picture.is_none() {
        extra.push("the package has no view-0 picture to hold the start frame against".into());
    }
    let start = c.get("view0").and_then(|v| start_block(v, f64::from(w) / f64::from(h)));
    match &start {
        None => extra.push("the page reported no view-0 pose (`evani-fly-start`)".into()),
        Some(s) => {
            if let Some(p) = &r.recorded_pose
                && let Some(why) = pose_mismatch(s, p)
            {
                extra.push(format!("the start is not the package's recorded staging.setup.camera.pose: {why}"));
            }
        }
    }
    let was_ok = c["ok"].as_bool() == Some(true);
    if let Some(p) = c["problems"].as_array_mut() {
        p.extend(extra.into_iter().map(Value::from));
        let ok = was_ok && p.is_empty();
        c["ok"] = json!(ok);
    }
    let _ = std::fs::write(o.checks.join("check.json"), format!("{c:#}\n"));
    stamp["start"] = start.clone().unwrap_or(Value::Null);
    write(&stamp)?;
    let (files, bytes) = files_and_bytes(out);
    Ok(json!({
        "item": stamp["item"], "dir": out.to_string_lossy().replace('\\', "/"), "entry": "index.html", "mode": "free-fly",
        "features": stamp["features"], "undrawn": [], "files": files, "bytes": bytes, "seconds": build_seconds,
        "built_from": "round", "scene": stamp["scene"], "start": stamp["start"], "engine": stamp["engine"], "start_params": stamp["start_params"],
        "round_picture": r.picture.as_ref().map(|p| p.0.to_string_lossy().replace('\\', "/")),
        "side_by_side": c["side_by_side"], "likeness": c["likeness"], "check": c,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalogue_capture_line_gives_the_scene_and_its_params() {
        let refs = json!({ "assets": { "sky-cloud-layers": { "staged": { "author": "Capture the round in the dev scene `fogstage` (feature airstage of examples/proc-field; kit.proc_field.fogstage_subject 3, kit.proc_field.fogstage_view 0, the reference view): the same grey blocks." } } } });
        let (f, p) = author_capture(&refs, "sky-cloud-layers");
        assert_eq!(f.as_deref(), Some("airstage"));
        assert_eq!(p, vec![("kit.proc_field.fogstage_subject".to_string(), 3.0), ("kit.proc_field.fogstage_view".to_string(), 0.0)]);
        assert_eq!(author_capture(&refs, "sky-rain"), (None, Vec::new()));
    }

    #[test]
    fn a_patched_file_is_hashed_as_the_package_records_it() {
        assert_eq!(lf_sha256(b"a\r\nb\n"), lf_sha256(b"a\nb\n"));
        assert_ne!(lf_sha256(b"a\rb"), lf_sha256(b"ab"));
    }

    #[test]
    fn the_start_is_the_view0_pose_and_must_equal_a_recorded_one() {
        let v = json!({ "position": [0.25, 1.9, 3.6], "target": [-15.3, -8.5, -94.6], "up": [0.0, 1.0, 0.0], "fov_y_deg": 36.0 });
        let s = start_block(&v, 1024.0 / 576.0).unwrap_or_default();
        assert_eq!(s["from"], "view0");
        assert_eq!(s["aspect"], json!(1.777778));
        assert_eq!(s["position"], json!([0.25, 1.9, 3.6]));
        assert!(pose_mismatch(&s, &v).is_none());
        let far = json!({ "position": [0.25, 1.9, 3.602], "target": [-15.3, -8.5, -94.6], "fov_y_deg": 36.0 });
        assert!(pose_mismatch(&s, &far).is_some_and(|w| w.contains("m from")));
        let turned = json!({ "eye": [0.25, 1.9, 3.6], "target": [-14.3, -8.5, -94.6], "fov_y_deg": 36.0 });
        assert!(pose_mismatch(&s, &turned).is_some_and(|w| w.contains("degrees")));
        assert!(start_block(&json!({ "position": [1, 2] }), 1.0).is_none());
    }

    #[test]
    fn the_carry_has_its_params_mark_and_never_draws() {
        assert!(CARRY_RS.contains(PARAMS_MARK));
        assert!(CARRY_RS.contains("fn carry(mut app: App) -> App"));
        // It never draws a mesh or touches the scene's code: it only reads and sets the camera.
        assert!(!CARRY_RS.contains("draw_mesh"));
    }

    #[test]
    fn the_carry_holds_the_round_tier_and_capture_time() {
        assert!(CARRY_RS.contains(HOLD_TIER_MARK) && CARRY_RS.contains(HOLD_SECONDS_MARK));
        assert!(CARRY_RS.contains(&format!("pub const HOLD_SWITCH: &str = \"{HOLD_SWITCH}\";")));
        let mut r = Round {
            key: "water-wave-foam".into(), style: "gothic".into(), name: "Wave foam".into(), app: "examples/proc-field/apps/proc-field".into(),
            commit: "a".repeat(40), version: "0.1.0".into(), patch: None, patch_sha256: None, files: Vec::new(), scene_feature: None,
            picture: None, recorded_pose: None, content_hash: String::new(), tier: ROUND_TIER.into(), capture_seconds: None, capture_height: None,
        };
        let src = carry_source(&r, &[("kit.proc_field.foam_view".into(), 0.0)]);
        assert!(src.contains("const HOLD_TIER: &str = \"high\";") && src.contains("const HOLD_SECONDS: f64 = 8.0;"), "the default hold");
        assert!(src.contains("(\"kit.proc_field.foam_view\", 0.0)"));
        r.tier = "ultra".into();
        r.capture_seconds = Some(12.5);
        let src = carry_source(&r, &[]);
        assert!(src.contains("const HOLD_TIER: &str = \"ultra\";") && src.contains("const HOLD_SECONDS: f64 = 12.5;"), "the package's own");
        assert!(!src.contains("EVANI_FLY_HOLD"));
    }

    /// The pixel floor (docs/SCENES.md "The pixel floor"): the round's capture
    /// height from `render.size`, else the reference's own PNG; the tier file
    /// carries it, and a round without one gets the tier alone.
    #[test]
    fn the_page_draws_at_least_at_the_rounds_capture_height() {
        let dir = std::env::temp_dir().join(format!("evani-fly-floor-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // A 1672 x 941 PNG header (the Gothic tram's reference and capture size).
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        png.extend_from_slice(&1672u32.to_be_bytes());
        png.extend_from_slice(&941u32.to_be_bytes());
        png.extend_from_slice(&[8, 2, 0, 0, 0]);
        assert_eq!(png_height(&png), Some(941));
        assert_eq!(png_height(b"not a png at all, not at all"), None);
        std::fs::write(dir.join("reference-original.png"), &png).unwrap();
        let none = json!({ "render": { "size": null } });
        assert_eq!(capture_height(&none, &dir), Some((941, "reference-original.png")));
        assert_eq!(capture_height(&json!({ "render": { "size": "1536x1024" } }), &dir), Some((1024, "render.size")));
        assert_eq!(capture_height(&json!({ "render": { "size": [2172, 724] } }), &dir), Some((724, "render.size")));
        assert_eq!(capture_height(&none, &dir.join("missing")), None);
        let site = dir.join("site");
        std::fs::create_dir_all(&site).unwrap();
        let page = "<html><head><script src=\"evani-loader.js\"></script></head><body><canvas id=\"evani-canvas\"></canvas></body></html>";
        std::fs::write(site.join("index.html"), page).unwrap();
        put_tier(&site, "high", Some(941)).unwrap();
        let js = std::fs::read_to_string(site.join(TIER_FILE)).unwrap();
        assert!(js.contains("? \"high\" : v") && js.contains("const H = 941, MAX = 4.0"), "{js}");
        assert!(js.contains("Math.max(real, Math.min(real * MAX, H / h))") && js.contains("\"evani-canvas\""));
        let html = std::fs::read_to_string(site.join("index.html")).unwrap();
        assert!(html.contains("evani-loader.js\"></script><script src=\"./evani-tier.js\"></script>"), "after the loader: {html}");
        put_tier(&site, "high", None).unwrap();
        assert!(!std::fs::read_to_string(site.join(TIER_FILE)).unwrap().contains("devicePixelRatio"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_refusals_are_listed() {
        for c in [CODE_NO_SCENE, CODE_UNBUILDABLE] {
            assert!(crate::commons_outcome::code(c).is_some_and(|x| x.is_final), "{c}");
        }
    }
}
