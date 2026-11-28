//! Evani.commons' generator registry (docs/COMMONS_REGISTRY.md; DECISIONS.md "One
//! generator registry: the Commons catalogue"). The catalogue
//! (catalog/procedural/library.json) stays the one source of truth for procedural
//! capabilities; this module adds, without a second registry:
//!
//! - **The manifest** ([`manifest_of`]): every catalogue entry read as one
//!   machine-readable generator manifest (`evani-generator/1`). An entry's optional
//!   `generator` block adds what the catalogue didn't carry (a semver version, the
//!   parameter schema snapshot, constraints between settings, seed, dependencies,
//!   outputs, quality profiles, compatibility, validation limits, examples,
//!   performance); everything else is the entry's own fields. An entry with no
//!   block still gets a full manifest with documented defaults (`registered: false`).
//!   [`manifest_problems`] is the schema check.
//! - **configure** ([`configure`]): settings checked against the snapshot and the
//!   constraints, with no build (out-of-range values are refused).
//! - **Composition** ([`graph`], [`cycle`], [`conflicts`], [`closure`]): the
//!   building-block links (catalog/procedural/blocks.json) and each block's
//!   `requires` version ranges, with cycle and version-conflict detection.
//! - **The version lifecycle** ([`add`], [`promote`], [`record_check`],
//!   [`rollback`], [`record_import`]): draft, candidate, validated, published,
//!   deprecated, each version with its parent, one explicit current pointer per
//!   item, kept beside the adoption record in catalog/procedural/commons.json
//!   (`versions`; the library build still reads only `adopted`).
//! - **Records, kept apart**: objective validation, visual evaluation (AI scores are
//!   estimates, never a validation) and provenance, as separate files under
//!   `.evani/commons/registry/<item>/<version>/`, each linked from the version by
//!   its SHA-256.
//!
//! The execute and reproduce steps run the library's example `commons_registry`
//! (evani-procedural's `manifest` interface) with only that generator's feature:
//! see `commons_registry_cli.rs`.

use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub const GENERATOR_FORMAT: &str = "evani-generator/1";
/// The generator interface evani-procedural's `manifest` module implements.
pub const API: &str = "evani-procedural/1";
pub const STATES: [&str; 5] = ["draft", "candidate", "validated", "published", "deprecated"];
pub const VALIDATION_FORMAT: &str = "evani-validation/1";
pub const VISUAL_FORMAT: &str = "evani-visual-eval/1";
pub const PROVENANCE_FORMAT: &str = "evani-provenance/1";
/// Where the records live (never committed; linked from the version by SHA-256).
pub const RECORDS_DIR: &str = ".evani/commons/registry";
/// The default limit on degenerate triangles: a thousandth of them.
pub const MAX_DEGENERATE: f64 = 0.001;
/// The documented reproduction tolerance's name (evani-procedural `Tolerance::STRUCTURAL`).
pub const TOLERANCE: &str = "structural/1";

// ---------- semver ----------

/// A plain `major.minor.patch` version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Semver(pub u64, pub u64, pub u64);

impl std::fmt::Display for Semver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// `1.2.3` (no pre-release or build part; no leading zeros).
pub fn semver(s: &str) -> Option<Semver> {
    let p: Vec<&str> = s.trim().split('.').collect();
    if p.len() != 3 || p.iter().any(|x| x.is_empty() || !x.bytes().all(|b| b.is_ascii_digit()) || (x.len() > 1 && x.starts_with('0'))) {
        return None;
    }
    Some(Semver(p[0].parse().ok()?, p[1].parse().ok()?, p[2].parse().ok()?))
}

fn caret(v: Semver) -> (Semver, Semver) {
    let hi = match v {
        Semver(0, 0, p) => Semver(0, 0, p + 1),
        Semver(0, m, _) => Semver(0, m + 1, 0),
        Semver(x, _, _) => Semver(x + 1, 0, 0),
    };
    (v, hi)
}

/// Whether `v` meets `req`: `*`, `1.2.3` or `^1.2.3` (Cargo's caret), `~1.2.3`,
/// `=1.2.3`, or comparators joined by commas (`>=1.0.0, <2.0.0`).
pub fn satisfies(v: Semver, req: &str) -> Result<bool, String> {
    let req = req.trim();
    if req == "*" {
        return Ok(true);
    }
    let bad = || format!("version range `{req}`: use *, 1.2.3, ^1.2.3, ~1.2.3, =1.2.3 or comparators like >=1.0.0, <2.0.0");
    let mut ok = true;
    for part in req.split(',') {
        let part = part.trim();
        let (op, rest) = ["^", "~", ">=", "<=", "=", ">", "<"].iter().find_map(|op| part.strip_prefix(op).map(|r| (*op, r.trim()))).unwrap_or(("^", part));
        let w = semver(rest).ok_or_else(bad)?;
        ok &= match op {
            "^" => {
                let (lo, hi) = caret(w);
                v >= lo && v < hi
            }
            "~" => v >= w && v < Semver(w.0, w.1 + 1, 0),
            "=" => v == w,
            ">=" => v >= w,
            "<=" => v <= w,
            ">" => v > w,
            "<" => v < w,
            _ => return Err(bad()),
        };
    }
    Ok(ok)
}

// ---------- the manifest ----------

/// Every catalogue entry as `(library key, category, asset)`.
pub fn entries(lib: &Value) -> Vec<(String, &Value, &Value)> {
    let mut out = Vec::new();
    for c in lib["categories"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
        for a in c["assets"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
            if let Some(f) = a["feature"].as_str() {
                out.push((f.to_string(), c, a));
            }
        }
    }
    out
}

/// One entry by its library key.
pub fn entry<'a>(lib: &'a Value, key: &str) -> Option<(&'a Value, &'a Value)> {
    for c in lib["categories"].as_array()? {
        for a in c["assets"].as_array()? {
            if a["feature"] == key {
                return Some((c, a));
            }
        }
    }
    None
}

/// The version an entry with no `generator.version` implies from its status
/// (documented: todo/placeholder 0.0.0, basic 0.1.0, done 1.0.0).
pub fn implied_version(status: &str) -> &'static str {
    match status {
        "done" => "1.0.0",
        "basic" => "0.1.0",
        _ => "0.0.0",
    }
}

/// The default quality profiles: the tiers' mesh densities (evani-procedural
/// `detail::Density::for_tier`) and a custom density in the interface's range.
pub fn default_quality() -> Value {
    json!({ "low": { "density": 0.45 }, "medium": { "density": 0.7 }, "high": { "density": 1.0 }, "custom": { "density_min": 0.1, "density_max": 2.0 } })
}

/// The building blocks an item is made of (blocks.json `needs`): `{ id, kind, why }`.
pub fn block_links(blocks: &Value, key: &str) -> Vec<Value> {
    blocks["needs"][key]
        .as_array()
        .map(|l| l.iter().map(|e| json!({ "id": e["block"], "kind": e["kind"], "why": e["why"] })).collect())
        .unwrap_or_default()
}

fn or<'a>(v: &'a Value, d: &'a Value) -> &'a Value {
    if v.is_null() { d } else { v }
}

