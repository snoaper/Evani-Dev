//! The free-fly gate (docs/SCENES.md "Free-fly"): every scene Evani makes
//! loads into the engine's free-fly camera, with no character. A scene round
//! whose engine can't (the render app without its `fly` feature, the kit
//! without `scenefly.rs`, evani-core without its fly camera: a round made on
//! an engine from before free-fly, or one that takes it out) is refused at
//! `commons pack` with `no-free-fly`, and goes back to its author to merge
//! the main branch in. A community scene's compose refuses the same way when
//! its native run reports it is not in free-fly (commons_scene.rs).
//!
//! The check reads the round's own commit (`build.commit`), never the
//! working tree: the package is built from that commit.

use crate::commons_outcome::Outcome;
use serde_json::Value;
use std::path::Path;

/// The refusal's code (commons_outcome.rs `CODES`).
pub const CODE: &str = "no-free-fly";

/// What an engine needs to fly a scene: (file, a line it must hold, what it is).
pub const NEEDS: &[(&str, &str, &str)] = &[
    ("examples/proc-field/apps/commons-render/Cargo.toml", "fly = [", "the render app's `fly` feature"),
    ("examples/proc-field/kits/evani-kit-proc-field/src/scenefly.rs", "pub fn build(", "the field's free-fly for scenes (`scenefly.rs`)"),
    ("crates/evani-core/src/fly/run.rs", "pub fn install(", "evani-core's free-fly camera (`fly::install`)"),
];

/// The fix the refusal names.
pub const FIX: &str = "fix: merge the main branch into the round (its engine is from before free-fly, or the round takes free-fly out), rebuild, then pack again; never remove the render app's `fly` feature, `scenefly.rs` or evani-core's `fly` module";

/// Whether the item is a scene (judged as one, or a scene-class or landscape
/// item of the library at `commit`).
pub fn is_scene(root: &Path, commit: &str, asset: &str, judged_as: Option<&str>) -> bool {
    if judged_as == Some("scene") {
        return true;
    }
    if judged_as.is_some() {
        return false;
    }
    let read = |rel: &str| crate::commons::git_show_pub(root, commit, rel).and_then(|b| serde_json::from_slice::<Value>(&b).ok());
    if read("catalog/procedural/blocks.json").is_some_and(|b| b["landscapes"].get(asset).is_some()) {
        return true;
    }
    read("catalog/procedural/library.json").is_some_and(|l| {
        l["categories"].as_array().into_iter().flatten().any(|c| {
            c["assets"].as_array().into_iter().flatten().any(|a| a["feature"].as_str() == Some(asset) && a.get("ref_class").or_else(|| c.get("ref_class")).and_then(Value::as_str) == Some("scene"))
        })
    })
}

/// What the engine at `commit` lacks to fly a scene (empty: it flies).
pub fn missing_at(root: &Path, commit: &str) -> Vec<&'static str> {
    NEEDS
        .iter()
        .filter(|(rel, line, _)| crate::commons::git_show_pub(root, commit, rel).is_none_or(|b| !String::from_utf8_lossy(&b).contains(line)))
        .map(|(_, _, what)| *what)
        .collect()
}

/// The refusal for a scene round whose engine lacks `missing`.
pub fn refusal(round: &str, block: &str, missing: &[&str]) -> Outcome {
    Outcome::no(CODE, format!("round {round} of {block} is a scene, and every scene must load into the engine's free-fly camera (no character), but its engine has no {}.\n{FIX}", missing.join(", no ")))
}

/// The gate: `Err` for a scene round whose engine can't fly it.
pub fn require_free_fly(root: &Path, commit: &str, round: &str, block: &str, asset: &str, judged_as: Option<&str>) -> Result<(), Outcome> {
    if !is_scene(root, commit, asset, judged_as) {
        return Ok(());
    }
    let missing = missing_at(root, commit);
    if missing.is_empty() { Ok(()) } else { Err(refusal(round, block, &missing)) }
}

/// Put the standard Evani loading screen into a scene's web build `site`
/// (the engine's own loader, README "Loading screen"), titled `title`.
pub fn loader(root: &Path, site: &Path, title: &str) -> Result<(), Outcome> {
    let toml = format!("[loader]\nuse = \"evani\"\ntitle = {}\n", toml_string(title));
    evani_guide::loader::install(&root.join(crate::commons_load::RENDER_APP), site, &toml).map(|_| ()).map_err(|e| Outcome::no("build-failed", format!("the scene's loading screen: {e}")))
}

fn toml_string(s: &str) -> String {
    format!("\"{}\"", s.chars().filter(|c| !c.is_control()).collect::<String>().replace('\\', "\\\\").replace('"', "\\\""))
}

/// The refusal's code for a scene a fly build would show with part of it
/// missing (commons_outcome.rs `CODES`).
pub const MODULE_CODE: &str = "fly-module-undrawn";

/// The library's own sources the module check reads (evani-procedural-lib).
pub const HOSTS_RS: &str = "crates/evani-procedural-lib/src/hosts.rs";
pub const WRAPPED_RS: &str = "crates/evani-procedural-lib/src/wrapped.rs";

/// The library feature prefix of a block in a plan's `app.features`.
const LIB: &str = "evani-procedural-lib/";

/// What a fly build of a scene needs from the engine modules
/// ([`module_needs`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModuleNeeds {
    /// Library features a block's module call needs beside the blocks' own
    /// (the flat terrain's grass: `evani-procedural-lib/flat-grass`).
    pub extra: Vec<String>,
    /// Module-drawn blocks whose module the build can't include (the plan
    /// lacks the block's feature, or no fly build installs its module): the
    /// build is refused with [`MODULE_CODE`].
    pub missing: Vec<String>,
    /// Module-drawn blocks the build includes but the library has no call for
    /// there yet (a grass cover on a ground with no grass call, a block with
    /// no hand-over): said loudly in the result, the site's stamp and on the
    /// page, never left quiet.
    pub undrawn: Vec<String>,
}

