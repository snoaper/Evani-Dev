//! `cargo xtask commons registry ...`: the generator registry's commands
//! (docs/COMMONS_REGISTRY.md). The rules are in commons_registry.rs; this file reads
//! and writes the project's files and runs the library's example.
//!
//! Executing a generator: the example `commons_registry` is built with only that
//! generator's feature (`--features manifest,<key>`), then run as its own process
//! with a time limit, a minimal environment and a scratch folder as its working
//! folder, after the generator's source files pass the package code rules
//! (`commons::line_problem`). That is not a sandbox (docs/COMMONS_REGISTRY.md,
//! "Security"): it is every protection the engine already has, wired in.

use crate::commons_registry as reg;
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

const LIBRARY: &str = "catalog/procedural/library.json";
const BLOCKS: &str = "catalog/procedural/blocks.json";
const STORE: &str = "catalog/procedural/commons.json";
/// The default time limit on one generation (the build before it has none of its own).
const RUN_TIMEOUT_S: u64 = 120;

/// One file an import changed: its path, its bytes before (None: it was new) and after (None: deleted).
pub type Changed = (String, Option<Vec<u8>>, Option<Vec<u8>>);

pub fn usage() -> &'static str {
    "  cargo xtask commons registry manifest [--asset <key>] [--check]   (every catalogue entry as a generator manifest; --check: all of them meet evani-generator/1)\n  cargo xtask commons registry configure --asset <key> [--params '<json>']   (settings checked against the schema and constraints; nothing runs)\n  cargo xtask commons registry discover --asset <key> --live   (the code's schema, built with only that generator, against the catalogue's snapshot)\n  cargo xtask commons registry run --asset <key> [--params '<json>'] [--quality high|medium|low|custom [--density d]] [--style WK24] [--repeat 2] [--timeout-s 120] [--item <key>@<style> --version <id>]   (configure, execute, validate: the objective record; with --version it is linked to that version)\n  cargo xtask commons registry reproduce --item <key>@<style> --version <id>   (its latest check run again, compared within the structural tolerance)\n  cargo xtask commons registry graph [--item <key>]   (dependency cycles and version conflicts; --item: its build order)\n  cargo xtask commons registry versions --item <key>@<style>\n  cargo xtask commons registry version add --item <key>@<style> --id <id> [--parent <id>] [--content-hash sha256:..] [--engine <commit>] [--generator-version x.y.z]\n  cargo xtask commons registry version promote --item <key>@<style> --id <id> --to candidate|validated|published|deprecated [--by <who>] [--why <why>]\n  cargo xtask commons registry version rollback --item <key>@<style> [--restore] [--to-engine] [--by <who>] [--why <why>]\n  cargo xtask commons registry visual --item <key>@<style> --version <id> --record <evani-visual-eval/1 json>   (kept apart: never a validation)\n  cargo xtask commons registry provenance --item <key>@<style> --version <id> --task <task> --reviewer-record <Evani.App's record json> [--author-record <json>] [--typed-reviewer <m>]"
}

fn opt(args: &[String], k: &str) -> Option<String> {
    let i = args.iter().position(|a| a == k)?;
    args.get(i + 1).filter(|v| !v.starts_with("--")).cloned()
}

fn has(args: &[String], k: &str) -> bool {
    args.iter().any(|a| a == k)
}

fn need(args: &[String], k: &str) -> Result<String, String> {
    opt(args, k).ok_or_else(|| format!("commons registry: {k} is needed\n{}", usage()))
}

fn now() -> String {
    crate::review::utc_string(SystemTime::now())
}

fn read_json(path: &Path) -> Result<Value, String> {
    let t = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&t).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn library(root: &Path) -> Result<Value, String> {
    read_json(&root.join(LIBRARY))
}

pub fn blocks(root: &Path) -> Result<Value, String> {
    read_json(&root.join(BLOCKS))
}

/// The manifest of one catalogue entry in this checkout.
pub fn manifest(root: &Path, key: &str) -> Result<Value, String> {
    let (lib, bl) = (library(root)?, blocks(root)?);
    let (c, a) = reg::entry(&lib, key).ok_or_else(|| format!("commons registry: `{key}` is not in {LIBRARY}"))?;
    Ok(reg::manifest_of(key, c, a, &bl))
}