/// The SHA-256 of a parameter snapshot's canonical text (evani-procedural
/// `manifest::schema_lines`: the same text from the code means the same schema).
pub fn schema_lines(params: &[Value]) -> Option<String> {
    let f = |v: &Value| v.as_f64().map(|x| format!("{:?}", x as f32));
    let mut s = String::new();
    for p in params {
        let name = p["name"].as_str()?;
        match p["type"].as_str()? {
            "number" => s.push_str(&format!("{name}|num|{}|{}|{}|{}|{}\n", f(&p["default"])?, f(&p["min"])?, f(&p["max"])?, f(&p["step"])?, p["unit"].as_str().unwrap_or(""))),
            "color" => {
                let c = p["default"].as_array()?;
                s.push_str(&format!("{name}|color|{},{},{}\n", f(c.first()?)?, f(c.get(1)?)?, f(c.get(2)?)?));
            }
            _ => return None,
        }
    }
    Some(s)
}

/// One entry as its generator manifest. `engine` is this engine's version (the workspace's).
pub fn manifest_of(key: &str, cat: &Value, a: &Value, blocks: &Value) -> Value {
    let g = &a["generator"];
    let registered = g.is_object();
    let status = a["status"].as_str().unwrap_or("todo");
    let (version, version_source) = match g["version"].as_str() {
        Some(v) => (v.to_string(), "catalogue"),
        None => (implied_version(status).to_string(), "status"),
    };
    let cpu = a["path"] == "cpu";
    let category = cat["id"].as_str().unwrap_or("");
    let asset = a["id"].as_str().unwrap_or("");
    let ref_class = a["ref_class"].as_str().or(cat["ref_class"].as_str());
    let kind = crate::commons::budget_kind(ref_class, category, asset);
    let description = g["description"]
        .as_str()
        .or(a["notes"].as_str())
        .or(a["realism"]["note"].as_str())
        .or(a["inspired_by"].as_str())
        .unwrap_or("")
        .to_string();
    let params = g["params"].as_array();
    let seed_default = if cpu { json!({ "param": "seed", "min": 0, "max": 9999, "whole": true, "deterministic": true, "how": "seeded hashes only: no rand crate, no clock (AGENTS.md)" }) } else { Value::Null };
    let outputs_default = if cpu { json!({ "geometry": "parts", "glb": a["cargo"].as_array().is_some_and(|c| c.iter().any(|x| x == "realism")) }) } else { json!({ "geometry": "module", "glb": false }) };
    let validation_default = json!({ "triangle_budget": crate::commons::triangle_budget(kind, crate::commons::KIND_BUDGETS_LIVE), "budget_kind": kind, "max_degenerate": MAX_DEGENERATE, "tolerance": TOLERANCE });
    let mut validation = or(&g["validation"], &validation_default).clone();
    if let Some(o) = validation.as_object_mut() {
        for (k, v) in validation_default.as_object().into_iter().flatten() {
            o.entry(k.clone()).or_insert_with(|| v.clone());
        }
    }
    json!({
        "format": GENERATOR_FORMAT,
        "id": key,
        "name": a["name"],
        "category": { "id": cat["id"], "name": cat["name"], "number": cat["number"], "ref_class": ref_class },
        "description": description,
        "version": version,
        "version_source": version_source,
        "registered": registered,
        "status": status,
        "feature": a["feature"],
        "param_prefix": a["param_prefix"],
        "path": a["path"],
        "styles": a["styles"],
        "source": {
            "reference": a["source"], "licence": a["licence"], "licence_known": a["licence_known"], "inspired_by": a["inspired_by"],
            "code": g["source"]["code"], "register": g["source"]["register"],
        },
        "params": params.map_or(Value::Null, |p| Value::Array(p.clone())),
        "schema": if params.is_some() { "snapshot" } else { "in-code" },
        "schema_sha256": params.and_then(|p| schema_lines(p)).map(|s| crate::commons::sha_hex(s.as_bytes())),
        "constraints": or(&g["constraints"], &json!([])),
        "seed": or(&g["seed"], &seed_default),
        "dependencies": {
            "blocks": block_links(blocks, key),
            "requires": or(&g["dependencies"]["requires"], &json!({})),
            "features": or(&a["cargo"], &json!([])),
            "wraps": a["wraps"],
        },
        "outputs": or(&g["outputs"], &outputs_default),
        "quality": or(&g["quality"], &default_quality()),
        "compat": or(&g["compat"], &json!({ "engine": ">=0.1.0", "api": API })),
        "validation": validation,
        "examples": or(&g["examples"], &json!([])),
        "performance": g["performance"],
    })
}

fn param_name_ok(n: &str) -> bool {
    let b = n.as_bytes();
    !b.is_empty() && b.len() <= 40 && b[0].is_ascii_lowercase() && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_')
}

/// A block id: a library key, `material:<id>` or `planned:<id>`.
pub fn block_id_ok(id: &str) -> bool {
    let rest = id.strip_prefix("material:").or(id.strip_prefix("planned:")).unwrap_or(id);
    crate::commons_stats::key_ok(rest) || (id.starts_with("material:") && !rest.is_empty() && rest.len() <= 80 && rest.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'_' || b == b'-'))
}

/// The problems in one parameter snapshot.
fn params_problems(params: &[Value], cpu: bool) -> Vec<String> {
    let mut p = Vec::new();
    let mut seen = BTreeSet::new();
    for (i, s) in params.iter().enumerate() {
        let name = s["name"].as_str().unwrap_or("");
        let at = format!("params[{i}] `{name}`");
        if !param_name_ok(name) {
            p.push(format!("{at}: a name is [a-z][a-z0-9_]*"));
        }
        if !seen.insert(name.to_string()) {
            p.push(format!("{at}: named twice"));
        }
        match s["type"].as_str() {
            Some("number") => {
                let g = |k: &str| s[k].as_f64().filter(|x| x.is_finite());
                match (g("default"), g("min"), g("max"), g("step")) {
                    (Some(d), Some(lo), Some(hi), Some(st)) => {
                        if !(lo <= d && d <= hi) {
                            p.push(format!("{at}: its default {d} is outside {lo}..{hi}"));
                        }
                        if st <= 0.0 {
                            p.push(format!("{at}: its step must be above 0"));
                        }
                        if s["whole"] == true && [d, lo, hi].iter().any(|x| x.fract() != 0.0) {
                            p.push(format!("{at}: a whole-number setting has whole default and limits"));
                        }
                    }
                    _ => p.push(format!("{at}: a number needs finite default, min, max and step")),
                }
                if !s["unit"].is_string() {
                    p.push(format!("{at}: unit must be text (\"\" for none)"));
                }
            }
            Some("color") => {
                if !s["default"].as_array().is_some_and(|c| c.len() == 3 && c.iter().all(|x| x.as_f64().is_some_and(|x| (0.0..=1.0).contains(&x)))) {
                    p.push(format!("{at}: a colour's default is three linear values 0..1"));
                }
            }
            _ => p.push(format!("{at}: type is number or color")),
        }
    }
    if cpu && params.first().and_then(|s| s["name"].as_str()) != Some("seed") {
        p.push("params: a CPU generator's first setting is the registry's seed".into());
    }
    p
}