/// What a fly build of `plan` needs from the engine modules, from the
/// library's own lists read from `hosts_rs` (hosts.rs `FLY_HOSTS`,
/// `FLY_HANDED`, `GRASS_COVERS`; which module draws a block: `wrapped_rs`
/// and `MODULE_PARTS`). Every other block is drawn by the procedural module
/// or draws itself (the clouds, the fog).
pub fn module_needs(hosts_rs: &str, wrapped_rs: &str, plan: &Value) -> ModuleNeeds {
    use crate::commons_staging::{host_in, literals, module_parts};
    let line = |name: &str| hosts_rs.lines().find(|l| l.trim_start().starts_with(&format!("pub const {name}:"))).map(literals).unwrap_or_default();
    let (hosts, handed) = (line("FLY_HOSTS"), line("FLY_HANDED"));
    let covers: Vec<Vec<String>> = line("GRASS_COVERS").chunks(3).filter(|c| c.len() == 3).map(<[String]>::to_vec).collect();
    // The covers the library's ground grass call lays on any ground's own
    // surface (hosts.rs `GROUND_COVERS`, 2026-12-08).
    let on_ground = line("GROUND_COVERS");
    let stand_ins: Vec<String> = module_parts(hosts_rs).into_iter().map(|(f, _)| f).collect();
    let features: Vec<&str> = plan.pointer("/app/features").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
    let key = plan.pointer("/item/key").and_then(Value::as_str).unwrap_or_default();
    let blocks: Vec<&Value> = plan.get("blocks").and_then(Value::as_array).into_iter().flatten().collect();
    let parent = |id: &str| blocks.iter().find(|b| b["id"].as_str() == Some(id)).and_then(|b| b["parent"].as_str());
    // The ground a cover grows on: the nearest block above it that isn't a
    // planned grouping (the Turf mix's grass grows on the rolling hills),
    // nor merged into its parent (a lake's merged hills: their grass grows
    // on the lake's ground as the field draws it).
    // A top item an engine module draws (a lake) has no mesh to merge into:
    // the field places its CPU children as top items of their own.
    let key_module = host_in(wrapped_rs, hosts_rs, key).is_some();
    let own_root = |id: &str| key_module && parent(id) == Some(key);
    let merged = |id: &str| !own_root(id) && blocks.iter().find(|b| b["id"].as_str() == Some(id)).is_some_and(|b| b["join"].as_str() == Some("merge"));
    // (And whether the way up passed a merged block.)
    let ground = |id: &str| {
        let (mut at, mut through) = (parent(id), false);
        while let Some(p) = at.filter(|p| p.starts_with("planned:") || merged(p)) {
            through |= merged(p) && !p.starts_with("planned:");
            at = parent(p);
        }
        (at.unwrap_or(key).to_string(), through)
    };
    let part = |id: &str| blocks.iter().any(|b| b["id"].as_str() == Some(id) && b["join"].as_str() == Some("part"));
    let mut list: Vec<(String, String)> = vec![(key.to_string(), "top".into())];
    list.extend(blocks.iter().filter_map(|b| Some((b["id"].as_str()?.to_string(), b["use"].as_str().unwrap_or("base").to_string()))));
    let mut out = ModuleNeeds::default();
    for (id, link) in &list {
        let Some(host) = host_in(wrapped_rs, hosts_rs, id) else { continue };
        // A stand-in part (the sun and moon discs) is drawn by the installed sky dome.
        if stand_ins.contains(id) {
            continue;
        }
        let drawn_by = format!("{id} is drawn by the engine's `{host}` module");
        if !features.contains(&format!("{LIB}{id}").as_str()) {
            out.missing.push(format!("{drawn_by}, which this build can't include: the plan's app.features lack `{LIB}{id}`"));
        } else if !hosts.contains(&host) {
            out.missing.push(format!("{drawn_by}, which no fly build installs (hosts.rs `FLY_HOSTS`)"));
        } else if link == "scatter" {
            let (mut g, through) = ground(id);
            // The field lays the grass of the scene's own ground, and a part's
            // own grass (in the part's planned mixes) on the part's surface,
            // or for a part in the air (the rain) on the scene's ground
            // (commons.rs `HandOver::add_parts`, 2026-12-08). A block merged
            // into a part is drawn as the part's plain mesh: its grass isn't.
            if g != key && !own_root(&g) {
                if !part(&g) || through {
                    out.undrawn.push(format!("{drawn_by} as a cover on {g}, which the scene draws as part of one of its parts' plain meshes (the field lays the grass of the scene's own ground, {key}, and of each part's own planned mixes)"));
                    continue;
                }
                if g.starts_with("sky-") {
                    g = key.to_string();
                }
            }
            match covers.iter().find(|c| c[0] == g && c[1] == *id) {
                Some(c) if !c[2].is_empty() => out.extra.push(format!("{LIB}{}", c[2])),
                Some(_) => {}
                // The library's ground grass call lays it on the ground's own
                // surface: a ground the field places as a mesh (not one an
                // engine module draws, such as a lake's water).
                None if on_ground.contains(id) && host_in(wrapped_rs, hosts_rs, &g).is_none() => {}
                None if on_ground.contains(id) => out.undrawn.push(format!("{drawn_by} as a cover on {g}, which an engine module draws (no surface of its own for the library's ground grass call)")),
                None => out.undrawn.push(format!("{drawn_by} as a cover on {g}, and the library has no grass call for {id} yet (hosts.rs `GRASS_COVERS`, `GROUND_COVERS`)")),
            }
        } else if !handed.contains(id) {
            out.undrawn.push(format!("{drawn_by}, and a scene has no hand-over for it yet (hosts.rs `FLY_HANDED`)"));
        }
    }
    out.extra.sort();
    out.extra.dedup();
    out.extra.retain(|f| !features.contains(&f.as_str()));
    out
}

