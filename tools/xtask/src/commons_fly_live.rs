//! `cargo xtask commons fly --all-live --out <dir>`: a fly-around site for
//! every live scene of this project (docs/SCENES.md "Every live scene's fly
//! site"). It lists the scene items whose live version the engine's record
//! names (`catalog/procedural/commons.json`), builds each one's site from its
//! live package with `commons fly` (the current engine, which holds that
//! version's code), checks it headless and muted with
//! `tools/studio/scene-fly-check.mjs`, and writes `index.json` for Evani.App
//! to upload from. It never uploads, publishes, records or packs anything.

use crate::commons_outcome::Outcome;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub const USAGE: &str = "commons fly --all-live --out <dir> [--scratch <dir>] [--keep-scratch] [--compose] [--packages <dir>] [--download <dir>] [--only <item>[,<item>...]] [--list] [--resume] [--no-check] [--offline] [--api <url>] [--port <n>] [--max-mb 32] [--builder-model <m>] [--json]   (every live scene's fly-around site and index.json; docs/SCENES.md \"Every live scene's fly site\")";

/// The index's format (`<out>/index.json`).
pub const INDEX_FORMAT: &str = "evani-fly-sites/1";

/// Evani.app's size cap for a scene's site (MB, 1,000,000 bytes; its upload
/// rules, 2026-12-08: 32 MB in all, 200 files, 4 MB a file).
pub const DEFAULT_MAX_MB: f64 = 32.0;

/// The engine's record of the live version of each block.
pub const COMMONS_JSON: &str = "catalog/procedural/commons.json";

/// One item with a recorded version.
#[derive(Debug, Clone, PartialEq)]
pub struct Recorded {
    /// `<key>@<style>`.
    pub item: String,
    pub key: String,
    pub style: String,
    /// The live version id (12 hex).
    pub version: String,
    /// Where the id comes from: the record's own source (`fold`, `import`),
    /// `over-live` (this project keeps its own copy over Evani.app's live
    /// version: the id is the live one, the engine holds the own copy), or
    /// `adopted` (the importer's older map).
    pub source: String,
}

/// The live version of every item the record names: `local[<item>]` (its
/// version, or for a kept-local copy the live version it is kept over), else
/// `versions[<item>].current` (the importer's older map). Sorted by item.
pub fn recorded(commons: &Value) -> Vec<Recorded> {
    let mut out: Vec<Recorded> = Vec::new();
    let mut push = |item: &str, version: &str, source: &str| {
        let Some((key, style)) = item.split_once('@') else {
            return;
        };
        if version.is_empty() || out.iter().any(|r| r.item == item) {
            return;
        }
        out.push(Recorded {
            item: item.into(),
            key: key.into(),
            style: style.into(),
            version: version.into(),
            source: source.into(),
        });
    };
    for (item, r) in commons
        .get("local")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        if r.get("kept_local").and_then(Value::as_bool) == Some(true)
            || r["source"].as_str() == Some("kept-local")
        {
            if let Some(v) = r.pointer("/over_live/version").and_then(Value::as_str) {
                push(item, v, "over-live");
            }
            continue;
        }
        push(
            item,
            r["version"].as_str().unwrap_or_default(),
            r["source"].as_str().unwrap_or("local"),
        );
    }
    for (item, r) in commons
        .get("versions")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        push(item, r["current"].as_str().unwrap_or_default(), "adopted");
    }
    out.sort_by(|a, b| a.item.cmp(&b.item));
    out
}

/// Whether library key `key` is a scene by the engine's split (commons_load.rs
/// `kind_of`: a landscape of `blocks.json`, or a library asset whose
/// reference class is `scene`), read from this checkout's catalogue.
pub fn is_scene_now(library: &Value, blocks: &Value, key: &str) -> bool {
    if blocks.get("landscapes").and_then(|l| l.get(key)).is_some() {
        return true;
    }
    library["categories"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|c| {
            c["assets"].as_array().into_iter().flatten().any(|a| {
                a["feature"].as_str() == Some(key)
                    && a.get("ref_class")
                        .or_else(|| c.get("ref_class"))
                        .and_then(Value::as_str)
                        == Some("scene")
            })
        })
}

/// Why an item is not flown (`None`: it is a scene).
pub fn not_scene_why(library: &Value, blocks: &Value, key: &str) -> Option<String> {
    if is_scene_now(library, blocks, key) {
        return None;
    }
    let found = library["categories"]
        .as_array()
        .into_iter()
        .flatten()
        .find_map(|c| {
            c["assets"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|a| a["feature"].as_str() == Some(key))
                .map(|a| {
                    a.get("ref_class")
                        .or_else(|| c.get("ref_class"))
                        .and_then(Value::as_str)
                        .unwrap_or("none")
                        .to_string()
                })
        });
    Some(match found {
        Some(rc) => format!("a single {rc}-class item, not a whole environment"),
        None if key.starts_with("material-") => "a material, not a whole environment".into(),
        None => "not a library asset or landscape (a block mix or a material: it is drawn inside the scenes that use it)".into(),
    })
}

/// The site folder's name: `<key>@<style>@<version>`.
pub fn site_name(r: &Recorded) -> String {
    format!("{}@{}", r.item, r.version)
}