/// The problems in an assembled manifest (empty: it meets `evani-generator/1`).
pub fn manifest_problems(m: &Value) -> Vec<String> {
    let mut p = Vec::new();
    let id = m["id"].as_str().unwrap_or("?");
    let mut no = |s: String| p.push(format!("{id}: {s}"));
    if m["format"] != GENERATOR_FORMAT {
        no(format!("format must be {GENERATOR_FORMAT}"));
    }
    if !m["id"].as_str().is_some_and(crate::commons_stats::key_ok) {
        no("id must be a library key".into());
    }
    if !m["name"].as_str().is_some_and(|n| !n.trim().is_empty()) || !m["category"]["id"].is_string() {
        no("name and category are needed".into());
    }
    if semver(m["version"].as_str().unwrap_or("")).is_none() {
        no(format!("version `{}` is not major.minor.patch", m["version"].as_str().unwrap_or("")));
    }
    if !m["source"]["reference"]["url"].as_str().is_some_and(|u| u.starts_with("http")) && !m["source"]["code"].is_array() {
        no("a source link (the catalogue's source.url or generator.source.code) is needed".into());
    }
    let cpu = m["path"] == "cpu";
    if !matches!(m["path"].as_str(), Some("cpu" | "gpu")) {
        no("path is cpu or gpu".into());
    }
    let params = m["params"].as_array();
    if let Some(ps) = params {
        for s in params_problems(ps, cpu) {
            no(s);
        }
    } else if m["registered"] == true {
        no("a registered generator carries its parameter snapshot (generator.params)".into());
    }
    let names: BTreeSet<&str> = params.map(|ps| ps.iter().filter_map(|s| s["name"].as_str()).collect()).unwrap_or_default();
    for (i, c) in m["constraints"].as_array().map(Vec::as_slice).unwrap_or(&[]).iter().enumerate() {
        match c["expr"].as_str().map(Constraint::parse) {
            Some(Ok(k)) => {
                for n in k.names() {
                    if params.is_some() && !names.contains(n.as_str()) {
                        no(format!("constraints[{i}]: `{n}` is no setting of this generator"));
                    }
                }
                if !c["why"].as_str().is_some_and(|w| !w.trim().is_empty()) {
                    no(format!("constraints[{i}]: say why"));
                }
            }
            Some(Err(e)) => no(format!("constraints[{i}]: {e}")),
            None => no(format!("constraints[{i}]: needs expr")),
        }
    }
    if let Some(ps) = params {
        let d = defaults(ps);
        for e in constraint_problems(&m["constraints"], &d) {
            no(format!("its defaults break a constraint: {e}"));
        }
    }
    let q = &m["quality"];
    let dens = |k: &str| q[k]["density"].as_f64();
    match (dens("low"), dens("medium"), dens("high")) {
        (Some(l), Some(md), Some(h)) if (0.1..=2.0).contains(&l) && l <= md && md <= h && h <= 2.0 => {}
        _ => no("quality: low, medium and high densities, 0.1..2 and rising".into()),
    }
    if let Some(o) = q.as_object()
        && let Some(k) = o.keys().find(|k| !matches!(k.as_str(), "low" | "medium" | "high" | "custom"))
    {
        no(format!("quality: `{k}` is no profile (low, medium, high, custom)"));
    }
    if m["compat"]["api"] != API {
        no(format!("compat.api must be {API} (the interface this engine implements)"));
    }
    if satisfies(Semver(0, 0, 0), m["compat"]["engine"].as_str().unwrap_or("")).is_err() {
        no("compat.engine must be a version range".into());
    }
    for (dep, req) in m["dependencies"]["requires"].as_object().into_iter().flatten() {
        if !block_id_ok(dep) {
            no(format!("dependencies.requires: `{dep}` is no block id"));
        }
        if !req.as_str().is_some_and(|r| satisfies(Semver(0, 0, 0), r).is_ok()) {
            no(format!("dependencies.requires.{dep}: not a version range"));
        }
    }
    if !matches!(m["outputs"]["geometry"].as_str(), Some("parts" | "mesh" | "module")) {
        no("outputs.geometry is parts, mesh or module".into());
    }
    let v = &m["validation"];
    if !v["triangle_budget"].as_u64().is_some_and(|b| b > 0) || !v["max_degenerate"].as_f64().is_some_and(|x| (0.0..=1.0).contains(&x)) {
        no("validation needs a triangle_budget above 0 and max_degenerate 0..1".into());
    }
    for (i, e) in m["examples"].as_array().map(Vec::as_slice).unwrap_or(&[]).iter().enumerate() {
        if !e["name"].is_string() || !e["quality"].as_str().is_some_and(|q| matches!(q, "low" | "medium" | "high" | "custom")) {
            no(format!("examples[{i}]: needs a name and a quality profile"));
        }
        if params.is_some() {
            let given = e["params"].as_object().cloned().unwrap_or_default();
            if let Err(es) = configure(m, &given) {
                no(format!("examples[{i}]: {}", es.join("; ")));
            }
        }
        for k in ["parts", "triangles", "vertices"] {
            if !e["expect"][k].is_u64() {
                no(format!("examples[{i}]: expect.{k} (a count) is needed"));
            }
        }
    }
    p
}

// ---------- configure ----------

/// `grove * leaves + 2 * branches <= 9`: on each side of one comparison, a sum of
/// products of settings and numbers.
#[derive(Debug, Clone, PartialEq)]
pub struct Constraint {
    left: Vec<Vec<Factor>>,
    op: &'static str,
    right: Vec<Vec<Factor>>,
}

#[derive(Debug, Clone, PartialEq)]
enum Factor {
    Num(f64),
    Param(String),
}

impl Constraint {
    pub fn parse(s: &str) -> Result<Constraint, String> {
        let op = ["<=", ">=", "==", "!=", "<", ">"].into_iter().find(|op| s.contains(op)).ok_or_else(|| format!("`{s}`: no comparison (<, <=, >, >=, ==, !=)"))?;
        let (l, r) = s.split_once(op).ok_or_else(|| format!("`{s}`: no comparison"))?;
        let side = |t: &str| -> Result<Vec<Vec<Factor>>, String> {
            t.split('+')
                .map(|term| {
                    term.split('*')
                        .map(|f| {
                            let f = f.trim();
                            if let Ok(x) = f.parse::<f64>() {
                                Ok(Factor::Num(x))
                            } else if param_name_ok(f) {
                                Ok(Factor::Param(f.to_string()))
                            } else {
                                Err(format!("`{s}`: `{f}` is neither a number nor a setting name"))
                            }
                        })
                        .collect()
                })
                .collect()
        };
        Ok(Constraint { left: side(l)?, op, right: side(r)? })
    }

    pub fn names(&self) -> Vec<String> {
        self.left.iter().chain(&self.right).flatten().filter_map(|f| if let Factor::Param(n) = f { Some(n.clone()) } else { None }).collect()
    }