/// The library's features and the material catalogue (read by
/// [`material_features`]).
pub const LIB_CARGO: &str = "crates/evani-procedural-lib/Cargo.toml";
pub const MATERIALS_JSON: &str = "catalog/materials/materials.json";

/// The library features of the plan's material blocks: a block
/// `material:<id>` whose catalogue row is named "<name>" is the library's
/// `material-<name slug>` feature (the material's own item key:
/// `ground.soil.loam`, "Soil, dark loam": `material-soil-dark-loam`), when the
/// library has that feature. A round compiles its materials in so its blocks
/// wear their folded paints (the Gothic hills: the slate loam, the ink oak
/// bark and leaves); a fly build without them drew the library's default
/// colours (2026-12-08).
pub fn material_features(lib_cargo: &str, materials: &str, plan: &Value) -> Vec<String> {
    let mats: Value = serde_json::from_str(materials).unwrap_or(Value::Null);
    let rows: Vec<&Value> = mats.get("rows").and_then(Value::as_array).into_iter().flatten().collect();
    let has = |f: &str| lib_cargo.lines().any(|l| l.trim_start().strip_prefix(f).is_some_and(|r| r.trim_start().starts_with('=')));
    let mut out = Vec::new();
    for b in plan.get("blocks").and_then(Value::as_array).into_iter().flatten() {
        let Some(id) = b["id"].as_str().and_then(|i| i.strip_prefix("material:")) else { continue };
        let Some(name) = rows.iter().find(|r| r["id"].as_str() == Some(id)).and_then(|r| r["name"].as_str()) else { continue };
        let f = format!("material-{}", crate::commons_load::name_slug(name));
        let full = format!("{LIB}{f}");
        if has(&f) && !out.contains(&full) {
            out.push(full);
        }
    }
    out
}

/// The fix line the module refusal names.
pub const MODULE_FIX: &str = "fix: write the plan again so it lists every block's feature (`cargo xtask commons load-plan <package folder>`, or `commons load-scan --repair`); a module no fly build installs needs its host in evani-procedural-lib (`lib.rs` `module()`, hosts.rs `FLY_HOSTS`) with a test; then build again. Never take the block out of the plan or the scene to get past this";

pub const USAGE: &str = "commons fly <package folder | plan.load.json of a package> --out <folder> [--scratch <dir>] [--keep-scratch] [--port 8180] [--checks <dir>] [--max-mb 32] [--json]   (a scene's fly site built from its round: the package's render app at its engine commit with its patch, the round's scene feature plus fly, started at its view 0; docs/SCENES.md \"A fly site is its round's own build\")\n       commons fly --asset <key> [--style <s>] --out <folder> | <plan> --compose --out <folder>   (no round: the library's scene composed in the render app)";

/// The site's stamp beside `index.html` (`evani-fly.json`).
pub const SITE_FORMAT: &str = "evani-fly-site/1";

/// `cargo xtask commons fly ...`: build a scene's fly-around site.
pub fn run(root: &Path, rest: &[String]) -> (Outcome, String) {
    if let Some(r) = run_round(root, rest) {
        return r;
    }
    match build_site(root, rest) {
        Ok(v) => {
            let text = format!(
                "commons fly: {} ready in {} (open {} on a localhost port of your own; the page logs `evani-fly {{\"mode\":\"free-fly\",\"ready\":true,...}}` and sets window.__evaniFly)",
                v["item"]["key"].as_str().unwrap_or("?"),
                v["dir"].as_str().unwrap_or("?"),
                v["entry"].as_str().unwrap_or("index.html")
            );
            (Outcome::Done(v), text)
        }
        Err(o) => (o, String::new()),
    }
}

/// The package `commons fly` builds from its round (the default, 2026-12-09):
/// a package folder, or a plan whose package is beside it; `None` for
/// `--asset`, `--compose` or a plan with no package (no round to build from).
pub fn round_package(root: &Path, rest: &[String]) -> Option<std::path::PathBuf> {
    if rest.iter().any(|a| a == "--asset" || a == "--compose") {
        return None;
    }
    const WITH_VALUE: [&str; 6] = ["--out", "--scratch", "--port", "--checks", "--max-mb", "--style"];
    let given = rest.iter().enumerate().find(|(i, a)| !a.starts_with("--") && (*i == 0 || !WITH_VALUE.contains(&rest[i - 1].as_str()))).map(|(_, a)| {
        let p = std::path::PathBuf::from(a);
        if p.is_absolute() { p } else { root.join(p) }
    })?;
    if given.is_dir() {
        return Some(given).filter(|d| d.join("commons.json").is_file());
    }
    crate::commons_load::package_of_plan(&given).filter(|d| d.join("commons.json").is_file())
}