/// The project's commons.json (made fresh, in the importer's own form, when missing).
pub fn load_store(root: &Path) -> Result<Value, String> {
    let p = root.join(STORE);
    if p.is_file() {
        read_json(&p)
    } else {
        Ok(json!({ "format": "evani-commons-adopted/1", "about": "Evani.commons versions adopted into this project (cargo xtask commons import; docs/EVANI_COMMONS.md). Written by the importer.", "adopted": {} }))
    }
}

pub fn save_store(root: &Path, v: &Value) -> Result<(), String> {
    let p = root.join(STORE);
    let text = format!("{}\n", serde_json::to_string_pretty(v).map_err(|e| e.to_string())?);
    std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))
}

/// A record's folder: `.evani/commons/registry/<item>/<version>/`.
pub fn record_dir(root: &Path, item: &str, id: &str) -> PathBuf {
    root.join(reg::RECORDS_DIR).join(item).join(id)
}

/// Write a record as the next `<kind>-<n>.json` in its folder: (path relative to the project, sha256).
pub fn write_record(root: &Path, item: &str, id: &str, kind: &str, v: &Value) -> Result<(String, String), String> {
    let dir = record_dir(root, item, id);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let n = (1..10_000).find(|n| !dir.join(format!("{kind}-{n}.json")).exists()).unwrap_or(10_000);
    let name = if kind == "provenance" { "provenance.json".to_string() } else { format!("{kind}-{n}.json") };
    let bytes = format!("{}\n", serde_json::to_string_pretty(v).map_err(|e| e.to_string())?).into_bytes();
    let p = dir.join(&name);
    std::fs::write(&p, &bytes).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok((format!("{}/{item}/{id}/{name}", reg::RECORDS_DIR), crate::commons::sha_hex(&bytes)))
}

/// Read a record back by its link, refusing one whose bytes aren't the linked SHA-256.
pub fn read_record(root: &Path, file: &str, sha256: &str) -> Result<Value, String> {
    let p = root.join(file);
    let b = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    if crate::commons::sha_hex(&b) != sha256 {
        return Err(format!("{file}: its bytes are not the record the version links (SHA-256 differs): it was changed after it was written"));
    }
    serde_json::from_slice(&b).map_err(|e| format!("{file}: {e}"))
}

/// The import's hook (`commons import`, record_adoption): the adopted version into
/// the item's history as published and current, and each file's earlier copy under
/// its record folder (`before/<path>`) for `version rollback --restore`.
pub fn record_adoption_version(root: &Path, store: &mut Value, pkg: &crate::commons::Package, item: &str, adopted: &Value, changed: &[Changed]) -> Result<(), String> {
    let item = item.to_string();
    let id = adopted["version_id"].as_str().map(str::to_string).unwrap_or_else(|| pkg.hash12());
    let m = &pkg.manifest;
    let asset = m["asset"]["key"].as_str().unwrap_or("");
    let gv = library(root).ok().and_then(|lib| {
        let bl = blocks(root).unwrap_or(json!({}));
        reg::entry(&lib, asset).map(|(c, a)| reg::manifest_of(asset, c, a, &bl)["version"].as_str().unwrap_or("0.0.0").to_string())
    });
    let files: Vec<Value> = changed
        .iter()
        .map(|(p, b, a)| json!({ "path": p, "before_sha256": b.as_deref().map(crate::commons::sha_hex), "after_sha256": a.as_deref().map(crate::commons::sha_hex) }))
        .collect();
    let im = reg::Imported {
        item: &item,
        id: &id,
        based_on: m["based_on"].as_str(),
        generator_version: gv.as_deref().unwrap_or("0.0.0"),
        content_hash: pkg.content_hash.as_str(),
        engine_commit: m["engine"]["commit"].as_str(),
        adopted: adopted.clone(),
        files,
    };
    let at = adopted["adopted_at"].as_str().unwrap_or("").to_string();
    reg::record_import(store, &im, &reg::Act { at: &at, by: "commons import", why: "adopted: a version Evani.app published with the owner's approval" })
}