    /// Whether `values` meet it (None: a setting it names has no number).
    pub fn holds(&self, values: &Map<String, Value>) -> Option<bool> {
        let side = |terms: &[Vec<Factor>]| -> Option<f64> {
            terms.iter().try_fold(0.0, |sum, fs| {
                let t = fs.iter().try_fold(1.0, |acc, f| match f {
                    Factor::Num(x) => Some(acc * x),
                    Factor::Param(n) => values.get(n)?.as_f64().map(|x| acc * x),
                })?;
                Some(sum + t)
            })
        };
        let (a, b) = (side(&self.left)?, side(&self.right)?);
        Some(match self.op {
            "<=" => a <= b,
            ">=" => a >= b,
            "==" => (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0),
            "!=" => (a - b).abs() > 1e-9 * a.abs().max(b.abs()).max(1.0),
            "<" => a < b,
            _ => a > b,
        })
    }
}

/// Every snapshot setting at its default.
pub fn defaults(params: &[Value]) -> Map<String, Value> {
    params.iter().filter_map(|p| Some((p["name"].as_str()?.to_string(), p["default"].clone()))).collect()
}

fn constraint_problems(constraints: &Value, values: &Map<String, Value>) -> Vec<String> {
    let mut out = Vec::new();
    for c in constraints.as_array().map(Vec::as_slice).unwrap_or(&[]) {
        let Some(Ok(k)) = c["expr"].as_str().map(Constraint::parse) else { continue };
        if k.holds(values) == Some(false) {
            out.push(format!("{} ({})", c["expr"].as_str().unwrap_or(""), c["why"].as_str().unwrap_or("")));
        }
    }
    out
}

/// Settings `given` over the snapshot's defaults, checked as the generator
/// interface checks them (an unknown name, a wrong type, a value that isn't
/// finite, one outside its limits, a fraction for a whole-number setting, a
/// colour channel outside 0..1) and against the manifest's constraints. Ok: every
/// setting's value.
pub fn configure(m: &Value, given: &Map<String, Value>) -> Result<Map<String, Value>, Vec<String>> {
    let Some(params) = m["params"].as_array() else {
        return Err(vec![format!(
            "{}: its schema is in code only (no generator.params snapshot): read it with `cargo xtask commons registry discover --asset {} --live`",
            m["id"].as_str().unwrap_or("?"),
            m["id"].as_str().unwrap_or("?")
        )]);
    };
    let mut v = defaults(params);
    let mut bad = Vec::new();
    for (k, x) in given {
        let Some(s) = params.iter().find(|p| p["name"] == *k.as_str()) else {
            bad.push(format!("{k}: no such setting"));
            continue;
        };
        match (s["type"].as_str(), x) {
            (Some("number"), Value::Number(n)) => {
                let n = n.as_f64().unwrap_or(f64::NAN);
                let (lo, hi) = (s["min"].as_f64().unwrap_or(f64::NAN), s["max"].as_f64().unwrap_or(f64::NAN));
                // The code holds limits as f32: compare there, so a limit itself is always in.
                let (nf, lof, hif) = (n as f32, lo as f32, hi as f32);
                if !n.is_finite() {
                    bad.push(format!("{k}: not a finite number"));
                } else if nf < lof || nf > hif {
                    bad.push(format!("{k}: {n} is outside its limits {lo}..{hi}"));
                } else if s["whole"] == true && n.fract() != 0.0 {
                    bad.push(format!("{k}: {n}: a whole number is needed"));
                } else {
                    v.insert(k.clone(), x.clone());
                }
            }
            (Some("color"), Value::Array(c)) if c.len() == 3 => {
                if c.iter().all(|x| x.as_f64().is_some_and(|x| (0.0..=1.0).contains(&x))) {
                    v.insert(k.clone(), x.clone());
                } else {
                    bad.push(format!("{k}: each colour channel is a linear value 0..1"));
                }
            }
            (Some("number"), _) => bad.push(format!("{k}: a number is needed")),
            _ => bad.push(format!("{k}: a colour [r, g, b] is needed")),
        }
    }
    if bad.is_empty() {
        bad.extend(constraint_problems(&m["constraints"], &v).into_iter().map(|e| format!("breaks a constraint: {e}")));
    }
    if bad.is_empty() { Ok(v) } else { Err(bad) }
}

// ---------- composition ----------

/// One node of the dependency graph.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// A library generator's version (materials and mixes carry none).
    pub version: Option<Semver>,
    pub compat_engine: Option<String>,
    pub api: Option<String>,
    /// `(dependency, version range)`: every building-block link (range `*`) and
    /// every `generator.dependencies.requires` range.
    pub needs: Vec<(String, String)>,
}

/// The dependency graph of the whole catalogue: every library generator, and
/// every material and mix a link names.
pub fn graph(lib: &Value, blocks: &Value) -> BTreeMap<String, Node> {
    let mut g: BTreeMap<String, Node> = BTreeMap::new();
    for (key, cat, a) in entries(lib) {
        let m = manifest_of(&key, cat, a, blocks);
        let mut needs: Vec<(String, String)> = block_links(blocks, &key).iter().filter_map(|l| l["id"].as_str().map(|i| (i.to_string(), "*".to_string()))).collect();
        for (d, r) in m["dependencies"]["requires"].as_object().into_iter().flatten() {
            needs.retain(|(x, _)| x != d);
            needs.push((d.clone(), r.as_str().unwrap_or("*").to_string()));
        }
        g.insert(key, Node { version: m["version"].as_str().and_then(semver), compat_engine: m["compat"]["engine"].as_str().map(str::to_string), api: m["compat"]["api"].as_str().map(str::to_string), needs });
    }
    // Links of mixes (planned:<id>) and any block blocks.json lists that the library doesn't.
    for (key, links) in blocks["needs"].as_object().into_iter().flatten() {
        let node = g.entry(key.clone()).or_insert(Node { version: None, compat_engine: None, api: None, needs: Vec::new() });
        if node.needs.is_empty() {
            node.needs = links.as_array().map(Vec::as_slice).unwrap_or(&[]).iter().filter_map(|l| l["block"].as_str().map(|i| (i.to_string(), "*".to_string()))).collect();
        }
    }
    let named: Vec<String> = g.values().flat_map(|n| n.needs.iter().map(|(d, _)| d.clone())).collect();
    for d in named {
        g.entry(d).or_insert(Node { version: None, compat_engine: None, api: None, needs: Vec::new() });
    }
    g
}

/// The first dependency cycle, as the path that closes on itself; None for a DAG.
pub fn cycle(g: &BTreeMap<String, Node>) -> Option<Vec<String>> {
    // 0 unseen, 1 on the path, 2 done.
    fn walk(g: &BTreeMap<String, Node>, n: &str, mark: &mut BTreeMap<String, u8>, path: &mut Vec<String>) -> Option<Vec<String>> {
        match mark.get(n) {
            Some(2) => return None,
            Some(1) => {
                let at = path.iter().position(|p| p == n).unwrap_or(0);
                let mut c = path[at..].to_vec();
                c.push(n.to_string());
                return Some(c);
            }
            _ => {}
        }
        mark.insert(n.to_string(), 1);
        path.push(n.to_string());
        for (d, _) in g.get(n).map(|x| x.needs.as_slice()).unwrap_or(&[]) {
            if let Some(c) = walk(g, d, mark, path) {
                return Some(c);
            }
        }
        path.pop();
        mark.insert(n.to_string(), 2);
        None
    }
    let mut mark = BTreeMap::new();
    for n in g.keys() {
        if let Some(c) = walk(g, n, &mut mark, &mut Vec::new()) {
            return Some(c);
        }
    }
    None
}