fn run_round(root: &Path, rest: &[String]) -> Option<(Outcome, String)> {
    let pkg = round_package(root, rest)?;
    let opt = |k: &str| rest.iter().position(|a| a == k).and_then(|i| rest.get(i + 1)).filter(|v| !v.starts_with("--")).cloned();
    let at = |p: String| {
        let p = std::path::PathBuf::from(p);
        if p.is_absolute() { p } else { root.join(p) }
    };
    let Some(out) = opt("--out").map(at) else {
        return Some((Outcome::no("bad-arguments", format!("usage: cargo xtask {USAGE}")), String::new()));
    };
    let port: u16 = opt("--port").and_then(|p| p.parse().ok()).unwrap_or(8180);
    if port == 8096 {
        return Some((Outcome::no("bad-arguments", "port 8096 is the owner's Evani.dev tab: pick another (8180 and up)"), String::new()));
    }
    let name = out.file_name().map_or_else(|| "site".to_string(), |n| n.to_string_lossy().into_owned());
    let o = crate::commons_fly_round::Opts {
        scratch: opt("--scratch").map_or_else(|| crate::commons_fly_round::default_scratch(root), at),
        keep_scratch: rest.iter().any(|a| a == "--keep-scratch"),
        port,
        checks: opt("--checks").map_or_else(|| root.join(".evani/shots/fly-sites").join(&name), at),
        max_mb: opt("--max-mb").and_then(|m| m.parse().ok()).unwrap_or(crate::commons_fly_live::DEFAULT_MAX_MB),
        live_hash: None,
    };
    Some(match crate::commons_fly_round::build(root, &pkg, &out, &o) {
        Ok(v) => {
            let ok = v.pointer("/check/ok").and_then(Value::as_bool) == Some(true);
            let text = format!(
                "commons fly: {} built from its round ({} at {}, scene `{}`) in {}; the check {}{}; side by side: {}",
                v.pointer("/item/key").and_then(Value::as_str).unwrap_or("?"),
                v.pointer("/scene/app").and_then(Value::as_str).unwrap_or("?"),
                v.pointer("/scene/engine_commit").and_then(Value::as_str).map_or("?", |c| &c[..12.min(c.len())]),
                v.pointer("/scene/feature").and_then(Value::as_str).unwrap_or("?"),
                v["dir"].as_str().unwrap_or("?"),
                if ok { "passed" } else { "FAILED" },
                v.pointer("/check/problems").and_then(Value::as_array).and_then(|p| p.first()).and_then(Value::as_str).map(|p| format!(" ({p})")).unwrap_or_default(),
                v["side_by_side"].as_str().unwrap_or("none"),
            );
            (Outcome::Done(v), text)
        }
        Err(o) => (o, String::new()),
    })
}