/// After an import is final (its check passed): each file's earlier copy under the
/// version's record folder (`before/<path>`). A missing copy only means that file
/// can't be put back by `version rollback --restore`.
pub fn keep_before_copies(root: &Path, item: &str, id: &str, changed: &[Changed]) {
    let dir = record_dir(root, item, id).join("before");
    for (p, before, _) in changed {
        if let Some(b) = before {
            let t = dir.join(p);
            if let Some(d) = t.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = std::fs::write(&t, b);
        }
    }
}

/// Put back the files the current version wrote, as they were before its import:
/// every file must still be as the version wrote it (else nothing is changed).
pub fn restore_files(root: &Path, store: &Value, item: &str, id: &str) -> Result<Vec<String>, String> {
    let v = reg::version(store, item, id).ok_or_else(|| format!("{item} has no version {id}"))?;
    let files = v["files"].as_array().ok_or_else(|| format!("{item} {id} was not adopted by an import here: no files to put back"))?;
    // Under the block's one name, else an alias an older import kept them under.
    let ids = crate::commons_ids::Ids::at(root);
    let named = std::iter::once(ids.block(item)).chain(ids.block_aliases(item)).chain(std::iter::once(item.to_string()));
    let dir = named.map(|n| record_dir(root, &n, id).join("before")).find(|d| d.is_dir()).unwrap_or_else(|| record_dir(root, item, id).join("before"));
    let mut plan: Vec<(PathBuf, Option<Vec<u8>>)> = Vec::new();
    for f in files {
        let path = f["path"].as_str().ok_or("a file without a path")?;
        if crate::commons::path_problem(path).is_some() {
            return Err(format!("{path}: not a path a version may change"));
        }
        let target = root.join(path);
        let now = std::fs::read(&target).ok();
        if now.as_deref().map(crate::commons::sha_hex) != f["after_sha256"].as_str().map(str::to_string) {
            return Err(format!("{path} changed since {id} was adopted: nothing was put back (commit or undo that change first)"));
        }
        let before = match f["before_sha256"].as_str() {
            None => None,
            Some(want) => {
                let b = std::fs::read(dir.join(path)).map_err(|_| format!("{path}: its earlier copy isn't in {} (restore it from git instead)", dir.display()))?;
                if crate::commons::sha_hex(&b) != want {
                    return Err(format!("{path}: its earlier copy isn't the one recorded (SHA-256 differs)"));
                }
                Some(b)
            }
        };
        plan.push((target, before));
    }
    let mut undo: Vec<(PathBuf, Option<Vec<u8>>)> = Vec::new();
    let mut done = Vec::new();
    for (t, b) in &plan {
        undo.push((t.clone(), std::fs::read(t).ok()));
        let r = match b {
            Some(b) => std::fs::write(t, b),
            None => std::fs::remove_file(t),
        };
        if let Err(e) = r {
            for (u, ub) in undo.iter().rev() {
                let _ = match ub {
                    Some(x) => std::fs::write(u, x),
                    None => std::fs::remove_file(u),
                };
            }
            return Err(format!("{}: {e}; nothing was put back", t.display()));
        }
        done.push(t.strip_prefix(root).unwrap_or(t).to_string_lossy().replace('\\', "/"));
    }
    Ok(done)
}

/// Roll an item back in `store` (the history step is tried first, so a refused
/// rollback changes no file), with `restore` putting the current version's files
/// back as they were before its import; the adoption record follows the pointer.
/// (from, to, files put back).
pub fn rollback_item(root: &Path, store: &mut Value, item: &str, act: &reg::Act, restore: bool, to_engine: bool) -> Result<(String, Option<String>, Vec<String>), String> {
    let mut trial = store.clone();
    let (from, to) = reg::rollback(&mut trial, item, act, to_engine)?;
    let restored = if restore { restore_files(root, store, item, &from)? } else { Vec::new() };
    let adopted = to.as_deref().and_then(|t| reg::version(&trial, item, t)).map(|v| v["adopted"].clone()).filter(Value::is_object);
    if let Some(ad) = trial.get_mut("adopted").and_then(Value::as_object_mut) {
        match adopted {
            Some(r) => {
                ad.insert(item.to_string(), r);
            }
            None => {
                ad.remove(item);
            }
        }
    }
    *store = trial;
    Ok((from, to, restored))
}