/// Every version or compatibility conflict among `ids` (all when None) against
/// engine version `engine`: a range its dependency's version doesn't meet, a
/// range on a block with no version, two dependants' ranges no one version can
/// meet, an engine range this engine doesn't meet, another generator interface.
pub fn conflicts(g: &BTreeMap<String, Node>, ids: Option<&BTreeSet<String>>, engine: Semver) -> Vec<String> {
    let mut out = Vec::new();
    let mut ranges: BTreeMap<&str, Vec<(&str, &str)>> = BTreeMap::new();
    for (id, n) in g.iter().filter(|(id, _)| ids.is_none_or(|s| s.contains(*id))) {
        if let Some(e) = &n.compat_engine
            && satisfies(engine, e) != Ok(true)
        {
            out.push(format!("{id} needs engine {e}; this engine is {engine}"));
        }
        if let Some(a) = n.api.as_deref().filter(|a| *a != API) {
            out.push(format!("{id} is written for generator interface {a}; this engine implements {API}"));
        }
        for (d, r) in &n.needs {
            ranges.entry(d.as_str()).or_default().push((id.as_str(), r.as_str()));
            if r == "*" {
                continue;
            }
            match g.get(d).and_then(|x| x.version) {
                None => out.push(format!("{id} needs {d} {r}, but {d} has no version")),
                Some(v) => match satisfies(v, r) {
                    Ok(true) => {}
                    Ok(false) => out.push(format!("{id} needs {d} {r}, but {d} is {v}")),
                    Err(e) => out.push(format!("{id}: {e}")),
                },
            }
        }
    }
    // Two dependants whose ranges share no version (checked on the majors and minors around both).
    for (d, rs) in &ranges {
        let ranged: Vec<&(&str, &str)> = rs.iter().filter(|(_, r)| *r != "*").collect();
        for (i, (a, ra)) in ranged.iter().enumerate() {
            for (b, rb) in ranged.iter().skip(i + 1) {
                if !some_version_meets_both(ra, rb) {
                    out.push(format!("{a} needs {d} {ra} and {b} needs {d} {rb}: no version of {d} meets both"));
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

fn some_version_meets_both(a: &str, b: &str) -> bool {
    let mut probes: Vec<Semver> = Vec::new();
    for r in [a, b] {
        for part in r.split(',') {
            let t = part.trim().trim_start_matches(['^', '~', '>', '<', '=']).trim();
            if let Some(v) = semver(t) {
                probes.extend([v, Semver(v.0, v.1, v.2 + 1), Semver(v.0, v.1 + 1, 0), Semver(v.0 + 1, 0, 0)]);
                if v.2 > 0 {
                    probes.push(Semver(v.0, v.1, v.2 - 1));
                }
            }
        }
    }
    probes.iter().any(|v| satisfies(*v, a) == Ok(true) && satisfies(*v, b) == Ok(true))
}

/// An item and everything under it, dependencies first (a build order); Err on a cycle.
pub fn closure(g: &BTreeMap<String, Node>, root: &str) -> Result<Vec<String>, Vec<String>> {
    fn walk(g: &BTreeMap<String, Node>, n: &str, seen: &mut BTreeSet<String>, on: &mut Vec<String>, out: &mut Vec<String>) -> Result<(), Vec<String>> {
        if let Some(at) = on.iter().position(|x| x == n) {
            let mut c = on[at..].to_vec();
            c.push(n.to_string());
            return Err(c);
        }
        if !seen.insert(n.to_string()) {
            return Ok(());
        }
        on.push(n.to_string());
        for (d, _) in g.get(n).map(|x| x.needs.as_slice()).unwrap_or(&[]) {
            walk(g, d, seen, on, out)?;
        }
        on.pop();
        out.push(n.to_string());
        Ok(())
    }
    if !g.contains_key(root) {
        return Err(vec![format!("`{root}` is not in the catalogue")]);
    }
    let mut out = Vec::new();
    walk(g, root, &mut BTreeSet::new(), &mut Vec::new(), &mut out)?;
    Ok(out)
}

// ---------- the version lifecycle ----------

fn state_of(v: &Value) -> &str {
    v["state"].as_str().unwrap_or("draft")
}

/// A version id: 12 lowercase hex (a package's hash12) or a plain draft name.
pub fn version_id_ok(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.') && !id.starts_with(['-', '.'])
}

/// An item key: `<library key>@<style>`.
pub fn item_ok(item: &str) -> bool {
    item.split_once('@').is_some_and(|(k, s)| crate::commons_stats::key_ok(k) && !s.is_empty() && s.len() <= 40 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'))
}

/// The item's record in a commons.json value, made when missing.
fn item_mut<'a>(store: &'a mut Value, item: &str) -> Result<&'a mut Map<String, Value>, String> {
    if !item_ok(item) {
        return Err(format!("`{item}` is not an item (<library key>@<style>)"));
    }
    let root = store.as_object_mut().ok_or("commons.json is not an object")?;
    let versions = root.entry("versions").or_insert_with(|| json!({})).as_object_mut().ok_or("commons.json `versions` is not an object")?;
    versions.entry(item).or_insert_with(|| json!({ "current": null, "history": [] })).as_object_mut().ok_or_else(|| format!("versions.{item} is not an object"))
}

fn history_mut(rec: &mut Map<String, Value>) -> Result<&mut Vec<Value>, String> {
    rec.entry("history").or_insert_with(|| json!([])).as_array_mut().ok_or_else(|| "history is not a list".to_string())
}

/// The item's record (read only).
pub fn item_record<'a>(store: &'a Value, item: &str) -> Option<&'a Value> {
    store["versions"].get(item)
}

/// One version of an item.
pub fn version<'a>(store: &'a Value, item: &str, id: &str) -> Option<&'a Value> {
    item_record(store, item)?["history"].as_array()?.iter().find(|v| v["id"] == id)
}

/// The item's current (published, in use) version id.
pub fn current(store: &Value, item: &str) -> Option<String> {
    item_record(store, item)?["current"].as_str().map(str::to_string)
}

/// Who and when, for a transition.
#[derive(Debug, Clone)]
pub struct Act<'a> {
    pub at: &'a str,
    pub by: &'a str,
    pub why: &'a str,
}

fn transition(v: &mut Value, to: &str, act: &Act) {
    v["state"] = json!(to);
    let t = json!({ "to": to, "at": act.at, "by": act.by, "why": act.why });
    match v["transitions"].as_array_mut() {
        Some(a) => a.push(t),
        None => v["transitions"] = json!([t]),
    }
}

/// What a new version records about itself.
#[derive(Debug, Clone, Default)]
pub struct NewVersion {
    pub id: String,
    pub parent: Option<String>,
    pub generator_version: String,
    pub content_hash: Option<String>,
    pub engine_commit: Option<String>,
    pub schema_sha256: Option<String>,
}