fn build_site(root: &Path, rest: &[String]) -> Result<Value, Outcome> {
    use serde_json::json;
    let opt = |k: &str| rest.iter().position(|a| a == k).and_then(|i| rest.get(i + 1)).filter(|v| !v.starts_with("--")).cloned();
    let at = |p: &str| {
        let p = std::path::PathBuf::from(p);
        if p.is_absolute() { p } else { root.join(p) }
    };
    let usage = || Outcome::no("bad-arguments", format!("usage: cargo xtask {USAGE}"));
    let out = at(&opt("--out").ok_or_else(usage)?);
    let mut package_dir: Option<std::path::PathBuf> = None;
    let plan: Value = if let Some(key) = opt("--asset") {
        let read = |rel: &str| std::fs::read(root.join(rel)).map_err(|e| Outcome::no("no-library", format!("{rel}: {e}")));
        let (lib, blocks) = (read("catalog/procedural/library.json")?, read("catalog/procedural/blocks.json")?);
        let (refs, mats) = (std::fs::read(root.join("catalog/procedural/ref_classes.json")).ok(), std::fs::read(root.join("catalog/materials/materials.json")).ok());
        let src = crate::commons_load::Sources { library: &lib, blocks: &blocks, ref_classes: refs.as_deref(), materials: mats.as_deref() };
        crate::commons_load::library_plan(&src, &key, &opt("--style").unwrap_or_else(|| "photoreal".into()), None, None)
    } else {
        let given = rest.iter().enumerate().find(|(i, a)| !a.starts_with("--") && (*i == 0 || !matches!(rest[i - 1].as_str(), "--out" | "--style" | "--asset"))).map(|(_, a)| at(a)).ok_or_else(usage)?;
        if given.is_dir() {
            package_dir = Some(given.clone());
            crate::commons_load::package_plan(root, &given).map_err(|e| Outcome::no("not-a-package", e))?
        } else {
            package_dir = crate::commons_load::package_of_plan(&given).filter(|d| d.join("commons.json").is_file());
            let b = std::fs::read(&given).map_err(|e| Outcome::no("bad-arguments", format!("{}: {e}", given.display())))?;
            serde_json::from_slice(&b).map_err(|e| Outcome::no("bad-arguments", format!("{}: not a load plan ({e})", given.display())))?
        }
    };
    let key = plan.pointer("/item/key").and_then(Value::as_str).unwrap_or("?").to_string();
    let name = plan.pointer("/item/name").and_then(Value::as_str).unwrap_or(&key).to_string();
    if !matches!(plan.pointer("/item/kind").and_then(Value::as_str), Some("landscape" | "scene")) {
        return Err(Outcome::no("bad-arguments", format!("{key} is not a scene (its plan's item.kind is `{}`): only scenes open in free-fly", plan.pointer("/item/kind").and_then(Value::as_str).unwrap_or("?"))));
    }
    if let Some(p) = crate::commons_load::no_fly_problem(&plan) {
        return Err(Outcome::no(CODE, format!("{key}: its load plan {p}.\nfix: write the plan again (`cargo xtask commons load-scan --repair`, or `commons load-plan <package folder>`), then build again")));
    }
    let missing: Vec<&str> = NEEDS.iter().filter(|(rel, line, _)| std::fs::read_to_string(root.join(rel)).map_or(true, |t| !t.contains(line))).map(|(_, _, w)| *w).collect();
    if !missing.is_empty() {
        return Err(Outcome::no(CODE, format!("{key}: this engine has no {}, so the scene can't load into free-fly.\n{FIX}", missing.join(", no "))));
    }
    let mut features: Vec<String> = plan.pointer("/app/features").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(String::from).collect();
    if let Some(p) = crate::commons_load::features_problem(plan.pointer("/app/features")) {
        return Err(Outcome::no("bad-arguments", format!("{key}: {p}")));
    }
    // Every part an engine module draws (the grass, the sea, a lake) must
    // show in the flown scene: the build turns on what their module calls
    // need, or refuses loudly instead of drawing nothing (2026-12-08).
    let src = |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap_or_default();
    let needs = module_needs(&src(HOSTS_RS), &src(WRAPPED_RS), &plan);
    if !needs.missing.is_empty() {
        return Err(Outcome::no(MODULE_CODE, format!("{key}: the fly build can't include the engine module of every part of it:
- {}
{MODULE_FIX}", needs.missing.join("
- "))));
    }
    for f in &needs.extra {
        eprintln!("commons fly: {key} also needs `{f}` (a module call its blocks use)");
        features.push(f.clone());
    }
    // The round's own folded paints: each material block of the item (the
    // Gothic loam, oak bark and leaves) compiled in as its round compiles it,
    // so the flown scene wears them, not the library's default colours.
    for f in material_features(&src(LIB_CARGO), &src(MATERIALS_JSON), &plan) {
        if !features.contains(&f) {
            eprintln!("commons fly: {key} wears `{f}` (a material block of its own)");
            features.push(f);
        }
    }
    for u in &needs.undrawn {
        eprintln!("commons fly: WARNING {key}: {u}: the flown scene shows none of it");
    }
    std::fs::create_dir_all(&out).map_err(|e| Outcome::no("error", format!("{}: {e}", out.display())))?;
    let t0 = std::time::Instant::now();
    eprintln!("commons fly: building {key} for the web ({} features)", features.len());
    let mut cmd = std::process::Command::new("trunk");
    cmd.env_remove("NO_COLOR")
        .current_dir(root.join(crate::commons_load::RENDER_APP))
        .args(["build", "--release", "--no-default-features", "--public-url", "./", "--features", &features.join(",")])
        .arg("--dist")
        .arg(&out)
        .stdout(std::process::Stdio::from(std::io::stderr()))
        .stderr(std::process::Stdio::inherit());
    if std::env::var_os("CARGO_BUILD_JOBS").is_none() {
        cmd.env("CARGO_BUILD_JOBS", "6");
    }
    let status = cmd.status().map_err(|e| Outcome::no("build-failed", format!("trunk could not start: {e}")))?;
    let index = out.join("index.html");
    if !status.success() || !index.is_file() {
        return Err(Outcome::no("build-failed", format!("{key}: the web build failed (trunk exit {:?}); its output is above", status.code())));
    }
    loader(root, &out, &name)?;
    // The round's look (its style and the set-up's sun), read by the render
    // app at start (kit scenelook.rs): the flown scene looks like its round.
    let look = look_for(root, &plan, package_dir.as_deref());
    put_look(&out.join("index.html"), &look)?;
    // Evani.app runs a scene under a CSP that allows scripts and styles only
    // from the site's own folder (2026-12-08): the page's inline start-up
    // script and style move into files of their own.
    let moved = externalise(&out)?;
    let mut bytes = 0u64;
    let mut files = 0usize;
    for e in walk(&out) {
        bytes += std::fs::metadata(&e).map_or(0, |m| m.len());
        files += 1;
    }
    // `engine`: the engine this site was built with (Evani.app's upload
    // format: a version and a 7-40 hex commit, never null); the package's own
    // engine record stays beside it as `package_engine`.
    let stamp = json!({
        "format": SITE_FORMAT, "item": plan["item"], "entry": "index.html", "mode": "free-fly", "character": false,
        "features": features, "undrawn": needs.undrawn, "loader": crate::publish::LOADER_FILE, "look": look,
        "ready": { "console": "evani-fly {\"mode\":\"free-fly\",\"ready\":true,...}", "window": "window.__evaniFly.ready === true" },
        "controls": "WASD fly, mouse look (click locks the pointer; Esc lets go), Space up, Ctrl down, Shift faster, P pause",
        "package": plan["package"], "engine": built_engine(root), "package_engine": plan["engine"], "inline_moved": moved,
    });
    std::fs::write(out.join("evani-fly.json"), format!("{stamp:#}\n")).map_err(|e| Outcome::no("error", e.to_string()))?;
    Ok(json!({
        "item": plan["item"], "dir": out.to_string_lossy().replace('\\', "/"), "entry": "index.html", "mode": "free-fly",
        "features": features, "undrawn": needs.undrawn, "look": look, "files": files + 1, "bytes": bytes, "seconds": t0.elapsed().as_secs(),
    }))
}

/// The look lines' first line (the kit's scenelook.rs `RUN_FORMAT`).
pub const LOOK_FORMAT: &str = "evani-fly-look/1";

/// The round's look for a fly build of `plan`: its art style (the plan's
/// `item.style` as its catalogue id, `WK24` for Cinematic Realism) and the
/// sun of its scene set-up, the one Evani.app's server shoots view 0 with:
/// the package's recorded `staging.setup` when it has one, else the item's
/// reference shot in this checkout's catalogue (its sun when the reference
/// shows it). `{key, style, sun: [elevation, bearing from the view's heading]
/// | null, source}`. A landscape shot in a scene of its own is lit by that
/// scene's numbers instead (the kit's scenelook.rs `ROUND_LOOKS`).
pub fn look_for(root: &Path, plan: &Value, package: Option<&Path>) -> Value {
    use serde_json::json;
    let key = plan.pointer("/item/key").and_then(Value::as_str).unwrap_or_default();
    let style = plan.pointer("/item/style").and_then(Value::as_str).unwrap_or(crate::commons_scene::DEFAULT_STYLE);
    let styles = std::fs::read(root.join(crate::commons_scene::STYLES_FILE)).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).map(|v| crate::commons_scene::read_styles(&v)).unwrap_or_default();
    let wk = if style.starts_with("WK") { style.to_string() } else { styles.iter().find(|s| s.id == style).map_or_else(|| "WK24".to_string(), |s| s.wk.clone()) };
    // The package's own set-up (what the server shoots it with).
    let setup = package.and_then(|d| std::fs::read(d.join("commons.json")).ok()).and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|m| m.pointer("/staging/setup").cloned());
    if let Some(s) = setup.filter(|s| s.pointer("/light/sun_pitch_deg").is_some()) {
        let num = |p: &str| s.pointer(p).and_then(Value::as_f64).unwrap_or(0.0);
        let heading = num("/camera/yaw_deg") + 180.0;
        let rel = (num("/light/sun_yaw_deg") - heading + 540.0).rem_euclid(360.0) - 180.0;
        return json!({ "key": key, "style": wk, "sun": [num("/light/sun_pitch_deg"), (rel * 10.0).round() / 10.0], "source": "the package's recorded scene set-up" });
    }
    let category = key.split('-').next().unwrap_or_default();
    let shot = crate::commons_setup::item_shot(root, key, category, "scene", None);
    match shot.scene.as_ref().and_then(|sc| crate::commons_setup::scene_sun(&sc.show, &sc.time)) {
        // The server stands a sun the reference shows ahead of the camera.
        Some(el) => json!({ "key": key, "style": wk, "sun": [el, 0.0], "source": "the reference shot's sun in the catalogue" }),
        None => json!({ "key": key, "style": wk, "sun": null, "source": "the server's default scene set-up" }),
    }
}

/// The look's run lines ([`look_for`]), as the kit reads them.
pub fn look_lines(look: &Value) -> String {
    let mut s = format!("{LOOK_FORMAT}\nkey {}\nstyle {}\n", look["key"].as_str().unwrap_or_default(), look["style"].as_str().unwrap_or("WK24"));
    if let (Some(el), Some(rel)) = (look.pointer("/sun/0").and_then(Value::as_f64), look.pointer("/sun/1").and_then(Value::as_f64)) {
        s.push_str(&format!("sun {el} {rel}\n"));
    }
    if let Some(src) = look["source"].as_str() {
        s.push_str(&format!("source {}\n", src.replace(['<', '>', '\n'], " ")));
    }
    s
}

/// Put the look into the page: a `<script type="text/plain"
/// id="evani-fly-look">` before `</head>` (one, replaced on a rebuild).
fn put_look(index: &Path, look: &Value) -> Result<(), Outcome> {
    const OPEN: &str = "<script type=\"text/plain\" id=\"evani-fly-look\">";
    let html = std::fs::read_to_string(index).map_err(|e| Outcome::no("build-failed", format!("{}: {e}", index.display())))?;
    let tag = format!("{OPEN}\n{}</script>\n", look_lines(look));
    let html = match (html.find(OPEN), html.find("</head>")) {
        (Some(a), _) => {
            let b = html[a..].find("</script>").map_or(html.len(), |e| a + e + "</script>".len());
            let b = if html[b..].starts_with('\n') { b + 1 } else { b };
            format!("{}{tag}{}", &html[..a], &html[b..])
        }
        (None, Some(h)) => format!("{}{tag}{}", &html[..h], &html[h..]),
        (None, None) => format!("{tag}{html}"),
    };
    std::fs::write(index, html).map_err(|e| Outcome::no("build-failed", format!("{}: {e}", index.display())))
}

/// The engine a site is built with: the workspace's version and the
/// checkout's commit (`{version, commit}`).
pub fn built_engine(root: &Path) -> Value {
    let version = std::fs::read_to_string(root.join("Cargo.toml"))
        .ok()
        .and_then(|t| {
            let ws = t.find("[workspace.package]")?;
            t[ws..].lines().skip(1).take_while(|l| !l.starts_with('[')).find_map(|l| l.trim().strip_prefix("version").map(|v| v.trim_start_matches([' ', '=']).trim().trim_matches('"').to_string()))
        })
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
    let commit = std::process::Command::new("git").current_dir(root).args(["rev-parse", "HEAD"]).output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    serde_json::json!({ "version": version, "commit": commit })
}

/// The site's start-up script file (from the page's inline module script).
pub const START_FILE: &str = "evani-start.js";
/// The site's style file (from the page's inline `<style>` blocks).
pub const STYLE_FILE: &str = "evani-page.css";

/// Move `index.html`'s inline scripts (the smooth start: no `src`, a script
/// type the browser runs) and `<style>` blocks into files of the site's own
/// folder, so the page runs under a CSP that allows scripts and styles only
/// from that folder. Data scripts (`type="text/plain"`, the look) stay. Each
/// script keeps its place and type; the styles become one stylesheet link
/// where the first block was. Returns the files written.
pub fn externalise(site: &Path) -> Result<Vec<String>, Outcome> {
    let index = site.join("index.html");
    let html = std::fs::read_to_string(&index).map_err(|e| Outcome::no("build-failed", format!("{}: {e}", index.display())))?;
    let (page, files) = externalise_html(&html);
    for (name, body) in &files {
        std::fs::write(site.join(name), body).map_err(|e| Outcome::no("build-failed", format!("{name}: {e}")))?;
    }
    std::fs::write(&index, page).map_err(|e| Outcome::no("build-failed", format!("{}: {e}", index.display())))?;
    Ok(files.into_iter().map(|(n, _)| n).collect())
}

/// [`externalise`] on the page's text: the new page and the files to write.
pub fn externalise_html(html: &str) -> (String, Vec<(String, String)>) {
    let attr = |tag: &str, name: &str| -> Option<String> {
        let lower = tag.to_ascii_lowercase();
        let i = lower.find(&format!(" {name}="))? + name.len() + 2;
        let rest = &tag[i..];
        let q = rest.chars().next()?;
        if q == '"' || q == '\'' { rest[1..].find(q).map(|e| rest[1..1 + e].to_string()) } else { Some(rest.split([' ', '>']).next().unwrap_or_default().to_string()) }
    };
    let runs = |ty: Option<&str>| ty.is_none_or(|t| matches!(t.trim().to_ascii_lowercase().as_str(), "" | "module" | "text/javascript" | "application/javascript"));
    let mut out = String::with_capacity(html.len());
    let mut files: Vec<(String, String)> = Vec::new();
    let mut css = String::new();
    let mut css_at: Option<usize> = None;
    let mut scripts = 0;
    let mut i = 0;
    let lower = html.to_ascii_lowercase();
    while i < html.len() {
        let next_script = lower[i..].find("<script").map(|p| p + i);
        let next_style = lower[i..].find("<style").map(|p| p + i);
        let Some(at) = [next_script, next_style].into_iter().flatten().min() else {
            out.push_str(&html[i..]);
            break;
        };
        out.push_str(&html[i..at]);
        let Some(open_end) = html[at..].find('>').map(|e| at + e + 1) else {
            out.push_str(&html[at..]);
            break;
        };
        let tag = &html[at..open_end];
        let is_script = Some(at) == next_script;
        let close = if is_script { "</script>" } else { "</style>" };
        let Some(body_end) = lower[open_end..].find(close).map(|e| open_end + e) else {
            out.push_str(&html[at..]);
            break;
        };
        let body = &html[open_end..body_end];
        let end = body_end + close.len();
        if is_script {
            if attr(tag, "src").is_some() || !runs(attr(tag, "type").as_deref()) || body.trim().is_empty() {
                out.push_str(&html[at..end]);
            } else {
                scripts += 1;
                let name = if scripts == 1 { START_FILE.to_string() } else { format!("evani-start-{scripts}.js") };
                let ty = attr(tag, "type").filter(|t| !t.trim().is_empty()).map(|t| format!(" type=\"{t}\"")).unwrap_or_default();
                out.push_str(&format!("<script{ty} src=\"./{name}\"></script>"));
                files.push((name, format!("{}\n", body.trim_matches('\n'))));
            }
        } else {
            css.push_str(body.trim_matches('\n'));
            css.push('\n');
            if css_at.is_none() {
                css_at = Some(out.len());
            }
        }
        i = end;
    }
    if let Some(p) = css_at {
        out.insert_str(p, &format!("<link rel=\"stylesheet\" href=\"./{STYLE_FILE}\">"));
        files.push((STYLE_FILE.to_string(), css));
    }
    (out, files)
}

fn walk(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(walk(&p));
        } else {
            out.push(p);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_engine_flies_its_scenes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        // The working tree's own files (HEAD may predate them on a branch being built).
        for (rel, line, what) in NEEDS {
            let text = std::fs::read_to_string(root.join(rel)).unwrap_or_default();
            assert!(text.contains(line), "{what}: {rel} has no `{line}`");
        }
    }

    /// A landscape's library plan, as `commons fly --asset` writes it.
    fn plan_of(key: &str) -> Value {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let read = |rel: &str| std::fs::read(root.join(rel)).unwrap_or_default();
        let (lib, blocks, refs, mats) = (read("catalog/procedural/library.json"), read("catalog/procedural/blocks.json"), read("catalog/procedural/ref_classes.json"), read("catalog/materials/materials.json"));
        let src = crate::commons_load::Sources { library: &lib, blocks: &blocks, ref_classes: Some(&refs), materials: Some(&mats) };
        crate::commons_load::library_plan(&src, key, "photoreal", None, None)
    }

    fn needs(plan: &Value) -> ModuleNeeds {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let src = |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap_or_default();
        module_needs(&src(HOSTS_RS), &src(WRAPPED_RS), plan)
    }

    /// 2026-12-08: the fly build of the rolling hills drew no grass. Their
    /// turf's short grass is a cover the library lays on the hills (no extra
    /// feature); the flat terrain's needs its `flat-grass` call turned on; a
    /// block whose feature the plan lacks, or whose module no fly build
    /// installs, is a module the build can't include: refused. The
    /// mountains' alpine meadow grass has no grass call for them yet: listed
    /// loudly as undrawn, naming the block and its ground.
    #[test]
    fn a_fly_build_turns_on_its_module_calls_or_refuses_what_it_cant_include() {
        assert_eq!(needs(&plan_of("terrain-rolling-hills")), ModuleNeeds::default());
        let flat = needs(&plan_of("terrain-flat-terrain"));
        assert_eq!(flat.extra, vec!["evani-procedural-lib/flat-grass".to_string()]);
        assert!(flat.missing.is_empty() && flat.undrawn.is_empty(), "{flat:?}");
        // 2026-12-08: the mountains' alpine meadow and the rivers' long grass
        // are laid by the library's ground grass call (hosts.rs
        // `GROUND_COVERS`); the rivers' wheat has no call yet and is named.
        let m = needs(&plan_of("terrain-mountains"));
        assert!(m.missing.is_empty() && m.undrawn.is_empty(), "{m:?}");
        let r = needs(&plan_of("water-rivers"));
        assert!(!r.undrawn.iter().any(|l| l.starts_with("vegetation-long-grass")), "{r:?}");
        assert!(r.undrawn.iter().any(|l| l.starts_with("agriculture-wheat-plants") && l.contains("no grass call for agriculture-wheat-plants")), "{r:?}");
        // A lake's water draws itself: its own long grass has no ground there.
        let l = needs(&plan_of("water-lakes"));
        assert!(l.undrawn.iter().any(|x| x.starts_with("vegetation-long-grass") && x.contains("which an engine module draws")), "{l:?}");
        let mut p = plan_of("terrain-rolling-hills");
        if let Some(f) = p["app"]["features"].as_array_mut() {
            f.retain(|x| x.as_str() != Some("evani-procedural-lib/vegetation-short-grass"));
        }
        let e = needs(&p);
        assert!(e.missing.iter().any(|l| l.contains("can't include") && l.contains("`grass` module")), "{e:?}");
        // A module-drawn top item with a hand-over flies; one without is listed.
        assert!(!needs(&plan_of("water-oceans")).undrawn.iter().chain(&needs(&plan_of("water-lakes")).undrawn).any(|l| l.starts_with("water-")), "the sea and a lake are handed over");
        let g = serde_json::json!({ "item": { "key": "textures-glass" }, "blocks": [], "app": { "features": ["compose", "evani-procedural-lib/textures-glass"] } });
        assert!(needs(&g).undrawn.first().is_some_and(|l| l.contains("no hand-over")));
        // A part's own grass (its planned mixes) is laid on the part, or for a
        // part in the air (the rain) on the scene's ground; grass inside a
        // block merged into a part, a lake's or pond's, and the rivers' wheat
        // stay named (2026-12-08, the 14 grounds `commons fly` listed).
        for k in ["roads-brick-roads", "roads-road-intersections", "roads-roundabouts", "roads-tram-tracks", "terrain-canyons", "terrain-plateaus", "terrain-terraced-landscapes"] {
            let n = needs(&plan_of(k));
            assert!(n.undrawn.is_empty() && n.missing.is_empty(), "{k}: {n:?}");
        }
        for k in ["terrain-ravines", "terrain-valleys"] {
            let n = needs(&plan_of(k));
            assert!(!n.undrawn.iter().any(|l| l.starts_with("vegetation-long-grass")), "{k}: the stream's riverbank grass is laid: {n:?}");
            assert!(n.undrawn.iter().any(|l| l.starts_with("vegetation-short-grass") && l.contains("plain meshes")), "{k}: {n:?}");
        }
        assert!(needs(&plan_of("roads-concrete-roads")).undrawn.iter().any(|l| l.contains("water-waterfalls")));
        for k in ["water-ponds", "water-puddles"] {
            assert!(needs(&plan_of(k)).undrawn.iter().any(|l| l.contains("which an engine module draws")), "{k}");
        }
        let o = Outcome::no(MODULE_CODE, "x");
        assert!(matches!(&o, Outcome::Refused { code, is_final: true, .. } if *code == MODULE_CODE));
        assert!(crate::commons_outcome::code(MODULE_CODE).is_some_and(|c| c.is_final && !c.wait));
    }

    /// 2026-12-08: the flown Gothic hills drew the library's default colours:
    /// the fly build left out the round's material blocks (the slate loam, the
    /// ink oak bark and leaves). Each material block of the plan whose
    /// library feature exists is compiled in; one the library has no feature
    /// for (a catalogue row with no block of its own) is not invented.
    #[test]
    fn a_fly_build_compiles_in_its_material_blocks() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let src = |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap_or_default();
        let hills = material_features(&src(LIB_CARGO), &src(MATERIALS_JSON), &plan_of("terrain-rolling-hills"));
        for f in ["material-soil-dark-loam", "material-bark-oak", "material-leaves-oak"] {
            assert!(hills.contains(&format!("{LIB}{f}")), "{f}: {hills:?}");
        }
        let lib = src(LIB_CARGO);
        assert!(hills.iter().all(|f| lib.contains(&format!("\n{} = ", f.trim_start_matches(LIB)))), "only features the library has: {hills:?}");
        let none = serde_json::json!({ "blocks": [{ "id": "material:no.such.row" }, { "id": "rocks-medium-rocks" }] });
        assert!(material_features(&lib, &src(MATERIALS_JSON), &none).is_empty());
    }

    /// Every landscape of the library: none needs a module a fly build can't
    /// include; what each draws, and what has no library call yet, is
    /// printed for the hand-over.
    #[test]
    fn every_landscape_can_include_its_modules() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let blocks: Value = serde_json::from_slice(&std::fs::read(root.join("catalog/procedural/blocks.json")).unwrap_or_default()).unwrap_or_default();
        let keys: Vec<String> = blocks["landscapes"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
        assert!(keys.len() > 20, "{keys:?}");
        for k in keys {
            let n = needs(&plan_of(&k));
            assert!(n.missing.is_empty(), "{k}: {n:?}");
            println!("fly-modules {k}: extra {:?}; undrawn {}", n.extra, if n.undrawn.is_empty() { "none".to_string() } else { n.undrawn.join(" | ") });
        }
    }

    /// 2026-12-08: Evani.app runs a scene under a CSP that allows scripts and
    /// styles only from its own folder; the page's inline smooth start and
    /// style would be blocked and the scene would never start. They move into
    /// files; the loader stays first, the look's data script stays inline.
    #[test]
    fn a_sites_inline_script_and_style_move_into_its_own_files() {
        let page = "<html><head><script src=\"evani-loader.js\"></script>\n<style>\n#a{color:red}\n</style><meta charset=\"utf-8\">\n<script type=\"module\">\n// evani-smooth-start\nimport init from './x.js';\n</script>\n<script type=\"text/plain\" id=\"evani-fly-look\">\nkey k\n</script>\n<STYLE media=\"all\">b{}</STYLE></head><body></body></html>";
        let (html, files) = externalise_html(page);
        assert!(html.starts_with("<html><head><script src=\"evani-loader.js\"></script>"), "{html}");
        assert!(html.contains("<link rel=\"stylesheet\" href=\"./evani-page.css\"><meta"), "{html}");
        assert!(html.contains("<script type=\"module\" src=\"./evani-start.js\"></script>"), "{html}");
        assert!(html.contains("<script type=\"text/plain\" id=\"evani-fly-look\">\nkey k\n</script>"), "{html}");
        assert!(!html.to_ascii_lowercase().contains("<style"), "{html}");
        assert_eq!(files[0], ("evani-start.js".to_string(), "// evani-smooth-start\nimport init from './x.js';\n".to_string()));
        assert_eq!(files[1].0, "evani-page.css");
        assert!(files[1].1.contains("#a{color:red}") && files[1].1.contains("b{}"));
        // Run again on its own output: nothing more moves.
        let (again, more) = externalise_html(&html);
        assert_eq!((again, more.len()), (html, 0));
        let e = built_engine(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        assert!(e["version"].as_str().is_some_and(|v| !v.is_empty()), "{e}");
        let c = e["commit"].as_str().unwrap_or_default();
        assert!((7..=40).contains(&c.len()) && c.chars().all(|ch| ch.is_ascii_hexdigit()), "{e}");
    }

    #[test]
    fn the_refusal_has_its_code_and_a_fix_line() {
        let o = refusal("r_1", "terrain-rolling-hills@photoreal", &["the render app's `fly` feature"]);
        match o {
            Outcome::Refused { code, words, is_final, .. } => {
                assert_eq!(code, CODE);
                assert!(is_final);
                assert!(words.contains("free-fly") && words.contains("fix: merge the main branch"), "{words}");
            }
            other => panic!("{other:?}"),
        }
        let k = crate::commons_outcome::code(CODE).map(|c| c.to_author);
        assert_eq!(k, Some(true), "the round goes back to its author");
    }
}