/// Settings from `--params` (a JSON object), or none.
fn params_arg(args: &[String]) -> Result<Map<String, Value>, String> {
    match opt(args, "--params") {
        None => Ok(Map::new()),
        Some(t) => match serde_json::from_str::<Value>(&t) {
            Ok(Value::Object(o)) => Ok(o),
            _ => Err("commons registry: --params is one JSON object of settings, like '{\"height\": 12}'".into()),
        },
    }
}

/// The generator's own source files, checked by the package code rules before they are built.
pub fn source_problems(root: &Path, m: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for f in m["source"]["code"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
        let Some(path) = f.as_str() else { continue };
        if crate::commons::path_problem(path).is_some() {
            out.push(format!("{path}: generator code lives in the paths a package may change"));
            continue;
        }
        match std::fs::read_to_string(root.join(path)) {
            Ok(t) => {
                for (i, line) in t.lines().enumerate() {
                    if let Some(rule) = crate::commons::line_problem(line) {
                        out.push(format!("{path}:{}: {rule}", i + 1));
                    }
                }
            }
            Err(e) => out.push(format!("{path}: {e}")),
        }
    }
    out
}

/// Build the example with only `key`'s feature; the executable's path.
fn build_example(root: &Path, key: &str) -> Result<(PathBuf, Value), String> {
    let features = format!("manifest,{key}");
    eprintln!("commons registry: building the generator `{key}` alone (--features {features}; the first build takes a few minutes)");
    let o = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["build", "-q", "-p", "evani-procedural-lib", "--example", "commons_registry", "--features", &features, "--message-format=json-render-diagnostics"])
        .current_dir(root)
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("cargo: {e}"))?;
    let out = String::from_utf8_lossy(&o.stdout);
    if !o.status.success() {
        return Err(format!("commons registry: `{key}` did not compile (the compile check failed)"));
    }
    let exe = out
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["reason"] == "compiler-artifact" && v["target"]["name"] == "commons_registry")
        .find_map(|v| v["executable"].as_str().map(PathBuf::from))
        .ok_or("commons registry: cargo named no commons_registry executable")?;
    Ok((exe, json!({ "passed": true, "how": "cargo build of this checkout's code with only the generator's feature", "features": ["manifest", key] })))
}

/// Run the built example with `args` under the time limit, a minimal environment
/// and a scratch working folder; its `<tag> {json}` line.
fn run_example(root: &Path, exe: &Path, args: &[String], tag: &str, timeout: Duration) -> Result<Value, String> {
    let scratch = root.join(".evani/tmp/commons-registry/run");
    std::fs::create_dir_all(&scratch).map_err(|e| format!("{}: {e}", scratch.display()))?;
    let mut cmd = Command::new(exe);
    cmd.args(args).current_dir(&scratch).env_clear().stdout(Stdio::piped()).stderr(Stdio::piped());
    for k in ["SystemRoot", "SYSTEMROOT", "WINDIR", "TEMP", "TMP"] {
        if let Ok(v) = std::env::var(k) {
            cmd.env(k, v);
        }
    }
    let mut child = cmd.spawn().map_err(|e| format!("{}: {e}", exe.display()))?;
    let mut so = child.stdout.take().ok_or("no stdout")?;
    let mut se = child.stderr.take().ok_or("no stderr")?;
    let t_out = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = std::io::Read::read_to_string(&mut so, &mut s);
        s
    });
    let t_err = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = std::io::Read::read_to_string(&mut se, &mut s);
        s
    });
    let start = Instant::now();
    let status = loop {
        if let Some(st) = child.try_wait().map_err(|e| e.to_string())? {
            break st;
        }
        if start.elapsed() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("commons registry: the generator ran over its time limit ({} s) and was stopped", timeout.as_secs()));
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let stdout = t_out.join().unwrap_or_default();
    let stderr = t_err.join().unwrap_or_default();
    let line = stdout.lines().rev().find_map(|l| l.strip_prefix(tag).map(str::trim));
    match line {
        Some(l) => serde_json::from_str(l).map_err(|e| format!("its {tag} line isn't JSON: {e}")),
        None => Err(format!("commons registry: the generator printed no {tag} line (exit {:?}): {}", status.code(), stderr.lines().last().unwrap_or(""))),
    }
}