/// Add a version as a draft (or straight as a candidate when it is a package:
/// it has a content hash). Its parent must be a version of the same item; a
/// new version never touches any other version or the current pointer.
pub fn add(store: &mut Value, item: &str, nv: &NewVersion, act: &Act) -> Result<(), String> {
    if !version_id_ok(&nv.id) {
        return Err(format!("`{}` is not a version id", nv.id));
    }
    if semver(&nv.generator_version).is_none() {
        return Err(format!("generator version `{}` is not major.minor.patch", nv.generator_version));
    }
    let rec = item_mut(store, item)?;
    let h = history_mut(rec)?;
    if h.iter().any(|v| v["id"] == nv.id.as_str()) {
        return Err(format!("{item} already has a version {}", nv.id));
    }
    if let Some(p) = &nv.parent
        && !h.iter().any(|v| v["id"] == p.as_str())
    {
        return Err(format!("{item}: its parent {p} is no version of this item"));
    }
    let mut v = json!({
        "id": nv.id, "parent": nv.parent, "state": "draft", "generator_version": nv.generator_version,
        "content_hash": nv.content_hash, "engine_commit": nv.engine_commit, "schema_sha256": nv.schema_sha256,
        "checks": [], "visual": [], "provenance": null, "transitions": [],
    });
    transition(&mut v, "draft", act);
    if nv.content_hash.is_some() {
        transition(&mut v, "candidate", &Act { why: "packed: a content hash", ..act.clone() });
    }
    h.push(v);
    Ok(())
}

/// Move a version on by an explicit step: draft to candidate (it needs a content
/// hash), candidate to validated (its latest check passed), validated to published
/// (it becomes the current version; it must be built on the current one, so a stale
/// version never replaces a newer good one), or any version that is not the current
/// one to deprecated. A published version leaves the current pointer only by
/// [`rollback`] or by a newer validated version's publish.
pub fn promote(store: &mut Value, item: &str, id: &str, to: &str, act: &Act) -> Result<(), String> {
    if !STATES.contains(&to) {
        return Err(format!("`{to}` is no state ({})", STATES.join(", ")));
    }
    let rec = item_mut(store, item)?;
    let cur = rec.get("current").and_then(Value::as_str).map(str::to_string);
    let h = history_mut(rec)?;
    let v = h.iter_mut().find(|v| v["id"] == id).ok_or_else(|| format!("{item} has no version {id}"))?;
    let from = state_of(v).to_string();
    let last_check_passed = v["checks"].as_array().and_then(|c| c.last()).is_some_and(|c| c["passed"] == true);
    match (from.as_str(), to) {
        ("draft", "candidate") if v["content_hash"].is_string() => transition(v, to, act),
        ("draft", "candidate") => return Err(format!("{item} {id}: a candidate is a packed version (it has no content hash)")),
        ("candidate", "validated") if last_check_passed => transition(v, to, act),
        ("candidate", "validated") => return Err(format!("{item} {id}: its latest objective check did not pass (or there is none): it stays a candidate")),
        ("validated", "published") => {
            let parent = v["parent"].as_str().map(str::to_string);
            if cur.is_some() && parent != cur {
                return Err(format!(
                    "{item} {id}: it was built on {}, but {} is the current version: a version only replaces the one it was built on (build it again on the current one)",
                    parent.as_deref().unwrap_or("nothing"),
                    cur.as_deref().unwrap_or("none")
                ));
            }
            transition(v, to, act);
            rec.insert("current".into(), json!(id));
        }
        (f, "deprecated") if f != "deprecated" => {
            if cur.as_deref() == Some(id) {
                return Err(format!("{item} {id} is the current version: roll it back first (commons registry version rollback)"));
            }
            transition(v, to, act);
        }
        (f, t) if f == t => return Err(format!("{item} {id} is already {t}")),
        (f, t) => return Err(format!("{item} {id}: {f} can't become {t} (draft → candidate → validated → published; any but the current → deprecated)")),
    }
    Ok(())
}

/// A check record linked to a version: `{ file, sha256, passed, at, kind }`.
#[derive(Debug, Clone)]
pub struct RecordRef {
    pub file: String,
    pub sha256: String,
    pub passed: bool,
    pub at: String,
}

/// Link an objective check to a version. A passing check takes a candidate to
/// validated. A failing one keeps a candidate a candidate and takes a validated
/// version back to candidate; it never changes a published version's state or the
/// current pointer (it is flagged for the owner, `recheck_failed`).
pub fn record_check(store: &mut Value, item: &str, id: &str, r: &RecordRef, act: &Act) -> Result<String, String> {
    let rec = item_mut(store, item)?;
    let h = history_mut(rec)?;
    let v = h.iter_mut().find(|v| v["id"] == id).ok_or_else(|| format!("{item} has no version {id}"))?;
    let link = json!({ "file": r.file, "sha256": r.sha256, "passed": r.passed, "at": r.at });
    match v["checks"].as_array_mut() {
        Some(a) => a.push(link),
        None => v["checks"] = json!([link]),
    }
    let state = state_of(v).to_string();
    let now = match (state.as_str(), r.passed) {
        ("candidate", true) => {
            transition(v, "validated", act);
            "validated"
        }
        ("validated", false) => {
            transition(v, "candidate", &Act { why: "its latest objective check failed", ..act.clone() });
            "candidate"
        }
        ("published", false) => {
            v["recheck_failed"] = json!(r.at);
            "published"
        }
        ("published", true) => {
            if let Some(o) = v.as_object_mut() {
                o.remove("recheck_failed");
            }
            "published"
        }
        (s, _) => match s {
            "draft" => "draft",
            "deprecated" => "deprecated",
            _ => "candidate",
        },
    };
    Ok(now.to_string())
}

/// Link a visual evaluation (fixed views, render settings, AI scores) to a
/// version. It never changes a state: an AI score is an estimate, not proof.
pub fn record_visual(store: &mut Value, item: &str, id: &str, file: &str, sha256: &str) -> Result<(), String> {
    let rec = item_mut(store, item)?;
    let h = history_mut(rec)?;
    let v = h.iter_mut().find(|v| v["id"] == id).ok_or_else(|| format!("{item} has no version {id}"))?;
    let link = json!({ "file": file, "sha256": sha256 });
    match v["visual"].as_array_mut() {
        Some(a) => a.push(link),
        None => v["visual"] = json!([link]),
    }
    Ok(())
}

/// Link a provenance record to a version (one per version; a later one replaces the link).
pub fn record_provenance(store: &mut Value, item: &str, id: &str, file: &str, sha256: &str) -> Result<(), String> {
    let rec = item_mut(store, item)?;
    let h = history_mut(rec)?;
    let v = h.iter_mut().find(|v| v["id"] == id).ok_or_else(|| format!("{item} has no version {id}"))?;
    v["provenance"] = json!({ "file": file, "sha256": sha256 });
    Ok(())
}