/// The folder Evani.App keeps packages in (`.evani/commons/out`): this
/// checkout's, else (a linked worktree) the main checkout's.
fn default_packages(root: &Path) -> PathBuf {
    let own = root.join(".evani/commons/out");
    if own.is_dir() {
        return own;
    }
    let common = std::process::Command::new("git")
        .current_dir(root)
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    common
        .map(PathBuf::from)
        .and_then(|g| g.parent().map(|p| p.join(".evani/commons/out")))
        .filter(|p| p.is_dir())
        .unwrap_or(own)
}

fn now_utc() -> String {
    let s = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    // Days from 1970-01-01 to a civil date (Howard Hinnant's algorithm).
    let (days, rem) = (s / 86_400, s % 86_400);
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// The check's result line (the last line of scene-fly-check's output that
/// is a JSON object).
pub fn check_result(stdout: &str) -> Option<Value> {
    stdout.lines().rev().find_map(|l| {
        serde_json::from_str::<Value>(l.trim())
            .ok()
            .filter(Value::is_object)
    })
}

/// One index entry from a build (`built`: `commons fly`'s result or its
/// refusal) and a check (`None`: not run).
pub fn entry(
    r: &Recorded,
    site: &str,
    package: Option<&Path>,
    built: &Result<Value, (String, String)>,
    check: Option<&Value>,
    max_mb: f64,
) -> Value {
    let mut e = json!({
        "item": r.item, "key": r.key, "style": r.style, "version": r.version, "source": r.source,
        "site": site, "folder": site, "entry": format!("{site}/index.html"),
        "package": package.and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()),
    });
    let mut problems: Vec<String> = Vec::new();
    match built {
        Err((code, words)) => {
            e["status"] = json!(if matches!(code.as_str(), "no-package" | "not-in-engine") {
                code.as_str()
            } else {
                "build-failed"
            });
            e["code"] = json!(code);
            problems.push(words.clone());
        }
        Ok(b) => {
            let bytes = b["bytes"].as_u64().unwrap_or(0);
            let mb = (bytes as f64 / 1_000_000.0 * 100.0).round() / 100.0;
            e["bytes"] = json!(bytes);
            e["size"] = json!(bytes);
            e["size_mb"] = json!(mb);
            e["files"] = b["files"].clone();
            e["build_seconds"] = b["seconds"].clone();
            e["features"] = b["features"].clone();
            e["warnings"] = json!(
                b["undrawn"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(|u| format!("WARNING undrawn: {u}"))
                    .collect::<Vec<_>>()
            );
            e["over_cap"] = json!(mb > max_mb);
            if mb > max_mb {
                problems.push(format!(
                    "the site is {mb} MB, over Evani.app's {max_mb} MB cap for a scene's site"
                ));
            }
            match check {
                None => {
                    e["status"] = json!("built");
                    e["self_contained"] = Value::Null;
                }
                Some(c) => {
                    e["ready_ms"] = c["ready_ms"].clone();
                    e["load_seconds"] = c["ready_ms"]
                        .as_f64()
                        .map_or(Value::Null, |ms| json!((ms / 100.0).round() / 10.0));
                    let outside: Vec<Value> = c["outside_requests"]
                        .as_array()
                        .cloned()
                        .unwrap_or_default();
                    e["self_contained"] =
                        json!(c.get("outside_requests").is_some() && outside.is_empty());
                    e["outside_requests"] = json!(outside);
                    e["missing_files"] = c.get("missing_files").cloned().unwrap_or(json!([]));
                    e["check"] = json!({
                        "ok": c["ok"], "w_moved_m": c["w_moved_m"], "mouse_turned_deg": c["mouse_turned_deg"], "paused": c["paused"],
                        "loader": c["loader"], "errors": c["errors"], "undrawn": c["undrawn"], "start_shot": c["start_shot"],
                    });
                    problems.extend(
                        c["problems"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_str)
                            .map(String::from),
                    );
                    if c.get("outside_requests").is_none() {
                        problems.push("the check did not report the page's requests (an older scene-fly-check)".into());
                    }
                    let ok = c["ok"].as_bool() == Some(true) && problems.is_empty();
                    e["status"] = json!(if ok { "pass" } else { "fail" });
                }
            }
        }
    }
    if let Some(w) = e["warnings"].as_array().filter(|w| !w.is_empty()) {
        e["warning"] = json!(w.len());
    }
    e["pass"] = json!(e["status"].as_str() == Some("pass"));
    e["problems"] = json!(problems);
    e
}

/// Evani.app's public API (`<api>/public/commons`, `.../<asset>/<style>/published`).
pub fn default_api() -> String {
    crate::commons::PUBLIC_API.to_string()
}

/// The live scenes from Evani.app's public list (`GET <api>/public/commons`):
/// each published item the website judges a scene (its `judged_as`, else its
/// `ref_class`, else the engine's split), with its live version and what the
/// engine's record says of it (`source`: the record's own source when it
/// names that version, `over-live` for a kept copy over it, `record-differs`
/// or `not-recorded` otherwise). Published items judged otherwise are the
/// second list, with the reason. Sorted by item.
pub fn live_from_public(
    list: &Value,
    records: &[Recorded],
    library: &Value,
    blocks: &Value,
) -> (Vec<Recorded>, Vec<Value>) {
    let mut scenes: Vec<Recorded> = Vec::new();
    let mut others: Vec<Value> = Vec::new();
    for it in list["items"].as_array().into_iter().flatten() {
        let (Some(key), Some(style), Some(v)) = (
            it["asset"].as_str(),
            it["style"].as_str(),
            it.pointer("/published/version_id").and_then(Value::as_str),
        ) else {
            continue;
        };
        let item = format!("{key}@{style}");
        let scene = match it["judged_as"].as_str() {
            Some(j) => j == "scene",
            None => it["ref_class"].as_str() == Some("scene") || is_scene_now(library, blocks, key),
        };
        if !scene {
            if it["ref_class"].as_str() == Some("scene") {
                others.push(json!({ "item": item, "version": v, "why": format!("Evani.app lists it in a scene class but judges it {} {}: a single item, not a whole environment", if it["judged_as"].as_str().is_some_and(|j| j.starts_with(['a', 'e', 'i', 'o', 'u'])) { "an" } else { "a" }, it["judged_as"].as_str().unwrap_or("?")) }));
            }
            continue;
        }
        let source = match records.iter().find(|r| r.item == item) {
            Some(r) if r.version == v => r.source.clone(),
            Some(_) => "record-differs".to_string(),
            None => "not-recorded".to_string(),
        };
        scenes.push(Recorded {
            item: item.clone(),
            key: key.into(),
            style: style.into(),
            version: v.into(),
            source,
        });
    }
    scenes.sort_by(|a, b| a.item.cmp(&b.item));
    others.sort_by(|a, b| a["item"].as_str().cmp(&b["item"].as_str()));
    (scenes, others)
}

/// Whether this engine holds the live version's code (its record names that
/// version as its own: a fold, an import or an adoption). A kept copy over it
/// (`over-live`), or a version the record doesn't name, is not in it.
pub fn in_engine(r: &Recorded) -> bool {
    matches!(r.source.as_str(), "fold" | "import" | "adopted" | "local")
}

fn get_json(url: &str) -> Result<Value, String> {
    let o = std::process::Command::new(crate::commons::curl_exe())
        .args(["-sSfL", "--retry", "2", "--max-time", "60", url])
        .output()
        .map_err(|e| format!("curl {url}: {e}"))?;
    if !o.status.success() {
        return Err(format!(
            "{url}: {}",
            String::from_utf8_lossy(&o.stderr).trim()
        ));
    }
    serde_json::from_slice(&o.stdout).map_err(|e| format!("{url}: not JSON ({e})"))
}

/// Download Evani.app's live package of `r` (public, read only) into
/// `<dir>/<item>-<version>/` and check its content hash (the engine's own,
/// commons.rs `content_hash`) is `hash`. Returns the folder.
fn download(api: &str, r: &Recorded, hash: &str, dir: &Path) -> Result<PathBuf, String> {
    let to = dir.join(format!("{}-{}", r.item, r.version));
    if to.join("commons.json").is_file()
        && crate::commons::content_hash(&to).is_ok_and(|h| h == hash)
    {
        return Ok(to);
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let zip = dir.join(format!("{}-{}.zip", r.item, r.version));
    let url = format!(
        "{}/public/commons/{}/{}/versions/{}/package",
        api.trim_end_matches('/'),
        r.key,
        r.style,
        r.version
    );
    let st = std::process::Command::new(crate::commons::curl_exe())
        .args(["-sSfL", "--retry", "2", "--max-time", "300", "-o"])
        .arg(&zip)
        .arg(&url)
        .status()
        .map_err(|e| format!("curl {url}: {e}"))?;
    if !st.success() {
        return Err(format!("{url}: the download failed ({st})"));
    }
    if to.exists() {
        std::fs::remove_dir_all(&to).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    std::fs::create_dir_all(&to).map_err(|e| format!("{}: {e}", to.display()))?;
    // Windows' own tar (bsdtar) reads a zip.
    let tar = if cfg!(windows) {
        std::env::var_os("SystemRoot").map_or_else(
            || PathBuf::from("tar"),
            |s| PathBuf::from(s).join("System32").join("tar.exe"),
        )
    } else {
        PathBuf::from("bsdtar")
    };
    let st = std::process::Command::new(&tar)
        .arg("-xf")
        .arg(&zip)
        .arg("-C")
        .arg(&to)
        .status()
        .map_err(|e| format!("{}: {e}", tar.display()))?;
    let _ = std::fs::remove_file(&zip);
    if !st.success() {
        return Err(format!("{}: not a package archive ({st})", url));
    }
    let got = crate::commons::content_hash(&to)?;
    if got != hash {
        return Err(format!(
            "{}: the downloaded package's content hash is {got}, not the live {hash}: not used",
            r.item
        ));
    }
    Ok(to)
}

/// `cargo xtask commons fly --all-live ...`.
pub fn run(root: &Path, rest: &[String]) -> (Outcome, String) {
    match all_live(root, rest) {
        Ok((v, text)) => (Outcome::Done(v), text),
        Err(o) => (o, String::new()),
    }
}

fn all_live(root: &Path, rest: &[String]) -> Result<(Value, String), Outcome> {
    let opt = |k: &str| {
        rest.iter()
            .position(|a| a == k)
            .and_then(|i| rest.get(i + 1))
            .filter(|v| !v.starts_with("--"))
            .cloned()
    };
    let has = |k: &str| rest.iter().any(|a| a == k);
    let at = |p: String| {
        let p = PathBuf::from(p);
        if p.is_absolute() { p } else { root.join(p) }
    };
    let usage = || Outcome::no("bad-arguments", format!("usage: cargo xtask {USAGE}"));
    let list_only = has("--list");
    let out = match opt("--out") {
        Some(o) => at(o),
        None if list_only => root.join(".evani/fly-sites"),
        None => return Err(usage()),
    };
    let packages = opt("--packages").map_or_else(|| default_packages(root), at);
    let downloads = opt("--download").map(at);
    let port: u16 = opt("--port")
        .map_or(Ok(8180), |p| p.parse())
        .map_err(|_| usage())?;
    if port == 8096 {
        return Err(Outcome::no(
            "bad-arguments",
            "port 8096 is the owner's Evani.dev tab: pick another (8180 and up)",
        ));
    }
    let max_mb: f64 = opt("--max-mb")
        .map_or(Ok(DEFAULT_MAX_MB), |m| m.parse())
        .map_err(|_| usage())?;
    let only: Vec<String> = opt("--only")
        .map(|o| {
            o.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let api = opt("--api").unwrap_or_else(default_api);
    let compose = has("--compose");
    let scratch = opt("--scratch").map_or_else(|| crate::commons_fly_round::default_scratch(root), at);
    let builder_model = opt("--builder-model")
        .or_else(|| std::env::var("EVANI_BUILDER_MODEL").ok())
        .filter(|m| !m.trim().is_empty());
    let read = |rel: &str| -> Result<Value, Outcome> {
        let b = std::fs::read(root.join(rel))
            .map_err(|e| Outcome::no("no-library", format!("{rel}: {e}")))?;
        serde_json::from_slice(&b).map_err(|e| Outcome::no("no-library", format!("{rel}: {e}")))
    };
    let (commons, library, blocks) = (
        read(COMMONS_JSON)?,
        read("catalog/procedural/library.json")?,
        read("catalog/procedural/blocks.json")?,
    );
    let records = recorded(&commons);
    // What is live: Evani.app's own public list; the engine's record only
    // when the website can't be asked (--offline, or no answer).
    let public = if has("--offline") {
        Err("--offline".to_string())
    } else {
        get_json(&format!("{}/public/commons", api.trim_end_matches('/')))
    };
    let live_checked = public.is_ok();
    let (scenes, mut not_scenes) = match &public {
        Ok(list) => live_from_public(list, &records, &library, &blocks),
        Err(why) => {
            eprintln!(
                "commons fly --all-live: Evani.app's public list wasn't read ({why}): the live versions are the engine's record's"
            );
            let mut s = Vec::new();
            let mut n = Vec::new();
            for r in records.iter().cloned() {
                match not_scene_why(&library, &blocks, &r.key) {
                    None => s.push(r),
                    Some(why) => {
                        n.push(json!({ "item": r.item, "version": r.version, "why": why }))
                    }
                }
            }
            (s, n)
        }
    };
    if live_checked {
        // The record's scenes Evani.app doesn't serve (a folded round not approved yet).
        for r in records.iter().filter(|r| {
            not_scene_why(&library, &blocks, &r.key).is_none()
                && !scenes.iter().any(|s| s.item == r.item)
        }) {
            not_scenes.push(json!({ "item": r.item, "version": r.version, "why": "not live: Evani.app has no published version of it" }));
        }
        for r in records.iter().filter(|r| {
            scenes
                .iter()
                .any(|s| s.item == r.item && s.version != r.version)
        }) {
            eprintln!(
                "commons fly --all-live: {}: the record names {} ({}), Evani.app serves another version",
                r.item, r.version, r.source
            );
        }
    }
    if let Some(bad) = only
        .iter()
        .find(|o| !scenes.iter().any(|s| &s.item == *o || s.key == **o))
    {
        return Err(Outcome::no(
            "bad-arguments",
            format!(
                "--only {bad}: not a live scene item (`commons fly --all-live --list` lists them)"
            ),
        ));
    }
    let chosen: Vec<&Recorded> = scenes
        .iter()
        .filter(|s| only.is_empty() || only.iter().any(|o| o == &s.item || o == &s.key))
        .collect();
    let package_of = |r: &Recorded| {
        [Some(&packages), downloads.as_ref()]
            .into_iter()
            .flatten()
            .map(|d| d.join(format!("{}-{}", r.item, r.version)))
            .find(|p| p.join("commons.json").is_file())
    };
    if list_only {
        let items: Vec<Value> = chosen.iter().map(|r| json!({ "item": r.item, "version": r.version, "source": r.source, "in_engine": in_engine(r), "package": package_of(r).map(|p| p.to_string_lossy().replace('\\', "/")), "site": site_name(r) })).collect();
        let text = chosen
            .iter()
            .map(|r| {
                format!(
                    "{}  {}  ({}{}{})",
                    r.item,
                    r.version,
                    r.source,
                    if in_engine(r) {
                        ""
                    } else {
                        ", not this engine's copy"
                    },
                    if package_of(r).is_some() {
                        ""
                    } else {
                        ", no package here"
                    }
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let from = if live_checked {
            "Evani.app's public list"
        } else {
            "the engine's record (Evani.app not asked)"
        };
        return Ok((
            json!({ "scenes": items, "count": items.len(), "live_checked": live_checked, "not_scenes": not_scenes, "packages": packages.to_string_lossy().replace('\\', "/") }),
            format!(
                "{text}\n{} live scene items, from {from} ({} other items listed under not_scenes)",
                items.len(),
                not_scenes.len()
            ),
        ));
    }
    std::fs::create_dir_all(&out)
        .map_err(|e| Outcome::no("error", format!("{}: {e}", out.display())))?;
    let index_path = out.join("index.json");
    // A batch run keeps the entries of the items it doesn't build this time
    // (a run is stopped at two hours: build in batches with --only or --resume).
    let old: Value = std::fs::read(&index_path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or(Value::Null);
    let old_entry = |item: &str| {
        old["items"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|e| e["item"].as_str() == Some(item))
            .cloned()
    };
    let engine = crate::commons_fly::built_engine(root);
    let commit = engine["commit"].as_str().unwrap_or_default().to_string();
    let builder = json!({ "tool": format!("cargo xtask commons fly --all-live (evani-xtask {})", env!("CARGO_PKG_VERSION")), "model": builder_model });
    let check_js = root.join("tools/studio/scene-fly-check.mjs");
    let mut entries: Vec<Value> = Vec::new();
    for r in &scenes {
        let site = site_name(r);
        if !chosen.iter().any(|c| c.item == r.item) {
            if let Some(e) =
                old_entry(&r.item).filter(|e| e["version"].as_str() == Some(&r.version))
            {
                entries.push(e);
            }
            continue;
        }
        if has("--resume")
            && let Some(e) = old_entry(&r.item).filter(|e| {
                e["version"].as_str() == Some(&r.version)
                    && e["status"].as_str() == Some("pass")
                    && if compose {
                    e.pointer("/engine/commit").and_then(Value::as_str) == Some(&commit) && e["built_from"].as_str() != Some("round")
                } else {
                    // Built by this same builder: a newer fly carry (the start hold, 2026-12-09) must reach every site.
                    e["built_from"].as_str() == Some("round") && e.pointer("/built_with/commit").and_then(Value::as_str) == Some(&commit)
                }
            })
        {
            eprintln!("commons fly --all-live: {site}: passed on this engine already (--resume)");
            entries.push(e);
            continue;
        }
        let dir = out.join(&site);
        // The live content hash (the stamp must carry exactly it).
        let live_hash: Option<String> = if live_checked {
            match get_json(&format!(
                "{}/public/commons/{}/{}/published",
                api.trim_end_matches('/'),
                r.key,
                r.style
            )) {
                Ok(p) => p["content_hash"]
                    .as_str()
                    .filter(|h| h.starts_with(&format!("sha256:{}", r.version)))
                    .map(String::from),
                Err(e) => {
                    eprintln!("commons fly --all-live: {site}: {e}");
                    None
                }
            }
        } else {
            None
        };
        let mut package = package_of(r);
        let mut fetch_problem: Option<String> = None;
        if package.is_none()
            && let (Some(d), Some(h)) = (&downloads, &live_hash)
        {
            eprintln!("commons fly --all-live: {site}: downloading Evani.app's live package");
            match download(&api, r, h, d) {
                Ok(p) => package = Some(p),
                Err(e) => fetch_problem = Some(e),
            }
        }
        let built: Result<Value, (String, String)> = match &package {
            None => Err(("no-package".into(), fetch_problem.unwrap_or_else(|| format!("{}: Evani.app's live version {} has no package in {}: download it (`--download <dir>`, Evani.app's public package) or put it there, then run again", r.item, r.version, packages.display())))),
            // 2026-12-09: a site is built from its round's own package (its
            // render app, engine commit and patch), so whether this engine
            // holds the version no longer matters; with --compose the old
            // composed build still needs it.
            Some(p) if compose && !in_engine(r) => Err((
                "not-in-engine".into(),
                format!(
                    "{}: this engine doesn't hold Evani.app's live version {} ({}): build it in a scratch worktree of this commit with the package imported (`cargo xtask commons import {} --no-check`, then `cargo xtask commons fly {} --out {}`)",
                    r.item,
                    r.version,
                    if r.source == "over-live" { "this project keeps its own copy over it" } else { "the record names another version" },
                    p.display(),
                    p.display(),
                    dir.display()
                ),
            )),
            Some(p) => {
                eprintln!("commons fly --all-live: {site}: building from {}", p.display());
                if dir.is_dir() {
                    // A rebuild replaces the whole site (no stale files from an older build).
                    let _ = std::fs::remove_dir_all(&dir);
                }
                let o = if compose {
                    let args = vec![p.to_string_lossy().into_owned(), "--out".into(), dir.to_string_lossy().into_owned(), "--compose".into()];
                    crate::commons_fly::run(root, &args).0
                } else {
                    let opts = crate::commons_fly_round::Opts {
                        scratch: scratch.clone(),
                        keep_scratch: has("--keep-scratch"),
                        port,
                        checks: out.join("_checks").join(&site),
                        max_mb,
                        live_hash: live_hash.clone(),
                    };
                    match crate::commons_fly_round::build(root, p, &dir, &opts) {
                        Ok(v) => Outcome::Done(v),
                        Err(o) => o,
                    }
                };
                match o {
                    Outcome::Done(v) | Outcome::Already(v) => Ok(v),
                    other => Err((other.code().unwrap_or("error").to_string(), other.words().unwrap_or_default().to_string())),
                }
            }
        };
        let check = match &built {
            // The round build checked it already, at its round picture's size.
            Ok(v) if v.get("check").is_some_and(Value::is_object) => Some(v["check"].clone()),
            Ok(_) if !has("--no-check") => {
                let checks = out.join("_checks").join(&site);
                let _ = std::fs::create_dir_all(&checks);
                eprintln!(
                    "commons fly --all-live: {site}: checking it headless and muted on port {port}, as the website runs it"
                );
                let mut cmd = std::process::Command::new("node");
                cmd.arg(&check_js).arg(&dir).args([
                    "--port",
                    &port.to_string(),
                    "--timeout",
                    "300",
                    "--max-mb",
                    &max_mb.to_string(),
                    "--item",
                    &r.item,
                ]);
                if let Some(h) = &live_hash {
                    cmd.args(["--live-hash", h]);
                }
                let o = cmd
                    .arg("--start")
                    .arg(checks.join("start.png"))
                    .arg("--log")
                    .arg(checks.join("console.log"))
                    .output();
                let c = match o {
                    Ok(o) => check_result(&String::from_utf8_lossy(&o.stdout)).unwrap_or_else(|| json!({ "ok": false, "problems": [format!("scene-fly-check gave no result (exit {:?}): {}", o.status.code(), String::from_utf8_lossy(&o.stderr).chars().take(400).collect::<String>())] })),
                    Err(e) => json!({ "ok": false, "problems": [format!("node could not start: {e}")] }),
                };
                let _ = std::fs::write(checks.join("check.json"), format!("{c:#}\n"));
                Some(c)
            }
            _ => None,
        };
        let mut e = entry(r, &site, package.as_deref(), &built, check.as_ref(), max_mb);
        if live_checked && live_hash.is_none() && e["status"].as_str() == Some("pass") {
            e["status"] = json!("fail");
            e["pass"] = json!(false);
            if let Some(p) = e["problems"].as_array_mut() {
                p.push(json!("Evani.app's live content hash couldn't be read, so the stamp's couldn't be matched to it"));
            }
        }
        e["live_hash"] = json!(live_hash);
        e["live_checked"] = json!(live_checked);
        e["engine"] = engine.clone();
        if let Ok(v) = &built
            && v["built_from"].as_str() == Some("round")
        {
            // The site's engine is the package's own; the proof beside it.
            e["engine"] = v["engine"].clone();
            e["built_with"] = engine.clone();
            for k in ["built_from", "scene", "start", "start_params", "round_picture", "side_by_side", "likeness"] {
                e[k] = v[k].clone();
            }
            e["check"]["view0"] = v.pointer("/check/view0").cloned().unwrap_or(Value::Null);
            e["check"]["size"] = v.pointer("/check/size").cloned().unwrap_or(Value::Null);
        }
        e["builder"] = builder.clone();
        e["checked_at"] = json!(now_utc());
        eprintln!(
            "commons fly --all-live: {site}: {}{}",
            e["status"].as_str().unwrap_or("?"),
            e["problems"]
                .as_array()
                .and_then(|p| p.first())
                .and_then(Value::as_str)
                .map(|p| format!(" ({p})"))
                .unwrap_or_default()
        );
        for w in e["warnings"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            eprintln!("commons fly --all-live: {site}: {w}");
        }
        entries.push(e);
        // Written after every site: a run stopped part way keeps what it did.
        write_index(
            &index_path,
            &engine,
            max_mb,
            &packages,
            live_checked,
            &entries,
            &not_scenes,
        )?;
    }
    let index = write_index(
        &index_path,
        &engine,
        max_mb,
        &packages,
        live_checked,
        &entries,
        &not_scenes,
    )?;
    let c = &index["counts"];
    let text = format!(
        "commons fly --all-live: {} live scene items: {} pass, {} fail, {} build failed, {} no package, {} not this engine's copy, {} other; index {}",
        entries.len(),
        c["pass"],
        c["fail"],
        c["build-failed"],
        c["no-package"],
        c["not-in-engine"],
        c["other"],
        index_path.display()
    );
    Ok((index, text))
}

fn write_index(
    path: &Path,
    engine: &Value,
    max_mb: f64,
    packages: &Path,
    live_checked: bool,
    entries: &[Value],
    not_scenes: &[Value],
) -> Result<Value, Outcome> {
    let count = |s: &str| {
        entries
            .iter()
            .filter(|e| e["status"].as_str() == Some(s))
            .count()
    };
    const NAMED: [&str; 5] = [
        "pass",
        "fail",
        "build-failed",
        "no-package",
        "not-in-engine",
    ];
    let other = entries.len() - NAMED.iter().map(|s| count(s)).sum::<usize>();
    let index = json!({
        "format": INDEX_FORMAT,
        "about": "Every live scene's fly-around site (cargo xtask commons fly --all-live; docs/SCENES.md \"Every live scene's fly site\"). Each site is a folder of static files beside this index (`folder`). Evani.App uploads the entries with pass true, after the owner's approval; nothing here was uploaded.",
        "generated_at": now_utc(), "engine": engine, "cap_mb": max_mb, "live_checked": live_checked, "packages": packages.to_string_lossy().replace('\\', "/"),
        "ok": !entries.is_empty() && entries.iter().all(|e| e["pass"].as_bool() == Some(true)),
        "counts": { "items": entries.len(), "pass": count("pass"), "fail": count("fail"), "build-failed": count("build-failed"), "no-package": count("no-package"), "not-in-engine": count("not-in-engine"), "other": other },
        "items": entries, "not_scenes": not_scenes,
    });
    std::fs::write(path, format!("{index:#}\n"))
        .map_err(|e| Outcome::no("error", format!("{}: {e}", path.display())))?;
    Ok(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(item: &str, version: &str, source: &str) -> Recorded {
        let (k, s) = item.split_once('@').unwrap_or((item, ""));
        Recorded {
            item: item.into(),
            key: k.into(),
            style: s.into(),
            version: version.into(),
            source: source.into(),
        }
    }

    /// The live version of an item: its record's version; for a kept-local
    /// copy, the live version it is kept over (never the own copy's id); the
    /// importer's older map only when the record has no row.
    #[test]
    fn the_live_version_is_the_records_and_a_kept_copy_names_the_live_one() {
        let c = json!({
            "local": {
                "terrain-rolling-hills@gothic": { "version": "9e90ea32a6b1", "source": "fold" },
                "water-wave-foam@photoreal": { "version": "14474e6f28f5", "source": "import" },
                "sky-dynamic-sky-dome@photoreal": { "version": "b5bacba84c08", "source": "kept-local", "kept_local": true, "over_live": { "version": "a48d42b03883" } },
                "sky-odd@photoreal": { "version": "aaaaaaaaaaaa", "source": "kept-local", "kept_local": true },
            },
            "versions": {
                "water-wave-foam@photoreal": { "current": "000000000000" },
                "sky-sun-and-moon-discs@voxel": { "current": "421774c7a59e" },
            }
        });
        let r = recorded(&c);
        assert_eq!(
            r,
            vec![
                rec(
                    "sky-dynamic-sky-dome@photoreal",
                    "a48d42b03883",
                    "over-live"
                ),
                rec("sky-sun-and-moon-discs@voxel", "421774c7a59e", "adopted"),
                rec("terrain-rolling-hills@gothic", "9e90ea32a6b1", "fold"),
                rec("water-wave-foam@photoreal", "14474e6f28f5", "import"),
            ]
        );
        assert_eq!(
            site_name(&r[2]),
            "terrain-rolling-hills@gothic@9e90ea32a6b1"
        );
    }

    /// The scene split is the engine's (commons_load.rs `kind_of`): a
    /// landscape or a scene-class asset flies; an object, a material and a
    /// block mix don't, each with its reason.
    #[test]
    fn only_scenes_fly_by_the_engines_split() {
        let lib = json!({ "categories": [
            { "ref_class": "scene", "assets": [{ "feature": "sky-rain" }, { "feature": "roads-bridges", "ref_class": "object" }] },
            { "assets": [{ "feature": "rocks-boulders", "ref_class": "object" }] },
        ]});
        let blocks = json!({ "landscapes": { "terrain-rolling-hills": {} } });
        assert!(is_scene_now(&lib, &blocks, "terrain-rolling-hills"));
        assert!(is_scene_now(&lib, &blocks, "sky-rain"));
        assert!(
            not_scene_why(&lib, &blocks, "roads-bridges")
                .is_some_and(|w| w.contains("object-class"))
        );
        assert!(not_scene_why(&lib, &blocks, "mix-turf").is_some_and(|w| w.contains("block mix")));
        assert!(
            not_scene_why(&lib, &blocks, "material-land-rock-limestone")
                .is_some_and(|w| w.contains("material"))
        );
        // This checkout's own catalogue: the record's scenes include the Gothic hills; the turf mix isn't one.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let read = |rel: &str| {
            serde_json::from_slice::<Value>(&std::fs::read(root.join(rel)).unwrap_or_default())
                .unwrap_or_default()
        };
        let (lib, blocks, commons) = (
            read("catalog/procedural/library.json"),
            read("catalog/procedural/blocks.json"),
            read(COMMONS_JSON),
        );
        let scenes: Vec<String> = recorded(&commons)
            .into_iter()
            .filter(|r| is_scene_now(&lib, &blocks, &r.key))
            .map(|r| r.item)
            .collect();
        assert!(
            scenes.iter().any(|s| s == "terrain-rolling-hills@gothic"),
            "{scenes:?}"
        );
        assert!(
            !scenes
                .iter()
                .any(|s| s.starts_with("mix-") || s.starts_with("material-")),
            "{scenes:?}"
        );
    }

    /// An index entry: a passing check with no outside request is
    /// self-contained and `pass`; an outside request, a site over the cap or a
    /// failed check is `fail` with the reason; a missing package or a refused
    /// build keeps its code; undrawn parts are WARNING lines.
    #[test]
    fn an_entry_says_pass_fail_size_load_time_and_warnings() {
        let r = rec("terrain-rolling-hills@gothic", "9e90ea32a6b1", "fold");
        let built: Result<Value, (String, String)> = Ok(
            json!({ "bytes": 1_900_000u64, "files": 6, "seconds": 180, "features": ["compose", "fly"], "undrawn": ["agriculture-wheat-plants is drawn by the engine's `grass` module"] }),
        );
        let good = json!({ "ok": true, "ready_ms": 3400, "outside_requests": [], "missing_files": [], "problems": [] });
        let e = entry(&r, "s", None, &built, Some(&good), 40.0);
        assert_eq!(e["status"], json!("pass"), "{e:#}");
        assert_eq!(e["self_contained"], json!(true));
        assert_eq!(e["size_mb"], json!(1.9));
        assert_eq!(e["load_seconds"], json!(3.4));
        assert_eq!(e["over_cap"], json!(false));
        assert!(
            e["warnings"][0]
                .as_str()
                .is_some_and(|w| w.starts_with("WARNING undrawn: agriculture-wheat-plants"))
        );
        let outside = json!({ "ok": false, "ready_ms": 3400, "outside_requests": ["https://cdn.example/x.js"], "problems": ["the page asked for 1 file outside its own folder: https://cdn.example/x.js"] });
        let e = entry(&r, "s", None, &built, Some(&outside), 40.0);
        assert_eq!(
            (e["status"].as_str(), e["self_contained"].as_bool()),
            (Some("fail"), Some(false))
        );
        let e = entry(&r, "s", None, &built, Some(&good), 1.0);
        assert_eq!(e["status"], json!("fail"));
        assert!(
            e["problems"][0]
                .as_str()
                .is_some_and(|p| p.contains("over Evani.app's 1 MB cap"))
        );
        let old_check = json!({ "ok": true, "ready_ms": 10, "problems": [] });
        assert_eq!(
            entry(&r, "s", None, &built, Some(&old_check), 40.0)["status"],
            json!("fail"),
            "a check that can't tell outside requests never passes"
        );
        let e = entry(
            &r,
            "s",
            None,
            &Err(("no-package".into(), "none here".into())),
            None,
            40.0,
        );
        assert_eq!(
            (e["status"].as_str(), e["code"].as_str()),
            (Some("no-package"), Some("no-package"))
        );
        let e = entry(
            &r,
            "s",
            None,
            &Err(("build-failed".into(), "trunk".into())),
            None,
            40.0,
        );
        assert_eq!(e["status"], json!("build-failed"));
        assert_eq!(
            entry(&r, "s", None, &built, None, 40.0)["status"],
            json!("built")
        );
    }

    /// What is live is Evani.app's own word (its public list): a published
    /// item it judges a scene, at its published version. A scene class it
    /// judges an object (the Gothic bridges) is listed with the reason; an
    /// unpublished item isn't live. The engine holds the live code only when
    /// its record names that version as its own.
    #[test]
    fn live_scenes_are_the_websites_published_scenes() {
        let list = json!({ "items": [
            { "asset": "terrain-rolling-hills", "style": "gothic", "ref_class": "scene", "judged_as": "scene", "published": { "version_id": "9e90ea32a6b1" } },
            { "asset": "sky-dynamic-sky-dome", "style": "photoreal", "ref_class": "scene", "judged_as": "scene", "published": { "version_id": "a48d42b03883" } },
            { "asset": "water-oceans", "style": "photoreal", "ref_class": "scene", "published": { "version_id": "959b80c850f8" } },
            { "asset": "roads-bridges", "style": "gothic", "ref_class": "scene", "judged_as": "object", "published": { "version_id": "35926228c900" } },
            { "asset": "rocks-pebbles", "style": "photoreal", "ref_class": "object", "judged_as": "object", "published": { "version_id": "479c7e1bfeaf" } },
            { "asset": "terrain-mountains", "style": "photoreal", "ref_class": "scene", "judged_as": "scene" },
        ]});
        let records = vec![
            rec("terrain-rolling-hills@gothic", "9e90ea32a6b1", "fold"),
            rec(
                "sky-dynamic-sky-dome@photoreal",
                "a48d42b03883",
                "over-live",
            ),
            rec("water-oceans@photoreal", "000000000000", "fold"),
        ];
        let (scenes, others) = live_from_public(&list, &records, &json!({}), &json!({}));
        let got: Vec<(&str, &str, &str, bool)> = scenes
            .iter()
            .map(|s| {
                (
                    s.item.as_str(),
                    s.version.as_str(),
                    s.source.as_str(),
                    in_engine(s),
                )
            })
            .collect();
        assert_eq!(
            got,
            vec![
                (
                    "sky-dynamic-sky-dome@photoreal",
                    "a48d42b03883",
                    "over-live",
                    false
                ),
                ("terrain-rolling-hills@gothic", "9e90ea32a6b1", "fold", true),
                (
                    "water-oceans@photoreal",
                    "959b80c850f8",
                    "record-differs",
                    false
                )
            ]
        );
        assert_eq!(others.len(), 1, "{others:?}");
        assert!(
            others[0]["item"] == json!("roads-bridges@gothic")
                && others[0]["why"]
                    .as_str()
                    .is_some_and(|w| w.contains("judges it an object")),
            "{others:?}"
        );
    }

    #[test]
    fn the_checks_result_is_its_last_json_line() {
        let out = "starting\n{\"not\":\"this\"}\nnoise\n{\"ok\":true,\"ready_ms\":5}\n";
        assert_eq!(
            check_result(out).map(|v| v["ready_ms"].clone()),
            Some(json!(5))
        );
        assert!(check_result("no json").is_none());
    }

    #[test]
    fn the_date_is_iso_utc() {
        let d = now_utc();
        assert_eq!(d.len(), 20, "{d}");
        assert!(
            d.starts_with("20") && d.ends_with('Z') && &d[10..11] == "T",
            "{d}"
        );
    }
}