/// The settings a run hands the example: numbers and colours as JSON.
fn params_json(values: &Map<String, Value>) -> String {
    Value::Object(values.clone()).to_string()
}

/// Configure, build, execute and validate one generator: (validation record, run line).
/// One registry run: which generator, its settings and quality, and the version its record belongs to.
pub struct RunSpec<'a> {
    pub key: &'a str,
    pub given: &'a Map<String, Value>,
    pub quality: &'a str,
    pub density: Option<f64>,
    pub style: &'a str,
    pub repeat: u32,
    pub timeout: Duration,
    pub item: &'a str,
    pub id: &'a str,
}

pub fn run_one(root: &Path, spec: &RunSpec) -> Result<(Value, Value), String> {
    let RunSpec { key, given, quality, density, style, repeat, timeout, item, id } = *spec;
    let m = manifest(root, key)?;
    let problems = reg::manifest_problems(&m);
    if !problems.is_empty() {
        return Err(format!("commons registry: {key}'s manifest doesn't meet {}:\n  {}", reg::GENERATOR_FORMAT, problems.join("\n  ")));
    }
    let values = reg::configure(&m, given).map_err(|e| format!("commons registry: refused before anything ran:\n  {}", e.join("\n  ")))?;
    let density = match quality {
        "custom" => density.filter(|d| (0.1..=2.0).contains(d)).ok_or("commons registry: --quality custom needs --density 0.1..2")?,
        q => m["quality"][q]["density"].as_f64().ok_or_else(|| format!("commons registry: `{q}` is no quality profile (low, medium, high, custom)"))?,
    };
    let src = source_problems(root, &m);
    if !src.is_empty() {
        return Err(format!("commons registry: the generator's code breaks the package code rules, so it isn't built or run:\n  {}", src.join("\n  ")));
    }
    let (exe, compile) = build_example(root, key)?;
    let args: Vec<String> = ["run", key, "--params", &params_json(&values), "--style", style, "--density", &format!("{density}"), "--repeat", &repeat.max(2).to_string()].iter().map(|s| s.to_string()).collect();
    let run = run_example(root, &exe, &args, "evani-registry-run ", timeout)?;
    let mut compile = compile;
    compile["sources"] = json!(m["source"]["code"].as_array().map(Vec::as_slice).unwrap_or(&[]).iter().filter_map(|f| {
        let p = f.as_str()?;
        Some(json!({ "path": p, "sha256": std::fs::read(root.join(p)).ok().map(|b| crate::commons::sha_hex(&b)) }))
    }).collect::<Vec<_>>());
    let rec = reg::validation_record(item, id, &m, &run, &compile, quality, &now());
    Ok((rec, run))
}

/// The project's record with every block under its one name (commons_ids): what
/// the registry's commands read, and so write back.
pub fn load_store_canonical(root: &Path) -> Result<Value, String> {
    let ids = crate::commons_ids::Ids::at(root);
    Ok(crate::commons_ids::canonical_store(&load_store(root)?, &ids, &now(), crate::commons_ids::WHY).0)
}