/// Roll the item back: the current version becomes deprecated and the current
/// pointer moves to its nearest published ancestor (its parent, else the parent's
/// parent...). Ok((from, to)); `to` is None when the current version has no
/// published ancestor and `to_engine` allows going back to the engine's own code
/// (the item then has no current version).
pub fn rollback(store: &mut Value, item: &str, act: &Act, to_engine: bool) -> Result<(String, Option<String>), String> {
    let rec = item_mut(store, item)?;
    let cur = rec.get("current").and_then(Value::as_str).map(str::to_string).ok_or_else(|| format!("{item} has no current version to roll back"))?;
    let h = history_mut(rec)?;
    let by_id: BTreeMap<String, (Option<String>, String)> = h.iter().filter_map(|v| Some((v["id"].as_str()?.to_string(), (v["parent"].as_str().map(str::to_string), state_of(v).to_string())))).collect();
    let mut at = by_id.get(&cur).and_then(|(p, _)| p.clone());
    let mut target = None;
    let mut guard = 0;
    while let Some(p) = at {
        guard += 1;
        if guard > by_id.len() {
            return Err(format!("{item}: its lineage loops"));
        }
        match by_id.get(&p) {
            Some((_, s)) if s == "published" => {
                target = Some(p);
                break;
            }
            Some((pp, _)) => at = pp.clone(),
            None => break,
        }
    }
    if target.is_none() && !to_engine {
        return Err(format!("{item}: {cur} has no earlier published version to roll back to (back to the engine's own code: --to-engine)"));
    }
    if let Some(v) = h.iter_mut().find(|v| v["id"] == cur.as_str()) {
        transition(v, "deprecated", &Act { why: if act.why.is_empty() { "rolled back" } else { act.why }, ..act.clone() });
    }
    rec.insert("current".into(), json!(target));
    Ok((cur, target))
}

/// What an import (an adoption of a version Evani.app published with the owner's
/// approval) records: the version as published and current, its parent the version
/// it improves (`based_on`) when this item has it, else the version that was current.
pub struct Imported<'a> {
    pub item: &'a str,
    pub id: &'a str,
    pub based_on: Option<&'a str>,
    pub generator_version: &'a str,
    pub content_hash: &'a str,
    pub engine_commit: Option<&'a str>,
    /// The `adopted` record it wrote (kept so a rollback can put the earlier one back).
    pub adopted: Value,
    /// Each file it wrote: `{ path, before_sha256 | null, after_sha256 | null }`.
    pub files: Vec<Value>,
}

pub fn record_import(store: &mut Value, im: &Imported, act: &Act) -> Result<(), String> {
    let rec = item_mut(store, im.item)?;
    let cur = rec.get("current").and_then(Value::as_str).map(str::to_string);
    let h = history_mut(rec)?;
    let known = |x: &str| h.iter().any(|v| v["id"] == x);
    let parent = match im.based_on.filter(|b| known(b)) {
        Some(b) => Some(b.to_string()),
        None => cur.clone().filter(|c| c != im.id),
    };
    match h.iter_mut().find(|v| v["id"] == im.id) {
        Some(v) => {
            v["adopted"] = im.adopted.clone();
            v["files"] = json!(im.files);
            if state_of(v) != "published" {
                transition(v, "published", act);
            }
        }
        None => {
            let mut v = json!({
                "id": im.id, "parent": parent, "state": "published", "generator_version": im.generator_version,
                "content_hash": im.content_hash, "engine_commit": im.engine_commit, "schema_sha256": null,
                "checks": [], "visual": [], "provenance": null, "transitions": [], "via": "commons import",
                "adopted": im.adopted, "files": im.files,
            });
            transition(&mut v, "published", act);
            h.push(v);
        }
    }
    rec.insert("current".into(), json!(im.id));
    Ok(())
}

// ---------- records ----------

/// A model identity as Evani.App recorded it (the tab's `round.reviewerRec` /
/// `authorRec`, or Evani.App's own helper record): `{ src: "tab" | "evani-app",
/// thread, spec?, model }`. A bare name someone typed is refused: tonight's
/// reviewers typed another model than the one that ran.
pub fn model_record_problem(r: &Value) -> Option<String> {
    if r.is_string() {
        return Some("a model is recorded from Evani.App's own record of the helper (src, thread, model), never a typed name".into());
    }
    if !matches!(r["src"].as_str(), Some("tab" | "evani-app")) {
        return Some("the record's src must be tab or evani-app (whose record of the helper it is)".into());
    }
    if !r["thread"].as_str().is_some_and(|t| !t.trim().is_empty()) {
        return Some("the record names no helper thread, so the model can't be confirmed from its session".into());
    }
    if !r["model"].as_str().is_some_and(|m| !m.trim().is_empty()) {
        return Some("the record has no model".into());
    }
    None
}

/// A provenance record (`evani-provenance/1`), or why not. `typed_reviewer` is a
/// model name a package or a helper typed (`score.reviewer_model`): kept as a
/// note, and flagged when it differs from Evani.App's record.
pub struct Provenance<'a> {
    pub item: &'a str,
    pub id: &'a str,
    pub task: &'a str,
    pub params: &'a Value,
    pub seed: Option<u64>,
    /// The SHA-256 of the validation record of the run it describes.
    pub run_sha256: Option<&'a str>,
    pub reviewer: &'a Value,
    pub author: Option<&'a Value>,
    pub typed_reviewer: Option<&'a str>,
    pub at: &'a str,
}

pub fn provenance(p: &Provenance) -> Result<Value, String> {
    let Provenance { item, id, task, params, seed, run_sha256, reviewer, author, typed_reviewer, at } = *p;
    if let Some(p) = model_record_problem(reviewer) {
        return Err(format!("reviewer: {p}"));
    }
    if let Some(a) = author
        && let Some(p) = model_record_problem(a)
    {
        return Err(format!("author: {p}"));
    }
    let recorded = reviewer["model"].as_str().unwrap_or("");
    let mismatch = typed_reviewer.filter(|t| !t.trim().is_empty() && t.trim() != recorded).map(|t| format!("the typed reviewer model `{t}` differs from Evani.App's record `{recorded}`: the record is kept"));
    Ok(json!({
        "format": PROVENANCE_FORMAT, "item": item, "version": id, "task": task, "params": params, "seed": seed,
        "execution": { "validation_sha256": run_sha256 },
        "models": { "reviewer": reviewer, "author": author.cloned().unwrap_or(json!({ "src": "none", "model": "unknown" })) },
        "typed_reviewer_model": typed_reviewer, "mismatch": mismatch, "at": at,
    }))
}

/// The problems in a visual evaluation record (`evani-visual-eval/1`): fixed camera
/// views with their lighting, picture and render settings, the params and seed, and
/// any AI scores, each with its scorer recorded as Evani.App recorded it.
pub fn visual_problems(v: &Value) -> Vec<String> {
    let mut p = Vec::new();
    if v["format"] != VISUAL_FORMAT {
        p.push(format!("format must be {VISUAL_FORMAT}"));
    }
    let views = v["views"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    if views.is_empty() {
        p.push("views: at least one fixed view".into());
    }
    for (i, w) in views.iter().enumerate() {
        if !w["camera"].is_object() || !w["lighting"].is_object() {
            p.push(format!("views[{i}]: camera and lighting are recorded"));
        }
        if !w["picture"]["sha256"].as_str().is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())) {
            p.push(format!("views[{i}]: picture.sha256 (64 hex) links its picture"));
        }
    }
    if !v["render_settings"].is_object() || !v["params"].is_object() || !v["seed"].is_u64() {
        p.push("render_settings, params and seed are recorded".into());
    }
    for (i, s) in v["scores"].as_array().map(Vec::as_slice).unwrap_or(&[]).iter().enumerate() {
        if let Some(e) = model_record_problem(&s["scorer"]) {
            p.push(format!("scores[{i}].scorer: {e}"));
        }
        if !s["score"].is_number() {
            p.push(format!("scores[{i}]: a score"));
        }
    }
    if v["validates"] == true || v["passed"].is_boolean() {
        p.push("a visual evaluation is an estimate: it carries no passed/validates verdict (objective checks are kept apart)".into());
    }
    p
}

/// The objective validation record of one run (`evani-validation/1`) from the
/// library's `evani-registry-run` line, the manifest's limits and how it was built.
pub fn validation_record(item: &str, id: &str, m: &Value, run: &Value, compile: &Value, quality: &str, at: &str) -> Value {
    let o = &run["objective"];
    let budget = m["validation"]["triangle_budget"].as_u64();
    let max_deg = m["validation"]["max_degenerate"].as_f64().unwrap_or(MAX_DEGENERATE);
    let tris = o["triangles"].as_u64().unwrap_or(0);
    let module = o["module"] == true;
    let count = |k: &str| o[k].as_u64().unwrap_or(0);
    let deg_ok = module || count("degenerate") as f64 <= max_deg * tris as f64;
    let checks = json!({
        "compile": compile,
        "schema": { "passed": run["configured"] == true, "problems": run["problems"] },
        "topology": { "passed": module || (tris > 0 && count("bad_indices") == 0 && count("non_finite") == 0), "bad_indices": o["bad_indices"], "non_finite": o["non_finite"] },
        "degenerate_triangles": { "passed": deg_ok, "count": o["degenerate"], "limit_fraction": max_deg },
        "normals": { "passed": count("bad_normals") == 0, "off_unit": o["bad_normals"] },
        "uvs": { "passed": count("uv_mismatched_parts") == 0 && count("uv_non_finite") == 0, "mismatched_parts": o["uv_mismatched_parts"], "non_finite": o["uv_non_finite"] },
        "ground": { "passed": o["below_ground"] != true },
        "triangle_budget": { "passed": budget.is_none_or(|b| tris <= b), "triangles": tris, "budget": budget, "kind": m["validation"]["budget_kind"] },
        "rendering": { "passed": o["glb_ok"] != false, "path": m["path"], "surfaced_parts": o["surfaced_parts"], "glb": o["glb_ok"], "api": run["api"] },
        "determinism": { "passed": run["reproduced"] == true && run["repeats"].as_u64().unwrap_or(1) >= 2, "repeats": run["repeats"], "tolerance": run["tolerance"], "differences": run["differences"] },
    });
    let failed: Vec<String> = checks.as_object().into_iter().flatten().filter(|(_, c)| c["passed"] != true).map(|(k, _)| k.clone()).collect();
    json!({
        "format": VALIDATION_FORMAT, "item": item, "version": id, "generator": m["id"], "generator_version": m["version"], "schema_sha256": m["schema_sha256"],
        "at": at, "run": { "values": run["values"], "seed": run["seed"], "style": run["style"], "fallback": run["fallback"], "quality": quality, "density": run["density"] },
        "checks": checks,
        "measures": { "generation_ms": run["generation_ms"], "triangles": tris, "vertices": o["vertices"], "parts": o["parts"], "peak_memory": { "kind": "output-mesh-estimate", "bytes": o["mesh_bytes"], "note": "the generated meshes' bytes; the process peak is the sandbox runner's (docs/COMMONS_REGISTRY.md, security)" } },
        "fingerprint": run["fingerprint"],
        "passed": failed.is_empty(), "failed": failed,
    })
}

/// Where fingerprint `got` (an `evani-registry-run` line's) differs from `want`
/// beyond the documented tolerance (evani-procedural `Tolerance::STRUCTURAL`): the
/// part count and every part's triangle, vertex and uv counts, material and surface
/// exactly; bounds and centroid within 0.01% of the bounding diagonal; areas within 0.01%.
pub fn fingerprint_differences(want: &Value, got: &Value) -> Vec<String> {
    const LENGTH: f64 = 1e-4;
    const AREA: f64 = 1e-4;
    let mut d = Vec::new();
    let f = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
    let b3 = |v: &Value| -> Option<[[f64; 3]; 2]> {
        let lo = v.get(0)?.as_array()?;
        let hi = v.get(1)?.as_array()?;
        Some([[f(&lo[0]), f(&lo[1]), f(&lo[2])], [f(&hi[0]), f(&hi[1]), f(&hi[2])]])
    };
    let diag = b3(&want["bounds"]).map_or(1.0, |[lo, hi]| ((hi[0] - lo[0]).powi(2) + (hi[1] - lo[1]).powi(2) + (hi[2] - lo[2]).powi(2)).sqrt().max(1e-6));
    let area_ok = |a: f64, b: f64| (a - b).abs() <= AREA * a.abs().max(1e-9);
    let box_ok = |a: &Value, b: &Value| match (b3(a), b3(b)) {
        (Some(x), Some(y)) => (0..2).all(|i| (0..3).all(|k| (x[i][k] - y[i][k]).abs() <= LENGTH * diag)),
        (None, None) => true,
        _ => false,
    };
    if want["module"] != got["module"] {
        d.push("drawn by a module only once".into());
    }
    let (wp, gp) = (want["parts"].as_array().map(Vec::as_slice).unwrap_or(&[]), got["parts"].as_array().map(Vec::as_slice).unwrap_or(&[]));
    if wp.len() != gp.len() {
        d.push(format!("{} parts then {}", wp.len(), gp.len()));
        return d;
    }
    for (i, (a, b)) in wp.iter().zip(gp).enumerate() {
        for k in ["triangles", "vertices", "uvs", "material", "surfaced"] {
            if a[k] != b[k] {
                d.push(format!("part {i}: {k} {} then {}", a[k], b[k]));
            }
        }
        if !area_ok(f(&a["area"]), f(&b["area"])) {
            d.push(format!("part {i}: area {} then {}", a["area"], b["area"]));
        }
        if !box_ok(&a["bounds"], &b["bounds"]) {
            d.push(format!("part {i}: bounds {} then {}", a["bounds"], b["bounds"]));
        }
    }
    if !area_ok(f(&want["area"]), f(&got["area"])) {
        d.push(format!("area {} then {}", want["area"], got["area"]));
    }
    let (wc, gc) = (want["centroid"].as_array().map(Vec::as_slice).unwrap_or(&[]), got["centroid"].as_array().map(Vec::as_slice).unwrap_or(&[]));
    if wc.len() != 3 || gc.len() != 3 || (0..3).any(|k| (f(&wc[k]) - f(&gc[k])).abs() > LENGTH * diag) {
        d.push(format!("centroid {} then {}", want["centroid"], got["centroid"]));
    }
    if !box_ok(&want["bounds"], &got["bounds"]) {
        d.push(format!("bounds {} then {}", want["bounds"], got["bounds"]));
    }
    d
}

#[cfg(test)]
#[path = "commons_registry_tests.rs"]
mod tests;