pub fn cmd(root: &Path, args: &[String]) -> Result<(), String> {
    // One name per block: `--item` takes a material's short id too and means its long one.
    let ids = crate::commons_ids::Ids::at(root);
    let args: Vec<String> = args.iter().enumerate().map(|(i, a)| if i > 0 && args[i - 1] == "--item" { ids.block(a) } else { a.clone() }).collect();
    let args = args.as_slice();
    let load_store = load_store_canonical;
    let rest = args.get(1..).unwrap_or(&[]);
    match args.first().map(String::as_str) {
        Some("manifest") => {
            let (lib, bl) = (library(root)?, blocks(root)?);
            if let Some(key) = opt(rest, "--asset") {
                let (c, a) = reg::entry(&lib, &key).ok_or_else(|| format!("`{key}` is not in {LIBRARY}"))?;
                let m = reg::manifest_of(&key, c, a, &bl);
                println!("{}", serde_json::to_string_pretty(&m).map_err(|e| e.to_string())?);
                let p = reg::manifest_problems(&m);
                return if p.is_empty() { Ok(()) } else { Err(p.join("\n")) };
            }
            let all = reg::entries(&lib);
            let mut bad = Vec::new();
            let mut registered = 0;
            for (k, c, a) in &all {
                let m = reg::manifest_of(k, c, a, &bl);
                registered += usize::from(m["registered"] == true);
                bad.extend(reg::manifest_problems(&m));
            }
            if has(rest, "--check") || !bad.is_empty() {
                println!("commons registry manifest: {} generators, {registered} registered, {} problems", all.len(), bad.len());
            } else {
                let ms: Vec<Value> = all.iter().map(|(k, c, a)| reg::manifest_of(k, c, a, &bl)).collect();
                println!("{}", Value::Array(ms));
            }
            if bad.is_empty() { Ok(()) } else { Err(bad.join("\n")) }
        }
        Some("configure") => {
            let key = need(rest, "--asset")?;
            let m = manifest(root, &key)?;
            match reg::configure(&m, &params_arg(rest)?) {
                Ok(v) => {
                    println!("{}", json!({ "configured": true, "asset": key, "values": v }));
                    Ok(())
                }
                Err(e) => {
                    println!("{}", json!({ "configured": false, "asset": key, "problems": e }));
                    Err(format!("commons registry configure: refused:\n  {}", e.join("\n  ")))
                }
            }
        }
        Some("discover") => {
            let key = need(rest, "--asset")?;
            let m = manifest(root, &key)?;
            if !has(rest, "--live") {
                println!("{}", json!({ "asset": key, "schema": m["schema"], "params": m["params"], "schema_sha256": m["schema_sha256"] }));
                return Ok(());
            }
            let (exe, _) = build_example(root, &key)?;
            let code = run_example(root, &exe, &["describe".to_string(), key.clone()], "evani-registry-describe ", Duration::from_secs(RUN_TIMEOUT_S))?;
            let code_lines = code["schema_lines"].as_str().unwrap_or("");
            let snap_lines = m["params"].as_array().and_then(|p| reg::schema_lines(p));
            println!("{}", json!({ "asset": key, "code": code, "snapshot_matches": snap_lines.as_deref() == Some(code_lines) }));
            match snap_lines {
                Some(s) if s == code_lines => Ok(()),
                Some(_) => Err(format!("commons registry discover: {key}'s catalogue snapshot (generator.params) is not its code's schema: put the code's params above into the block and raise generator.version")),
                None => {
                    println!("commons registry discover: {key} has no snapshot yet: its code's params are above");
                    Ok(())
                }
            }
        }
        Some("run") => {
            let key = need(rest, "--asset")?;
            let quality = opt(rest, "--quality").unwrap_or_else(|| "high".into());
            let density = opt(rest, "--density").and_then(|d| d.parse::<f64>().ok());
            let style = opt(rest, "--style").unwrap_or_else(|| "WK24".into());
            let repeat = opt(rest, "--repeat").and_then(|n| n.parse::<u32>().ok()).unwrap_or(2);
            let timeout = Duration::from_secs(opt(rest, "--timeout-s").and_then(|n| n.parse().ok()).unwrap_or(RUN_TIMEOUT_S));
            let (item, id) = (opt(rest, "--item"), opt(rest, "--version"));
            let (item_s, id_s) = (item.clone().unwrap_or_else(|| format!("{key}@WK24")), id.clone().unwrap_or_else(|| "unversioned".into()));
            let given = params_arg(rest)?;
            let (rec, _) = run_one(root, &RunSpec { key: &key, given: &given, quality: &quality, density, style: &style, repeat, timeout, item: &item_s, id: &id_s })?;
            let passed = rec["passed"] == true;
            let (file, sha) = write_record(root, &item_s, &id_s, "validation", &rec)?;
            let mut note = String::new();
            if let (Some(item), Some(id)) = (item, id) {
                let mut store = load_store(root)?;
                let state = reg::record_check(&mut store, &item, &id, &reg::RecordRef { file: file.clone(), sha256: sha.clone(), passed, at: rec["at"].as_str().unwrap_or("").into() }, &reg::Act { at: &now(), by: "commons registry run", why: if passed { "its objective check passed" } else { "its objective check failed" } })?;
                save_store(root, &store)?;
                note = format!("; {item} {id} is now {state}");
            }
            println!("{}", serde_json::to_string_pretty(&rec).map_err(|e| e.to_string())?);
            println!("commons registry run: {key}: {} ({file}, sha256 {}){note}", if passed { "passed" } else { "FAILED" }, &sha[..12]);
            if passed { Ok(()) } else { Err(format!("commons registry run: failed checks: {}", rec["failed"])) }
        }
        Some("reproduce") => {
            let (item, id) = (need(rest, "--item")?, need(rest, "--version")?);
            let store = load_store(root)?;
            let v = reg::version(&store, &item, &id).ok_or_else(|| format!("{item} has no version {id}"))?;
            let link = v["checks"].as_array().and_then(|c| c.last()).ok_or_else(|| format!("{item} {id} has no check to reproduce"))?;
            let want = read_record(root, link["file"].as_str().unwrap_or(""), link["sha256"].as_str().unwrap_or(""))?;
            let key = want["generator"].as_str().ok_or("the record names no generator")?.to_string();
            let run = &want["run"];
            let given = run["values"].as_object().cloned().unwrap_or_default();
            let (rec, _) = run_one(root, &RunSpec { key: &key, given: &given, quality: "custom", density: run["density"].as_f64(), style: run["style"].as_str().unwrap_or("WK24"), repeat: 2, timeout: Duration::from_secs(RUN_TIMEOUT_S), item: &item, id: &id })?;
            let d = reg::fingerprint_differences(&want["fingerprint"], &rec["fingerprint"]);
            println!("{}", json!({ "item": item, "version": id, "reproduced": d.is_empty(), "tolerance": reg::TOLERANCE, "differences": d }));
            if d.is_empty() { Ok(()) } else { Err("commons registry reproduce: the output differs beyond the tolerance".into()) }
        }
        Some("graph") => {
            let (lib, bl) = (library(root)?, blocks(root)?);
            let g = reg::graph(&lib, &bl);
            let engine = reg::semver(env!("CARGO_PKG_VERSION")).unwrap_or(reg::Semver(0, 1, 0));
            let (ids, order) = match opt(rest, "--item") {
                Some(k) => {
                    let order = reg::closure(&g, &k).map_err(|c| format!("commons registry graph: a dependency cycle: {}", c.join(" -> ")))?;
                    (Some(order.iter().cloned().collect()), Some(order))
                }
                None => (None, None),
            };
            let cyc = reg::cycle(&g);
            let conflicts = reg::conflicts(&g, ids.as_ref(), engine);
            println!("{}", json!({ "nodes": g.len(), "cycle": cyc, "conflicts": conflicts, "order": order }));
            match (cyc, conflicts.is_empty()) {
                (Some(c), _) => Err(format!("commons registry graph: a dependency cycle: {}", c.join(" -> "))),
                (None, false) => Err(format!("commons registry graph: {} version conflicts", conflicts.len())),
                (None, true) => Ok(()),
            }
        }
        Some("versions") => {
            let item = need(rest, "--item")?;
            let store = load_store(root)?;
            println!("{}", serde_json::to_string_pretty(reg::item_record(&store, &item).unwrap_or(&Value::Null)).map_err(|e| e.to_string())?);
            println!("commons registry versions: {item}: current {}", reg::current(&store, &item).as_deref().unwrap_or("none (the engine's own code)"));
            Ok(())
        }
        Some("version") => {
            let sub = rest.first().map(String::as_str);
            let a = rest.get(1..).unwrap_or(&[]);
            let item = need(a, "--item")?;
            let at = now();
            let by = opt(a, "--by").unwrap_or_else(|| "commons registry".into());
            let why = opt(a, "--why").unwrap_or_default();
            let act = reg::Act { at: &at, by: &by, why: &why };
            let mut store = load_store(root)?;
            match sub {
                Some("add") => {
                    let key = item.split('@').next().unwrap_or("").to_string();
                    let m = manifest(root, &key)?;
                    let nv = reg::NewVersion {
                        id: need(a, "--id")?,
                        parent: opt(a, "--parent"),
                        generator_version: opt(a, "--generator-version").unwrap_or_else(|| m["version"].as_str().unwrap_or("0.0.0").to_string()),
                        content_hash: opt(a, "--content-hash"),
                        engine_commit: opt(a, "--engine"),
                        schema_sha256: m["schema_sha256"].as_str().map(str::to_string),
                    };
                    reg::add(&mut store, &item, &nv, &act)?;
                }
                Some("promote") => reg::promote(&mut store, &item, &need(a, "--id")?, &need(a, "--to")?, &act)?,
                Some("rollback") => {
                    let (from, to, restored) = rollback_item(root, &mut store, &item, &act, has(a, "--restore"), has(a, "--to-engine"))?;
                    println!("commons registry: {item} rolled back from {from} to {}; files put back: {}", to.as_deref().unwrap_or("the engine's own code"), if restored.is_empty() { "none (pass --restore to put the code back too)".into() } else { restored.join(", ") });
                }
                _ => return Err(format!("commons registry version add|promote|rollback\n{}", usage())),
            }
            save_store(root, &store)?;
            println!("{}", serde_json::to_string_pretty(reg::item_record(&store, &item).unwrap_or(&Value::Null)).map_err(|e| e.to_string())?);
            Ok(())
        }
        Some("visual") => {
            let (item, id) = (need(rest, "--item")?, need(rest, "--version")?);
            let v = read_json(Path::new(&need(rest, "--record")?))?;
            let p = reg::visual_problems(&v);
            if !p.is_empty() {
                return Err(format!("commons registry visual: refused:\n  {}", p.join("\n  ")));
            }
            let mut store = load_store(root)?;
            reg::version(&store, &item, &id).ok_or_else(|| format!("{item} has no version {id}"))?;
            let (file, sha) = write_record(root, &item, &id, "visual", &v)?;
            reg::record_visual(&mut store, &item, &id, &file, &sha)?;
            save_store(root, &store)?;
            println!("commons registry visual: kept {file} (an estimate: {item} {id} stays {})", reg::version(&store, &item, &id).map_or("?", |x| x["state"].as_str().unwrap_or("?")));
            Ok(())
        }
        Some("provenance") => {
            let (item, id, task) = (need(rest, "--item")?, need(rest, "--version")?, need(rest, "--task")?);
            let reviewer = read_json(Path::new(&need(rest, "--reviewer-record")?))?;
            let author = opt(rest, "--author-record").map(|p| read_json(Path::new(&p))).transpose()?;
            let mut store = load_store(root)?;
            let v = reg::version(&store, &item, &id).ok_or_else(|| format!("{item} has no version {id}"))?.clone();
            let last = v["checks"].as_array().and_then(|c| c.last()).cloned();
            let run = match &last {
                Some(l) => read_record(root, l["file"].as_str().unwrap_or(""), l["sha256"].as_str().unwrap_or("")).ok(),
                None => None,
            };
            let params = run.as_ref().map_or(Value::Null, |r| r["run"]["values"].clone());
            let seed = run.as_ref().and_then(|r| r["run"]["seed"].as_u64());
            let typed = opt(rest, "--typed-reviewer");
            let at = now();
            let rec = reg::provenance(&reg::Provenance { item: &item, id: &id, task: &task, params: &params, seed, run_sha256: last.as_ref().and_then(|l| l["sha256"].as_str()), reviewer: &reviewer, author: author.as_ref(), typed_reviewer: typed.as_deref(), at: &at })?;
            let (file, sha) = write_record(root, &item, &id, "provenance", &rec)?;
            reg::record_provenance(&mut store, &item, &id, &file, &sha)?;
            save_store(root, &store)?;
            println!("{}", serde_json::to_string_pretty(&rec).map_err(|e| e.to_string())?);
            Ok(())
        }
        _ => Err(format!("usage:\n{}", usage())),
    }
}
