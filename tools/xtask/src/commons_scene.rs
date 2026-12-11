//! Community scenes (`evani-scene/1`; docs/SCENES.md "Community scenes"):
//! the owner's own scene, described in words in Evani.commons' "Build your
//! own scene" window, written by its AI helper as a definition file, and
//! composed here into one free-fly build the tab shows in its 3D view.
//!
//! A definition is data, never code: a named list of blocks.json edges
//! (`block`, `why`) with where each block stands and how it is set (`ref`,
//! `at`, `turn`, `scale`, `settings`). It is local and uncertified
//! (`origin: "community"`, `certified: false`) and nothing here uploads,
//! publishes or sends it. Where it is kept is the caller's choice: every
//! command takes its path. The 25 built-in Evani scenes (blocks.json
//! `landscapes`) and the catalogue are read only: `new --from` copies one in
//! as a block, and no command writes under the catalogue.
//!
//! `cargo xtask commons scene blocks|new|check|needs|compose|edit ... --json`:
//! the last stdout line is the one answer of docs/EVANI_COMMONS.md "One
//! answer" (exit 0 done, 2 refused, 4 wait). A block a scene needs that has
//! no engine code yet is reported (`needs`, and `left_out` from `compose`),
//! never stood in for.

use crate::commons_load::{self, Sources};
use crate::commons_outcome::{self as outcome, Outcome};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Instant, SystemTime};

pub const SCENE_FORMAT: &str = "evani-scene/1";
/// The run lines the build carries (the kit's `community::RUN_FORMAT`).
pub const RUN_FORMAT: &str = "evani-scene-run/1";
/// The app a scene builds into, with the kit's `community` feature.
pub const SCENE_APP: &str = commons_load::RENDER_APP;
const LIB_FEATURE: &str = "evani-procedural-lib/";
/// Limits a definition is held to.
pub const MAX_BLOCKS: usize = 200;
pub const MAX_REACH: f64 = 5000.0;
pub const MAX_HEIGHT: f64 = 2000.0;
pub const SCALE_RANGE: (f64, f64) = (0.01, 100.0);
/// How long a compose lock holds before it is taken as left behind (s).
const LOCK_STALE_S: u64 = 3 * 3600;

pub fn usage() -> &'static str {
    "  cargo xtask commons scene styles --json   (every style a scene may be made in, with its blocks here; or the scene's own: custom_style)\n  cargo xtask commons scene blocks [--style s] [--no-params] --json   (every block a scene may use, with its settings)\n  cargo xtask commons scene new --out <file> [--from <Evani scene key>] [--name \"<words>\"] [--id <id>] [--style s|custom-<id> | --custom-style '{\"id\",\"name\",\"description\",\"references\"}'] [--reference <picture>]... [--reference-source \"owner upload\"] [--time dawn|morning|noon|afternoon|dusk|night] [--force] --json\n  cargo xtask commons scene check <file> [--own <own-items.json>] --json\n  cargo xtask commons scene needs <file> [--own <own-items.json>] --json   (blocks it needs that don't exist yet, bottom-up)\n  cargo xtask commons scene compose <file> [--out <dir>] [--verify] --json   (the free-fly web build; --verify also runs it natively)\n  cargo xtask commons scene edit <file> --op '<json op or list>' [--compose [--out <dir>] [--verify]] --json   (ops: add, remove, move, tune, rename, describe, camera, light, ground {on: true|false|null}, style, custom-style, add-reference, remove-reference, set-references)"
}

/// The catalogue a scene is checked against.
pub struct Catalogue {
    pub library: Value,
    pub blocks: Value,
    /// scene_systems.json: staged blocks (written, not built).
    pub staged: Value,
    /// commons.json: the versions on this PC.
    pub commons: Value,
    pub materials: Value,
    pub ref_classes: Value,
    /// Each block's settings from its code (`blocks` builds them), if known.
    pub params: Option<BTreeMap<String, Vec<Value>>>,
    /// The catalogue's art styles (kits/evani-kit-material-view/data/styles.json).
    pub styles: Vec<StyleInfo>,
}

/// One of the catalogue's art styles, under the id Evani.commons uses for it
/// (`photoreal` for WK24, else its short name in lower case: `voxel`, `gothic`).
#[derive(Debug, Clone, PartialEq)]
pub struct StyleInfo {
    pub id: String,
    /// `WK01`..`WK24`: the library's own name for it.
    pub wk: String,
    pub name: String,
    pub short: String,
    pub mood: String,
}

/// The catalogue's styles file.
pub const STYLES_FILE: &str = "kits/evani-kit-material-view/data/styles.json";
/// The style every library block is built in first (Cinematic Realism).
pub const DEFAULT_STYLE: &str = "photoreal";
const DEFAULT_WK: &str = "WK24";

/// A style's Evani.commons id from its short name (the tab's `styleId`).
pub fn style_id(short: &str) -> String {
    short.to_lowercase().chars().filter(char::is_ascii_alphanumeric).collect()
}

/// The catalogue's styles from `styles.json` (WK24 is `photoreal`); just
/// Photoreal when the file can't be read.
pub fn read_styles(v: &Value) -> Vec<StyleInfo> {
    let mut out: Vec<StyleInfo> = v
        .get("styles")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let wk = s.get("id")?.as_str()?.to_string();
            let short = s.get("short").and_then(Value::as_str).unwrap_or(&wk).to_string();
            let id = if wk == DEFAULT_WK { DEFAULT_STYLE.to_string() } else { style_id(&short) };
            Some(StyleInfo { id, name: s.get("name").and_then(Value::as_str).unwrap_or(&short).to_string(), mood: s.get("mood").and_then(Value::as_str).unwrap_or("").to_string(), short, wk })
        })
        .filter(|s| slug_ok(&s.id))
        .collect();
    if !out.iter().any(|s| s.id == DEFAULT_STYLE) {
        out.push(StyleInfo { id: DEFAULT_STYLE.into(), wk: DEFAULT_WK.into(), name: "Cinematic Realism".into(), short: "Realism".into(), mood: String::new() });
    }
    out
}

fn read_json(path: &Path) -> Result<Value, String> {
    let t = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&t).map_err(|e| format!("{}: {e}", path.display()))
}

impl Catalogue {
    pub fn load(root: &Path) -> Result<Catalogue, String> {
        let opt = |p: &str| read_json(&root.join(p)).unwrap_or(Value::Null);
        // One name per block (commons_ids): the record read with every block under its one name.
        let ids = crate::commons_ids::Ids::at(root);
        let commons = crate::commons_ids::canonical_store(&opt("catalog/procedural/commons.json"), &ids, "", crate::commons_ids::WHY).0;
        Ok(Catalogue {
            library: read_json(&root.join("catalog/procedural/library.json"))?,
            blocks: read_json(&root.join("catalog/procedural/blocks.json"))?,
            staged: opt("catalog/procedural/scene_systems.json"),
            commons,
            materials: opt("catalog/materials/materials.json"),
            ref_classes: opt("catalog/procedural/ref_classes.json"),
            params: cached_params(root),
            styles: read_styles(&opt(STYLES_FILE)),
        })
    }

    /// A catalogue style by its id (or an old name for it: `realism`, `WK08`).
    pub fn style(&self, id: &str) -> Option<&StyleInfo> {
        let k = style_id(id);
        let k = if matches!(k.as_str(), "realism" | "realistic" | "cinematicrealism") { DEFAULT_STYLE.to_string() } else { k };
        self.styles.iter().find(|s| s.id == k || s.wk.eq_ignore_ascii_case(id))
    }

    /// The styles the library draws `key` in (its `styles.native`; Realism when unlisted).
    pub fn native_styles(&self, key: &str) -> Vec<String> {
        let n: Vec<String> = self.asset(key).and_then(|(a, _)| a.pointer("/styles/native")).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(String::from).collect();
        if n.is_empty() { vec![DEFAULT_WK.to_string()] } else { n }
    }

    /// How many blocks have a version in `style` on this PC.
    pub fn versions_in(&self, style: &str) -> usize {
        let tail = format!("@{style}");
        let mut keys: BTreeSet<&str> = BTreeSet::new();
        for part in ["local", "adopted"] {
            for k in self.commons.get(part).and_then(Value::as_object).into_iter().flatten().map(|(k, _)| k) {
                if let Some(b) = k.strip_suffix(&tail) {
                    keys.insert(b);
                }
            }
        }
        keys.len()
    }

    /// A library asset's entry and its category.
    pub fn asset(&self, key: &str) -> Option<(&Value, &Value)> {
        for c in self.library.get("categories")?.as_array()? {
            for a in c.get("assets")?.as_array()? {
                if a.get("feature").and_then(Value::as_str) == Some(key) {
                    return Some((a, c));
                }
            }
        }
        None
    }

    /// A staged block (scene_systems.json `library.assets`): written, not built.
    pub fn staged_asset(&self, key: &str) -> Option<&Value> {
        self.staged.pointer("/library/assets")?.as_object()?.values().filter_map(Value::as_array).flatten().find(|a| a.get("feature").and_then(Value::as_str) == Some(key) || a.get("id").and_then(Value::as_str) == Some(key))
    }

    /// The built-in Evani scenes (blocks.json `landscapes`).
    pub fn evani_scenes(&self) -> Vec<String> {
        self.blocks.get("landscapes").and_then(Value::as_object).map(|m| m.keys().cloned().collect()).unwrap_or_default()
    }

    fn edges<'a>(&'a self, id: &str) -> Vec<&'a Value> {
        let live = self.blocks.get("needs").and_then(|n| n.get(id)).and_then(Value::as_array);
        let staged = self.staged.pointer("/blocks/needs").and_then(|n| n.get(id)).and_then(Value::as_array);
        live.or(staged).map(|a| a.iter().collect()).unwrap_or_default()
    }

    /// leaf, composite (made from other blocks) or scene (a built-in Evani scene).
    pub fn kind(&self, key: &str) -> &'static str {
        if self.blocks.get("landscapes").and_then(|l| l.get(key)).is_some() || self.staged.pointer("/blocks/landscapes").and_then(|l| l.get(key)).is_some() {
            "scene"
        } else if !self.edges(key).is_empty() {
            "composite"
        } else {
            "leaf"
        }
    }

    /// This PC's version of `key` in `style` (folded or imported), if any.
    pub fn version(&self, key: &str, style: &str) -> Option<Value> {
        let item = format!("{key}@{style}");
        if let Some(l) = self.commons.get("local").and_then(|l| l.get(&item)) {
            return Some(json!({ "id": l.get("version").cloned().unwrap_or(Value::Null), "source": l.get("source").cloned().unwrap_or(json!("local")) }));
        }
        self.commons.get("adopted").and_then(|a| a.get(&item)).map(|a| json!({ "id": a.get("version_id").cloned().unwrap_or(Value::Null), "source": "adopted" }))
    }

    /// Whether an engine module draws it (the sky dome, the grass, water).
    pub fn module_drawn(&self, key: &str) -> bool {
        self.asset(key).and_then(|(a, _)| a.get("path")).and_then(Value::as_str) == Some("gpu")
    }

    /// A block's number settings: (short name, its spec).
    pub fn settings_of(&self, key: &str) -> Option<Vec<Value>> {
        if let Some(p) = self.params.as_ref().and_then(|m| m.get(key)) {
            return Some(p.clone());
        }
        // The catalogue's snapshot of the code's schema, where there is one.
        self.asset(key).and_then(|(a, _)| a.pointer("/generator/params")).and_then(Value::as_array).map(|a| a.iter().filter(|p| p.get("type").and_then(Value::as_str) == Some("number")).cloned().collect())
    }
}

/// An owner's own item (`--own`): `{ key, name, style }`.
pub fn own_items(path: Option<&Path>) -> Result<Vec<Value>, String> {
    let Some(p) = path else { return Ok(Vec::new()) };
    match read_json(p)? {
        Value::Array(a) => Ok(a),
        _ => Err(format!("{}: --own takes a JSON list of {{key, name, style}}", p.display())),
    }
}

/// What a block of a scene is on this PC.
#[derive(Debug, Clone, PartialEq)]
pub enum State {
    /// A library block with a version here.
    Ready(Value),
    /// A library block with no folded or imported version here: drawn from the
    /// library's own generator (its defaults).
    NoVersion,
    /// Written in the catalogue (a staged scene system), no engine code yet.
    Staged,
    /// One of the owner's own items, no engine code here yet.
    Own,
    /// A library block the engine can't draw in the scene's style (a catalogue
    /// style it isn't built in, or the scene's own custom style): left out
    /// until it is built for that style as a community block, never drawn in
    /// another style instead.
    NoStyle,
    Unknown,
}

impl State {
    pub fn word(&self) -> &'static str {
        match self {
            State::Ready(_) => "ready",
            State::NoVersion => "no-version",
            State::Staged | State::Own | State::NoStyle | State::Unknown => "missing",
        }
    }

    pub fn drawable(&self) -> bool {
        matches!(self, State::Ready(_) | State::NoVersion)
    }
}

pub fn state_of(cat: &Catalogue, own: &[Value], key: &str, style: &str) -> State {
    if cat.asset(key).is_some() {
        let in_style = cat.module_drawn(key) || cat.style(style).is_some_and(|st| cat.native_styles(key).contains(&st.wk));
        if !in_style {
            return State::NoStyle;
        }
        let style = cat.style(style).map_or(style, |st| st.id.as_str());
        return cat.version(key, style).map_or(State::NoVersion, State::Ready);
    }
    if cat.staged_asset(key).is_some() {
        return State::Staged;
    }
    if own.iter().any(|o| o.get("key").and_then(Value::as_str) == Some(key)) {
        return State::Own;
    }
    State::Unknown
}

fn name_of(cat: &Catalogue, own: &[Value], key: &str) -> String {
    cat.asset(key)
        .and_then(|(a, _)| a.get("name"))
        .or_else(|| cat.staged_asset(key).and_then(|a| a.get("name")))
        .or_else(|| own.iter().find(|o| o.get("key").and_then(Value::as_str) == Some(key)).and_then(|o| o.get("name")))
        .and_then(Value::as_str)
        .unwrap_or(key)
        .to_string()
}

/// A slug: 1 to 48 of a-z, 0-9 and `-`, starting and ending with a letter or digit.
pub fn slug_ok(s: &str) -> bool {
    let b = s.as_bytes();
    let inner = |c: &u8| c.is_ascii_lowercase() || c.is_ascii_digit();
    !b.is_empty() && b.len() <= 48 && b.first().is_some_and(inner) && b.last().is_some_and(inner) && b.iter().all(|c| inner(c) || *c == b'-')
}

/// A slug from any words.
pub fn slugify(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let t: String = out.trim_matches('-').chars().take(48).collect();
    let t = t.trim_matches('-').to_string();
    if t.is_empty() { "scene".into() } else { t }
}

fn vec3(v: Option<&Value>) -> Option<[f64; 3]> {
    let a = v?.as_array()?;
    if a.len() != 3 {
        return None;
    }
    let mut o = [0.0; 3];
    for (x, y) in o.iter_mut().zip(a) {
        *x = y.as_f64().filter(|f| f.is_finite())?;
    }
    Some(o)
}

fn problem(code: &str, r: Option<&str>, words: impl Into<String>) -> Value {
    json!({ "code": code, "ref": r, "words": words.into() })
}

// ---- reference pictures, styles and time of day ----

/// At most this many reference pictures in one list.
pub const MAX_REFERENCES: usize = 32;
/// The picture files a reference may be.
pub const REFERENCE_KINDS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

fn hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The shape of a reference list (`references`, or a custom style's): each
/// `{path, sha256, source, note?, added?}`. Whether each file is there and
/// unchanged is [`reference_report`]'s, not a problem with the scene.
pub fn reference_problems(v: &Value, field: &str) -> Vec<Value> {
    let mut out = Vec::new();
    let Some(list) = v.as_array() else {
        return vec![problem("bad-reference", None, format!("{field} must be a list of pictures {{path, sha256, source}}"))];
    };
    if list.len() > MAX_REFERENCES {
        out.push(problem("bad-reference", None, format!("{field}: {} pictures, at most {MAX_REFERENCES}", list.len())));
    }
    let mut paths = BTreeSet::new();
    for (i, r) in list.iter().enumerate() {
        let at = format!("{field} picture {}", i + 1);
        let Some(o) = r.as_object() else {
            out.push(problem("bad-reference", None, format!("{at}: must be {{path, sha256, source}}")));
            continue;
        };
        match o.get("path").and_then(Value::as_str).map(str::trim) {
            Some(p) if !p.is_empty() && p.len() <= 1000 => {
                let ext = p.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
                if !REFERENCE_KINDS.contains(&ext.as_str()) {
                    out.push(problem("bad-reference", None, format!("{at}: {p} is not a picture ({})", REFERENCE_KINDS.join(", "))));
                }
                if !paths.insert(p.replace('\\', "/")) {
                    out.push(problem("bad-reference", None, format!("{at}: {p} is listed twice")));
                }
            }
            _ => out.push(problem("bad-reference", None, format!("{at}: its path must be the picture's file (relative to the scene file, or absolute)"))),
        }
        if !o.get("sha256").and_then(Value::as_str).is_some_and(hex64) {
            out.push(problem("bad-reference", None, format!("{at}: its sha256 must be the picture's SHA-256 (64 lower-case hex)")));
        }
        if o.get("source").and_then(Value::as_str).is_none_or(|x| x.trim().is_empty() || x.chars().count() > 200) {
            out.push(problem("bad-reference", None, format!("{at}: its source must say who or what supplied it (for example \"owner upload\"), 1 to 200 characters")));
        }
        for k in ["note", "added"] {
            if o.get(k).is_some_and(|x| !x.is_null() && x.as_str().is_none_or(|t| t.chars().count() > 2000)) {
                out.push(problem("bad-reference", None, format!("{at}: its {k} must be words (up to 2000 characters)")));
            }
        }
    }
    out
}

/// Where a reference's file is: absolute as given, else beside the scene file.
pub fn reference_file(base: Option<&Path>, path: &str) -> PathBuf {
    let p = PathBuf::from(path);
    if p.is_absolute() { p } else { base.map_or_else(|| p.clone(), |b| b.join(&p)) }
}

/// A file's SHA-256 (lower-case hex).
pub fn file_sha256(path: &Path) -> Result<String, String> {
    use sha2::Digest;
    let b = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(sha2::Sha256::digest(&b).iter().map(|x| format!("{x:02x}")).collect())
}

/// Each reference picture checked on disk: `ok`, `missing` (no file there)
/// or `changed` (its bytes no longer match the recorded SHA-256), in words.
pub fn reference_report(list: Option<&Value>, base: Option<&Path>) -> Vec<Value> {
    list.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|r| {
            let path = r.get("path").and_then(Value::as_str).unwrap_or("");
            let want = r.get("sha256").and_then(Value::as_str).unwrap_or("");
            let file = reference_file(base, path);
            let (state, words) = if !file.is_file() {
                ("missing", format!("the picture {path} is not there ({}): it was moved or deleted", file.display()))
            } else {
                match file_sha256(&file) {
                    Ok(h) if h == want => ("ok", format!("the picture {path} is there and unchanged")),
                    Ok(h) => ("changed", format!("the picture {path} has changed since it was recorded (its SHA-256 is now {h}, the scene records {want})")),
                    Err(e) => ("missing", format!("the picture {path} can't be read: {e}")),
                }
            };
            json!({ "path": path, "source": r.get("source"), "note": r.get("note"), "file": file, "state": state, "words": words })
        })
        .collect()
}

/// A reference entry from an edit or `new`: the file must be there; its
/// SHA-256 is computed, or checked when given.
pub fn reference_entry(v: &Value, base: Option<&Path>) -> Result<Value, String> {
    let path = v.get("path").and_then(Value::as_str).map(str::trim).filter(|p| !p.is_empty()).ok_or("a reference picture needs its path")?;
    let source = v.get("source").and_then(Value::as_str).map(str::trim).filter(|x| !x.is_empty()).ok_or_else(|| format!("reference {path}: say who or what supplied it (source, for example \"owner upload\")"))?;
    let file = reference_file(base, path);
    if !file.is_file() {
        return Err(format!("reference {path}: there is no picture at {}", file.display()));
    }
    let have = file_sha256(&file)?;
    if let Some(want) = v.get("sha256").and_then(Value::as_str)
        && want != have
    {
        return Err(format!("reference {path}: its SHA-256 is {have}, not the {want} given"));
    }
    let mut o = Map::new();
    o.insert("path".into(), json!(path));
    o.insert("sha256".into(), json!(have));
    o.insert("source".into(), json!(source));
    for k in ["note", "added"] {
        if let Some(x) = v.get(k).filter(|x| !x.is_null()) {
            o.insert(k.into(), x.clone());
        }
    }
    Ok(Value::Object(o))
}

/// A scene's style: a catalogue style id, or its own `custom_style` (whose id
/// `style` names, never a catalogue style's).
fn style_problems(def: &Value, cat: &Catalogue) -> Vec<Value> {
    let mut out = Vec::new();
    let style = def.get("style").and_then(Value::as_str).unwrap_or("");
    let custom = def.get("custom_style").filter(|c| !c.is_null());
    let known = cat.styles.iter().any(|s| s.id == style);
    match custom {
        None if known => {}
        None => out.push(problem("unknown-style", None, format!("its style `{style}` is not one of the catalogue's styles (`scene styles` lists them) and the scene has no custom_style of that id"))),
        Some(c) => {
            let Some(o) = c.as_object() else {
                return vec![problem("custom-style", None, "custom_style must be {id, name, description, references}")];
            };
            let id = o.get("id").and_then(Value::as_str).unwrap_or("");
            if !slug_ok(id) {
                out.push(problem("custom-style", None, "custom_style id must be 1 to 48 of a-z, 0-9 and -, starting and ending with a letter or digit"));
            } else if cat.style(id).is_some() {
                out.push(problem("custom-style", None, format!("custom_style id `{id}` is a catalogue style's: give your own style a name of its own")));
            }
            if id != style {
                out.push(problem("custom-style", None, format!("the scene's style is `{style}` but its custom_style is `{id}`: a scene with its own style has style set to that style's id")));
            }
            if o.get("name").and_then(Value::as_str).is_none_or(|n| n.trim().is_empty() || n.chars().count() > 80) {
                out.push(problem("custom-style", None, "custom_style name must be 1 to 80 characters"));
            }
            if o.get("description").is_some_and(|d| !d.is_null() && d.as_str().is_none_or(|t| t.chars().count() > 4000)) {
                out.push(problem("custom-style", None, "custom_style description must be words, up to 4000 characters"));
            }
            if let Some(r) = o.get("references") {
                out.extend(reference_problems(r, "custom_style references"));
            }
        }
    }
    out
}

/// A scene's style in words: id, name, kind (`catalogue` or `custom`) and WK id.
pub fn scene_style(def: &Value, cat: &Catalogue) -> Value {
    let style = def.get("style").and_then(Value::as_str).unwrap_or(DEFAULT_STYLE);
    match cat.style(style).filter(|_| def.get("custom_style").is_none_or(Value::is_null)) {
        Some(s) => json!({ "id": s.id, "name": s.name, "kind": "catalogue", "wk": s.wk, "mood": s.mood }),
        None => {
            let c = def.get("custom_style");
            json!({ "id": style, "name": c.and_then(|c| c.get("name")).and_then(Value::as_str).unwrap_or(style), "kind": "custom", "wk": Value::Null, "description": c.and_then(|c| c.get("description")) })
        }
    }
}

/// The times of day a scene may be lit at: (name, sun elevation, sun
/// azimuth), degrees (the azimuth from +z towards +x, as `render.light.direction`).
pub const TIMES: [(&str, f64, f64); 6] = [("dawn", 4.0, 75.0), ("morning", 25.0, 110.0), ("noon", 55.0, 150.0), ("afternoon", 32.0, 215.0), ("dusk", 3.0, 285.0), ("night", -14.0, 150.0)];
/// A scene with no `light` is lit at this time: a clear daytime look.
pub const DEFAULT_TIME: &str = "noon";

/// A scene's light: (time, sun elevation, sun azimuth). The time's own sun
/// unless `sun_elevation` / `sun_azimuth` set it.
pub fn light_of(def: &Value) -> (String, f64, f64) {
    let l = def.get("light");
    let time = l.and_then(|l| l.get("time")).and_then(Value::as_str).unwrap_or(DEFAULT_TIME);
    let (_, el, az) = TIMES.iter().copied().find(|t| t.0 == time).unwrap_or(TIMES[2]);
    let el = l.and_then(|l| l.get("sun_elevation")).and_then(Value::as_f64).unwrap_or(el);
    let az = l.and_then(|l| l.get("sun_azimuth")).and_then(Value::as_f64).unwrap_or(az);
    (time.to_string(), el, az)
}

fn light_problems(def: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    let Some(l) = def.get("light").filter(|l| !l.is_null()) else { return out };
    let Some(o) = l.as_object() else {
        return vec![problem("bad-light", None, "light must be {time, sun_elevation?, sun_azimuth?}")];
    };
    let names: Vec<&str> = TIMES.iter().map(|t| t.0).collect();
    match o.get("time") {
        None | Some(Value::Null) => {}
        Some(Value::String(t)) if names.contains(&t.as_str()) => {}
        Some(other) => out.push(problem("bad-light", None, format!("light time {other} is not one of {}", names.join(", ")))),
    }
    if o.get("sun_elevation").is_some_and(|v| v.as_f64().is_none_or(|e| !(-90.0..=90.0).contains(&e))) {
        out.push(problem("bad-light", None, "light sun_elevation must be degrees from -90 (straight down) to 90 (overhead)"));
    }
    if o.get("sun_azimuth").is_some_and(|v| v.as_f64().is_none_or(|a| !a.is_finite() || a.abs() > 3600.0)) {
        out.push(problem("bad-light", None, "light sun_azimuth must be degrees (a finite number)"));
    }
    for k in o.keys() {
        if !["time", "sun_elevation", "sun_azimuth"].contains(&k.as_str()) {
            out.push(problem("bad-light", None, format!("light has no setting `{k}` (time, sun_elevation, sun_azimuth)")));
        }
    }
    out
}

/// Every problem with a definition (none: the engine can use it). Blocks with
/// no engine code yet are not problems here: `check` reports them as missing.
pub fn problems(def: &Value, cat: &Catalogue, own: &[Value]) -> Vec<Value> {
    let mut out = Vec::new();
    if def.get("format").and_then(Value::as_str) != Some(SCENE_FORMAT) {
        out.push(problem("format", None, format!("its format is not {SCENE_FORMAT}")));
    }
    match def.get("id").and_then(Value::as_str) {
        Some(id) if slug_ok(id) => {}
        _ => out.push(problem("format", None, "its id must be 1 to 48 of a-z, 0-9 and -, starting and ending with a letter or digit")),
    }
    if def.get("name").and_then(Value::as_str).is_none_or(|n| n.trim().is_empty() || n.chars().count() > 120) {
        out.push(problem("format", None, "its name must be 1 to 120 characters"));
    }
    out.extend(style_problems(def, cat));
    if let Some(r) = def.get("references") {
        out.extend(reference_problems(r, "references"));
    }
    out.extend(light_problems(def));
    if def.get("origin").and_then(Value::as_str) != Some("community") {
        out.push(problem("format", None, "a scene made here is a community scene: origin must be \"community\""));
    }
    if def.get("certified") != Some(&json!(false)) {
        out.push(problem("certified", None, "a community scene is never certified here: certified must be false (only the owner's click on Evani.app certifies anything)"));
    }
    match def.get("built_on") {
        None | Some(Value::Null) => {}
        Some(Value::String(k)) if cat.evani_scenes().contains(k) => {}
        Some(other) => out.push(problem("format", None, format!("built_on {other} is not one of the Evani scenes"))),
    }
    match def.get("camera") {
        None | Some(Value::Null) => {}
        Some(c) => {
            if vec3(c.get("eye")).is_none() || vec3(c.get("look")).is_none() {
                out.push(problem("bad-placement", None, "camera needs eye and look, each three finite numbers (metres)"));
            }
        }
    }
    if def.get("ground").is_some_and(|g| !g.is_boolean() && !g.is_null()) {
        out.push(problem("format", None, "ground must be true or false (the `ground` op sets it; leave it out for the default: on, unless a sea covers it)"));
    }
    let Some(needs) = def.get("needs").and_then(Value::as_array) else {
        out.push(problem("format", None, "needs must be a list of blocks"));
        return out;
    };
    if needs.len() > MAX_BLOCKS {
        out.push(problem("format", None, format!("{} blocks: a scene holds at most {MAX_BLOCKS}", needs.len())));
    }
    let mut refs = BTreeSet::new();
    // Settings are a block's own: every copy of a block shares them.
    let mut shared: BTreeMap<(String, String), (f64, String)> = BTreeMap::new();
    for (i, n) in needs.iter().enumerate() {
        let r = n.get("ref").and_then(Value::as_str).unwrap_or("");
        let at_ref = if r.is_empty() { format!("block {}", i + 1) } else { format!("block {r}") };
        if !slug_ok(r) {
            out.push(problem("format", None, format!("{at_ref}: its ref must be 1 to 48 of a-z, 0-9 and -")));
        } else if !refs.insert(r.to_string()) {
            out.push(problem("duplicate-ref", Some(r), format!("{at_ref}: two blocks share this ref")));
        }
        let rr = Some(r).filter(|r| !r.is_empty());
        let Some(block) = n.get("block").and_then(Value::as_str) else {
            out.push(problem("format", rr, format!("{at_ref}: it names no block")));
            continue;
        };
        if block.starts_with("material:") || block.starts_with("planned:") {
            out.push(problem("not-placeable", rr, format!("{at_ref}: `{block}` is a material or a mix, not a block that stands in a scene; use a block that wears it")));
            continue;
        }
        if matches!(state_of(cat, own, block, "photoreal"), State::Unknown) {
            out.push(problem("unknown-block", rr, format!("{at_ref}: there is no block `{block}` in the library, the staged scene systems or your own items (`scene blocks` lists them)")));
            continue;
        }
        match n.get("at") {
            None => {}
            Some(v) => match vec3(Some(v)) {
                Some([x, y, z]) if x.abs() <= MAX_REACH && z.abs() <= MAX_REACH && y.abs() <= MAX_HEIGHT => {}
                Some(_) => out.push(problem("bad-placement", rr, format!("{at_ref}: at is outside the scene (x and z within {MAX_REACH} m, y within {MAX_HEIGHT} m)"))),
                None => out.push(problem("bad-placement", rr, format!("{at_ref}: at must be three finite numbers [x, y, z] in metres"))),
            },
        }
        if let Some(t) = n.get("turn")
            && t.as_f64().is_none_or(|t| !t.is_finite() || t.abs() > 3600.0)
        {
            out.push(problem("bad-placement", rr, format!("{at_ref}: turn must be degrees (a finite number)")));
        }
        if let Some(s) = n.get("scale")
            && s.as_f64().is_none_or(|s| !(SCALE_RANGE.0..=SCALE_RANGE.1).contains(&s))
        {
            out.push(problem("bad-placement", rr, format!("{at_ref}: scale must be {} to {}", SCALE_RANGE.0, SCALE_RANGE.1)));
        }
        match n.get("settings") {
            None | Some(Value::Null) => {}
            Some(Value::Object(m)) => {
                let specs = cat.settings_of(block);
                for (k, v) in m {
                    let num = match v {
                        Value::Bool(b) => Some(f64::from(u8::from(*b))),
                        Value::Number(x) => x.as_f64().filter(|f| f.is_finite()),
                        _ => None,
                    };
                    let Some(num) = num else {
                        out.push(problem("bad-setting", rr, format!("{at_ref}: setting {k} must be a number or true/false")));
                        continue;
                    };
                    let ok_name = !k.is_empty() && k.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
                    if !ok_name {
                        out.push(problem("bad-setting", rr, format!("{at_ref}: `{k}` is not a setting name (a-z, 0-9 and _)")));
                        continue;
                    }
                    if cat.module_drawn(block) {
                        out.push(problem("bad-setting", rr, format!("{at_ref}: `{block}` is drawn by an engine module; its settings can't be set from a scene yet")));
                        continue;
                    }
                    if let Some(specs) = &specs {
                        match specs.iter().find(|p| p.get("name").and_then(Value::as_str) == Some(k)) {
                            None => out.push(problem("bad-setting", rr, format!("{at_ref}: `{block}` has no setting `{k}` (`scene blocks` lists its settings)"))),
                            Some(p) => {
                                let lo = p.get("min").and_then(Value::as_f64).unwrap_or(f64::MIN);
                                let hi = p.get("max").and_then(Value::as_f64).unwrap_or(f64::MAX);
                                if num < lo || num > hi {
                                    out.push(problem("bad-setting", rr, format!("{at_ref}: {k} = {num} is outside {lo} to {hi}")));
                                }
                            }
                        }
                    }
                    let key = (block.to_string(), k.clone());
                    match shared.get(&key) {
                        Some((v0, r0)) if (v0 - num).abs() > 1e-9 => out.push(problem("bad-setting", rr, format!("{at_ref}: {k} = {num}, but block {r0} (also `{block}`) sets {v0}; every copy of a block shares its settings"))),
                        Some(_) => {}
                        None => {
                            shared.insert(key, (num, r.to_string()));
                        }
                    }
                }
            }
            Some(_) => out.push(problem("bad-setting", rr, format!("{at_ref}: settings must be an object of name: number"))),
        }
    }
    out
}

/// The block list of `check`: each block with its state on this PC.
pub fn block_report(def: &Value, cat: &Catalogue, own: &[Value]) -> Vec<Value> {
    let style = def.get("style").and_then(Value::as_str).unwrap_or("photoreal");
    let sty = scene_style(def, cat);
    let sname = sty["name"].as_str().unwrap_or(style).to_string();
    let custom = sty["kind"] == "custom";
    let not_default = custom || sty["id"] != DEFAULT_STYLE;
    def.get("needs")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|n| {
            let key = n.get("block").and_then(Value::as_str).unwrap_or("");
            let st = state_of(cat, own, key, style);
            let module = cat.module_drawn(key);
            let why = match &st {
                State::Ready(_) | State::NoVersion if module && not_default => "drawn by its engine module (the sky, fog, grass or water), which has one look for every style: it draws as it does in Photoreal".to_string(),
                State::Ready(_) => "this PC has a version of it".to_string(),
                State::NoVersion => "drawn by the library's own generator: this PC has no folded or imported version of it yet".to_string(),
                State::NoStyle if custom => format!("not built in your style yet: build it as a community block for {sname}; until then it is left out"),
                State::NoStyle => format!("not built in the {sname} style yet (the library draws it only in {}): build it as a community block in {sname}; until then it is left out, never drawn in another style", native_names(cat, key)),
                State::Staged => "written in the catalogue (a staged scene system) but not built yet: it is left out until it is built".to_string(),
                State::Own => "your own item: it has no engine version on this PC yet, so it is left out until it is built".to_string(),
                State::Unknown => "no such block".to_string(),
            };
            json!({
                "ref": n.get("ref"), "block": key, "name": name_of(cat, own, key), "state": st.word(),
                "version": match &st { State::Ready(v) => v.clone(), _ => Value::Null },
                "drawn_by_module": cat.module_drawn(key), "why": why,
            })
        })
        .collect()
}

/// The names of the styles the library draws `key` in.
fn native_names(cat: &Catalogue, key: &str) -> String {
    cat.native_styles(key).iter().map(|wk| cat.styles.iter().find(|s| &s.wk == wk).map_or(wk.clone(), |s| s.name.clone())).collect::<Vec<_>>().join(", ")
}

/// The blocks a scene needs that don't exist yet, each with its tree's
/// missing blocks in build order (leaves first).
pub fn needs_report(def: &Value, cat: &Catalogue, own: &[Value]) -> Value {
    let style = def.get("style").and_then(Value::as_str).unwrap_or("photoreal");
    let sty = scene_style(def, cat);
    let mut missing = Vec::new();
    let mut no_version = Vec::new();
    let mut seen = BTreeSet::new();
    for n in def.get("needs").and_then(Value::as_array).into_iter().flatten() {
        let Some(key) = n.get("block").and_then(Value::as_str) else { continue };
        if !seen.insert(key.to_string()) {
            continue;
        }
        let st = state_of(cat, own, key, style);
        match st {
            State::NoVersion => no_version.push(json!({ "block": key, "name": name_of(cat, own, key) })),
            State::Ready(_) => {}
            State::Staged | State::Own | State::NoStyle | State::Unknown => {
                let mut order = Vec::new();
                let mut done = BTreeSet::new();
                build_order(cat, own, style, key, &mut done, &mut order, 0);
                let state = match st {
                    State::Staged => "staged",
                    State::Own => "own-no-version",
                    State::NoStyle => "no-style-version",
                    _ => "unknown",
                };
                let why = n.get("why").and_then(Value::as_str).unwrap_or("").to_string();
                let mut m = json!({ "block": key, "name": name_of(cat, own, key), "why": why, "state": state, "order": order });
                if st == State::NoStyle {
                    m["words"] = json!(format!("{} is not built in {} yet: build it as a community block in that style", name_of(cat, own, key), sty["name"].as_str().unwrap_or(style)));
                }
                missing.push(m);
            }
        }
    }
    let custom = sty["kind"] == "custom";
    let words = if custom {
        format!("Every block of a scene in your own style ({}) counts as missing until it is built for that style as a community block; only the sky, fog, grass and water, which engine modules draw, show meanwhile.", sty["name"].as_str().unwrap_or(style))
    } else if sty["id"] != DEFAULT_STYLE {
        format!("Blocks not built in {} yet are missing: each is built for it as a community block, never drawn in another style instead.", sty["name"].as_str().unwrap_or(style))
    } else {
        String::new()
    };
    json!({ "style": sty, "missing": missing, "no_version": no_version, "words": words })
}

/// Post-order walk: the missing blocks under `key` (and `key` itself), leaves
/// first. A block that exists stops the walk (it is built already); a mix
/// (`planned:`) is followed through; a material is a catalogue row.
fn build_order(cat: &Catalogue, own: &[Value], style: &str, key: &str, done: &mut BTreeSet<String>, order: &mut Vec<String>, depth: usize) {
    if depth > 32 || !done.insert(key.to_string()) {
        return;
    }
    if key.starts_with("material:") {
        return;
    }
    let planned = key.starts_with("planned:");
    if !planned && state_of(cat, own, key, style).drawable() {
        return;
    }
    for e in cat.edges(key) {
        if let Some(b) = e.get("block").and_then(Value::as_str) {
            build_order(cat, own, style, b, done, order, depth + 1);
        }
    }
    if !planned {
        order.push(key.to_string());
    }
}

/// Whether `key` is a not-started block a scene's picture asked for (its
/// library entry carries `from_scenes`) with no recorded version of its own
/// in `style`: inside a block that has a recorded version it is listed, not
/// compiled in, so the recorded version builds and draws as it was recorded
/// (DECISIONS.md "A part with no recorded version is listed, not drawn").
pub fn held_part(cat: &Catalogue, key: &str, style: &str) -> bool {
    let picture_block = cat.asset(key).is_some_and(|(a, _)| a.get("from_scenes").is_some());
    let style = cat.style(style).map_or(style, |st| st.id.as_str());
    picture_block && cat.version(key, style).is_none()
}

/// The library features a scene's build needs: each drawable block with
/// every block under it (the load plan's own rule, `commons_load::library_plan`),
/// except, under a block with a recorded version, a [`held_part`] and the
/// blocks it brings: those are listed by the composer (not compiled into this
/// build, so not drawn), never drawn as a rough starting shape.
pub fn features(def: &Value, cat: &Catalogue) -> Vec<String> {
    let style = def.get("style").and_then(Value::as_str).unwrap_or("photoreal");
    let lib = serde_json::to_vec(&cat.library).unwrap_or_default();
    let blocks = serde_json::to_vec(&cat.blocks).unwrap_or_default();
    let mats = serde_json::to_vec(&cat.materials).unwrap_or_default();
    let refs = serde_json::to_vec(&cat.ref_classes).unwrap_or_default();
    let src = Sources { library: &lib, blocks: &blocks, ref_classes: Some(&refs), materials: Some(&mats) };
    let mut out: BTreeSet<String> = BTreeSet::new();
    for n in def.get("needs").and_then(Value::as_array).into_iter().flatten() {
        let Some(key) = n.get("block").and_then(Value::as_str) else { continue };
        // Not in the library, or not built in the scene's style: never compiled in.
        if cat.asset(key).is_none() || !state_of(cat, &[], key, style).drawable() {
            continue;
        }
        let plan = commons_load::library_plan(&src, key, style, None, None);
        // The walk lists each block once, a parent before its children.
        let mut held: BTreeSet<&str> = BTreeSet::new();
        if matches!(state_of(cat, &[], key, style), State::Ready(_)) {
            for b in plan.get("blocks").and_then(Value::as_array).into_iter().flatten() {
                let (Some(id), parent) = (b.get("id").and_then(Value::as_str), b.get("parent").and_then(Value::as_str).unwrap_or("")) else { continue };
                if held.contains(parent) || held_part(cat, id, style) {
                    held.insert(id);
                }
            }
        }
        let held_features: BTreeSet<String> = held.iter().map(|id| format!("{LIB_FEATURE}{id}")).collect();
        for f in plan.pointer("/app/features").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
            if f.starts_with(LIB_FEATURE) && !held_features.contains(f) {
                out.insert(f.to_string());
            }
        }
    }
    out.into_iter().collect()
}

fn fmt_num(v: f64) -> String {
    let s = format!("{v}");
    if s.contains('e') { format!("{v:.6}") } else { s }
}

/// The run lines the build carries (the kit reads them at start).
pub fn run_lines(def: &Value, cat: &Catalogue) -> String {
    let mut out = vec![RUN_FORMAT.to_string()];
    out.push(format!("scene {}", def.get("id").and_then(Value::as_str).unwrap_or("scene")));
    // The library style the blocks are made in (a custom style has none: its
    // blocks are all left out until built for it).
    let style = def.get("style").and_then(Value::as_str).unwrap_or(DEFAULT_STYLE);
    if let Some(wk) = scene_style(def, cat)["wk"].as_str() {
        out.push(format!("style {wk}"));
    }
    let (time, el, az) = light_of(def);
    out.push(format!("light {time} {} {}", fmt_num(el), fmt_num(az)));
    let mut set: BTreeMap<String, f64> = BTreeMap::new();
    for n in def.get("needs").and_then(Value::as_array).into_iter().flatten() {
        let (Some(r), Some(b)) = (n.get("ref").and_then(Value::as_str), n.get("block").and_then(Value::as_str)) else { continue };
        // A block not built in the scene's style is left out here (`compose`
        // names it in left_out): the build would draw it in another style.
        if state_of(cat, &[], b, style) == State::NoStyle {
            continue;
        }
        let at = vec3(n.get("at")).unwrap_or([0.0; 3]);
        let turn = n.get("turn").and_then(Value::as_f64).unwrap_or(0.0);
        let scale = n.get("scale").and_then(Value::as_f64).unwrap_or(1.0);
        out.push(format!("block {r} {b} {} {} {} {} {}", fmt_num(at[0]), fmt_num(at[1]), fmt_num(at[2]), fmt_num(turn), fmt_num(scale)));
        let prefix = cat.asset(b).and_then(|(a, _)| a.get("param_prefix")).and_then(Value::as_str);
        if let (Some(p), Some(m)) = (prefix, n.get("settings").and_then(Value::as_object)) {
            for (k, v) in m {
                let x = v.as_f64().or_else(|| v.as_bool().map(|b| f64::from(u8::from(b))));
                if let Some(x) = x {
                    set.insert(format!("{p}.{k}"), x);
                }
            }
        }
    }
    for (k, v) in set {
        out.push(format!("set {k} {}", fmt_num(v)));
    }
    if let Some(c) = def.get("camera")
        && let (Some(e), Some(l)) = (vec3(c.get("eye")), vec3(c.get("look")))
    {
        out.push(format!("camera {} {} {} {} {} {}", fmt_num(e[0]), fmt_num(e[1]), fmt_num(e[2]), fmt_num(l[0]), fmt_num(l[1]), fmt_num(l[2])));
    }
    // The field's floor: as the definition says (the `ground` op), else the
    // kit's default (on, unless a block it places lays a sea over it).
    match def.get("ground") {
        Some(Value::Bool(false)) => out.push("ground 0".into()),
        Some(Value::Bool(true)) => out.push("ground 1".into()),
        _ => {}
    }
    out.join("\n") + "\n"
}

/// `index.html` with the scene's run lines in its `evani-scene` script (an
/// old one replaced).
pub fn with_scene(html: &str, run: &str) -> String {
    const OPEN: &str = "<script type=\"text/plain\" id=\"evani-scene\">";
    let mut html = html.to_string();
    if let Some(a) = html.find(OPEN)
        && let Some(b) = html[a..].find("</script>")
    {
        html.replace_range(a..a + b + "</script>".len(), "");
    }
    // The run lines never hold `<`: names are slugs, values numbers.
    let tag = format!("{OPEN}\n{}</script>\n", run.replace('<', ""));
    match html.rfind("</body>") {
        Some(i) => html.insert_str(i, &tag),
        None => html.push_str(&tag),
    }
    html
}

/// A new definition.
pub fn new_scene(cat: &Catalogue, id: &str, name: &str, style: &str, from: Option<&str>) -> Result<Value, String> {
    let mut needs = Vec::new();
    if let Some(f) = from {
        if !cat.evani_scenes().iter().any(|k| k == f) {
            return Err(format!("`{f}` is not one of the Evani scenes ({})", cat.evani_scenes().join(", ")));
        }
        needs.push(json!({ "ref": "base", "block": f, "why": format!("the Evani scene it is built on ({})", name_of(cat, &[], f)), "at": [0, 0, 0], "turn": 0, "scale": 1, "settings": {} }));
    }
    Ok(json!({
        "format": SCENE_FORMAT, "id": id, "name": name, "description": "", "style": style,
        "origin": "community", "certified": false, "built_on": from,
        "camera": Value::Null, "needs": needs,
    }))
}

/// `scene new --style <s>`: `Some(s)` when `s` names an own style (starts with
/// `custom-` and is not a catalogue style's id), else `None`.
fn custom_style_arg(cat: &Catalogue, s: &str) -> Option<String> {
    (s.starts_with("custom-") && cat.style(s).is_none()).then(|| s.to_string())
}

/// A readable name for an own style given only its id: `custom-misty-ink`
/// is "Misty ink" (the id itself when nothing follows `custom-`).
fn custom_style_name(id: &str) -> String {
    let words = id.strip_prefix("custom-").unwrap_or(id).replace('-', " ");
    let mut cs = words.trim().chars();
    match cs.next() {
        Some(c) => c.to_uppercase().chain(cs).collect(),
        None => id.to_string(),
    }
}

/// Apply edit ops to a copy of `def`: (the new definition, what changed in
/// words, the refs added). Refused when an op is unknown or names a ref the
/// scene doesn't have.
#[cfg(test)]
pub fn apply_ops(def: &Value, ops: &[Value]) -> Result<(Value, Vec<String>, Vec<String>), String> {
    apply_ops_in(def, ops, None)
}

/// A list of reference entries from an op (`references`), each checked on disk.
fn reference_list(v: Option<&Value>, base: Option<&Path>) -> Result<Vec<Value>, String> {
    match v {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(a)) => a.iter().map(|r| reference_entry(r, base)).collect(),
        Some(_) => Err("references must be a list of {path, source, sha256?, note?}".into()),
    }
}

/// Reference, style and light ops (`None`: not one of them).
fn apply_extra(d: &mut Value, op: &Value, kind: &str, base: Option<&Path>) -> Result<Option<String>, String> {
    let obj = d.as_object_mut().ok_or("the scene is not an object")?;
    Ok(Some(match kind {
        "add-reference" => {
            let e = reference_entry(op, base)?;
            let list = obj.entry("references").or_insert_with(|| json!([]));
            if !list.is_array() {
                *list = json!([]);
            }
            let a = list.as_array_mut().ok_or("references is not a list")?;
            let p = e["path"].as_str().unwrap_or("").replace('\\', "/");
            a.retain(|x| x.get("path").and_then(Value::as_str).map(|q| q.replace('\\', "/")) != Some(p.clone()));
            a.push(e);
            format!("reference picture {p} added")
        }
        "remove-reference" => {
            let p = op.get("path").and_then(Value::as_str).ok_or("op remove-reference needs the picture's path")?.replace('\\', "/");
            let a = obj.get_mut("references").and_then(Value::as_array_mut).ok_or_else(|| format!("op remove-reference: the scene has no reference picture {p}"))?;
            let n = a.len();
            a.retain(|x| x.get("path").and_then(Value::as_str).map(|q| q.replace('\\', "/")) != Some(p.clone()));
            if a.len() == n {
                return Err(format!("op remove-reference: the scene has no reference picture {p}"));
            }
            if a.is_empty() {
                obj.remove("references");
            }
            format!("reference picture {p} removed")
        }
        "set-references" => {
            let list = reference_list(Some(op.get("references").ok_or("op set-references needs references (a list; [] clears)")?), base)?;
            let n = list.len();
            if list.is_empty() {
                obj.remove("references");
            } else {
                obj.insert("references".into(), json!(list));
            }
            format!("reference pictures set ({n})")
        }
        "style" => {
            let s = op.get("style").and_then(Value::as_str).ok_or("op style needs a style id (`scene styles` lists them)")?;
            obj.remove("custom_style");
            obj.insert("style".into(), json!(s));
            format!("style set to {s}")
        }
        "custom-style" => {
            let id = op.get("id").and_then(Value::as_str).ok_or("op custom-style needs an id (a short name: a-z, 0-9 and -)")?;
            let name = op.get("name").and_then(Value::as_str).ok_or("op custom-style needs a name")?;
            let refs = reference_list(op.get("references"), base)?;
            let mut c = Map::new();
            c.insert("id".into(), json!(id));
            c.insert("name".into(), json!(name));
            c.insert("description".into(), op.get("description").cloned().unwrap_or(json!("")));
            c.insert("references".into(), json!(refs));
            obj.insert("custom_style".into(), Value::Object(c));
            obj.insert("style".into(), json!(id));
            format!("own style {name} set")
        }
        "light" => {
            let mut l = obj.get("light").and_then(Value::as_object).cloned().unwrap_or_default();
            for k in ["time", "sun_elevation", "sun_azimuth"] {
                match op.get(k) {
                    None => {}
                    Some(Value::Null) => {
                        l.remove(k);
                    }
                    Some(v) => {
                        l.insert(k.into(), v.clone());
                    }
                }
            }
            // A new time of day takes its own sun unless this op sets one.
            if op.get("time").is_some_and(|t| !t.is_null()) {
                for k in ["sun_elevation", "sun_azimuth"] {
                    if op.get(k).is_none() {
                        l.remove(k);
                    }
                }
            }
            let words = format!("time of day set to {}", l.get("time").and_then(Value::as_str).unwrap_or(DEFAULT_TIME));
            if l.is_empty() {
                obj.remove("light");
            } else {
                obj.insert("light".into(), Value::Object(l));
            }
            words
        }
        "ground" => {
            // The field's floor under the scene: on, off, or null for the
            // default (on, unless a block lays a sea over it: the kit drops
            // it then, as a sea covers the ground).
            match op.get("on") {
                Some(Value::Bool(on)) => {
                    obj.insert("ground".into(), json!(on));
                    if *on { "the floor turned on".to_string() } else { "the floor turned off".to_string() }
                }
                Some(Value::Null) => {
                    obj.remove("ground");
                    "the floor back to its default (on, unless a sea covers it)".to_string()
                }
                _ => return Err("op ground needs on: true, false, or null for the default (on, unless a sea covers it)".into()),
            }
        }
        _ => return Ok(None),
    }))
}

/// [`apply_ops`] with the scene file's folder, for reference pictures given
/// relative to it.
pub fn apply_ops_in(def: &Value, ops: &[Value], base: Option<&Path>) -> Result<(Value, Vec<String>, Vec<String>), String> {
    let mut d = def.clone();
    let mut changed = Vec::new();
    let mut added = Vec::new();
    for op in ops {
        let kind = op.get("op").and_then(Value::as_str).unwrap_or("");
        if let Some(w) = apply_extra(&mut d, op, kind, base)? {
            changed.push(w);
            continue;
        }
        let needs = d.get_mut("needs").and_then(Value::as_array_mut).ok_or("the scene has no needs list")?;
        let r = op.get("ref").and_then(Value::as_str).map(String::from);
        let find = |needs: &Vec<Value>, r: &Option<String>| -> Result<usize, String> {
            let r = r.as_deref().ok_or_else(|| format!("op {kind} needs a ref"))?;
            needs.iter().position(|n| n.get("ref").and_then(Value::as_str) == Some(r)).ok_or_else(|| format!("op {kind}: the scene has no block `{r}`"))
        };
        let copy = |n: &mut Map<String, Value>, k: &str| {
            if let Some(v) = op.get(k) {
                n.insert(k.into(), v.clone());
            }
        };
        match kind {
            "add" => {
                let block = op.get("block").and_then(Value::as_str).ok_or("op add needs a block")?;
                let r = match r {
                    Some(r) => r,
                    None => {
                        let base = slugify(block.rsplit('-').next().unwrap_or(block));
                        let mut i = 1;
                        loop {
                            let c = format!("{base}-{i}");
                            if !needs.iter().any(|n| n.get("ref").and_then(Value::as_str) == Some(c.as_str())) {
                                break c;
                            }
                            i += 1;
                        }
                    }
                };
                let mut n = Map::new();
                n.insert("ref".into(), json!(r));
                n.insert("block".into(), json!(block));
                n.insert("why".into(), op.get("why").cloned().unwrap_or(json!("")));
                n.insert("at".into(), op.get("at").cloned().unwrap_or(json!([0, 0, 0])));
                n.insert("turn".into(), op.get("turn").cloned().unwrap_or(json!(0)));
                n.insert("scale".into(), op.get("scale").cloned().unwrap_or(json!(1)));
                n.insert("settings".into(), op.get("settings").cloned().unwrap_or(json!({})));
                needs.push(Value::Object(n));
                changed.push(format!("added {r} ({block})"));
                added.push(r);
            }
            "remove" => {
                let i = find(needs, &r)?;
                needs.remove(i);
                changed.push(format!("removed {}", r.unwrap_or_default()));
            }
            "move" => {
                let i = find(needs, &r)?;
                let n = needs[i].as_object_mut().ok_or("a block is not an object")?;
                for k in ["at", "turn", "scale"] {
                    copy(n, k);
                }
                changed.push(format!("moved {}", r.unwrap_or_default()));
            }
            "tune" => {
                let i = find(needs, &r)?;
                let given = op.get("settings").and_then(Value::as_object).ok_or("op tune needs settings {name: value or null}")?;
                let n = needs[i].as_object_mut().ok_or("a block is not an object")?;
                let s = n.entry("settings").or_insert_with(|| json!({}));
                if !s.is_object() {
                    *s = json!({});
                }
                if let Some(m) = s.as_object_mut() {
                    for (k, v) in given {
                        if v.is_null() {
                            m.remove(k);
                        } else {
                            m.insert(k.clone(), v.clone());
                        }
                    }
                }
                changed.push(format!("re-tuned {}", r.unwrap_or_default()));
            }
            "rename" => {
                let name = op.get("name").and_then(Value::as_str).ok_or("op rename needs a name")?;
                d["name"] = json!(name);
                changed.push(format!("renamed to {name}"));
            }
            "describe" => {
                let words = op.get("description").and_then(Value::as_str).ok_or("op describe needs a description")?;
                d["description"] = json!(words);
                changed.push("description changed".into());
            }
            "camera" => {
                d["camera"] = json!({ "eye": op.get("eye").cloned().unwrap_or(Value::Null), "look": op.get("look").cloned().unwrap_or(Value::Null) });
                changed.push("start camera moved".into());
            }
            other => return Err(format!("`{other}` is not a scene edit (add, remove, move, tune, rename, describe, camera, light, ground, style, custom-style, add-reference, remove-reference, set-references)")),
        }
    }
    Ok((d, changed, added))
}

/// Whether `path` is inside the checkout's catalogue (read only).
fn in_catalogue(root: &Path, path: &Path) -> bool {
    let abs = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let file = path.parent().map(abs).unwrap_or_default();
    file.starts_with(abs(&root.join("catalog")))
}

/// Write `v` to `path` whole or not at all.
fn write_atomic(path: &Path, v: &Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(v).map_err(|e| e.to_string())? + "\n";
    if let Some(p) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

// ---- the settings of every block, from the code (built once, kept) ----

fn target_dir(root: &Path) -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR").filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| root.join("target"))
}

fn hash_dir(h: &mut sha2::Sha256, dir: &Path) {
    use sha2::Digest;
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut ents: Vec<PathBuf> = rd.filter_map(Result::ok).map(|e| e.path()).collect();
    ents.sort();
    for p in ents {
        if p.is_dir() {
            hash_dir(h, &p);
        } else if let Ok(b) = std::fs::read(&p) {
            h.update(p.to_string_lossy().replace('\\', "/").rsplit("/src/").next().unwrap_or("").as_bytes());
            h.update(&b);
        }
    }
}

/// A hash of the library's code and catalogue (the settings cache's key).
fn library_hash(root: &Path) -> String {
    use sha2::Digest;
    let mut h = sha2::Sha256::new();
    hash_dir(&mut h, &root.join("crates/evani-procedural/src"));
    hash_dir(&mut h, &root.join("crates/evani-procedural-lib/src"));
    if let Ok(b) = std::fs::read(root.join("catalog/procedural/library.json")) {
        h.update(&b);
    }
    h.finalize().iter().take(12).map(|b| format!("{b:02x}")).collect()
}

fn params_cache(root: &Path) -> PathBuf {
    target_dir(root).join("evani-scene").join(format!("params-{}.json", library_hash(root)))
}

/// The settings cache for this library code, if it was built.
pub fn cached_params(root: &Path) -> Option<BTreeMap<String, Vec<Value>>> {
    let v = read_json(&params_cache(root)).ok()?;
    params_map(&v)
}

/// `{blocks:[{feature, params:[..]}]}` (the example's line) as key -> number settings.
pub fn params_map(v: &Value) -> Option<BTreeMap<String, Vec<Value>>> {
    let mut out = BTreeMap::new();
    for b in v.get("blocks")?.as_array()? {
        let Some(k) = b.get("feature").and_then(Value::as_str) else { continue };
        let ps: Vec<Value> = b.get("params").and_then(Value::as_array).into_iter().flatten().filter(|p| p.get("type").and_then(Value::as_str) == Some("number")).cloned().collect();
        out.insert(k.to_string(), ps);
    }
    Some(out)
}

/// Build the library's registry example with every library feature and keep
/// its `describe-all` line (once per library code).
fn build_params(root: &Path, cat: &Catalogue) -> Result<BTreeMap<String, Vec<Value>>, String> {
    let path = params_cache(root);
    if let Ok(v) = read_json(&path)
        && let Some(m) = params_map(&v)
    {
        return Ok(m);
    }
    let mut feats = vec!["manifest".to_string()];
    for c in cat.library.get("categories").and_then(Value::as_array).into_iter().flatten() {
        for a in c.get("assets").and_then(Value::as_array).into_iter().flatten() {
            if let Some(f) = a.get("feature").and_then(Value::as_str) {
                feats.push(f.to_string());
            }
        }
    }
    eprintln!("commons scene: reading every block's settings from the library's code (built once for this code)");
    let out = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .current_dir(root)
        .args(["run", "-q", "-p", "evani-procedural-lib", "--example", "commons_registry", "--features", &feats.join(","), "--", "describe-all"])
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("cargo run: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().rev().find_map(|l| l.strip_prefix("evani-registry-describe-all ")).ok_or_else(|| format!("the library's registry example gave no describe-all line (exit {:?})", out.status.code()))?;
    let v: Value = serde_json::from_str(line).map_err(|e| format!("describe-all: {e}"))?;
    let m = params_map(&v).ok_or("describe-all: no blocks list")?;
    if let Some(p) = path.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    let _ = std::fs::write(&path, line);
    Ok(m)
}

/// `blocks`: every block a scene may use.
pub fn blocks_list(cat: &Catalogue, style: &str) -> Vec<Value> {
    let mut out = Vec::new();
    for c in cat.library.get("categories").and_then(Value::as_array).into_iter().flatten() {
        let category = c.get("id").and_then(Value::as_str).unwrap_or("");
        for a in c.get("assets").and_then(Value::as_array).into_iter().flatten() {
            let Some(key) = a.get("feature").and_then(Value::as_str) else { continue };
            let module = a.get("path").and_then(Value::as_str) == Some("gpu");
            let params: Vec<Value> = if module {
                Vec::new()
            } else {
                cat.settings_of(key)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|p| json!({ "name": p.get("name"), "type": "number", "min": p.get("min"), "max": p.get("max"), "default": p.get("default"), "step": p.get("step"), "whole": p.get("whole"), "unit": p.get("unit"), "describe": p.get("describe") }))
                    .collect()
            };
            out.push(json!({
                "block": key, "name": a.get("name"), "kind": cat.kind(key), "category": category,
                "state": if cat.version(key, style).is_some() { "ready" } else { "no-version" },
                "placeable": true, "drawn_by_module": module, "params": params,
                "notes": a.get("notes"),
            }));
        }
    }
    for (category, list) in cat.staged.pointer("/library/assets").and_then(Value::as_object).into_iter().flatten() {
        for a in list.as_array().into_iter().flatten() {
            let Some(key) = a.get("feature").and_then(Value::as_str) else { continue };
            out.push(json!({ "block": key, "name": a.get("name"), "kind": cat.kind(key), "category": category, "state": "staged", "placeable": false, "drawn_by_module": false, "params": [], "notes": a.get("notes") }));
        }
    }
    out
}

// ---- compose ----

fn git_head(root: &Path) -> String {
    Command::new("git").current_dir(root).args(["rev-parse", "HEAD"]).output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}

/// The build's stamp: what it was built from. Same stamp: only the scene's
/// run lines change (no rebuild).
fn build_stamp(root: &Path, features: &[String]) -> String {
    use sha2::Digest;
    let mut h = sha2::Sha256::new();
    h.update(git_head(root).as_bytes());
    h.update(features.join(",").as_bytes());
    for d in ["crates/evani-procedural/src", "crates/evani-procedural-lib/src", "examples/proc-field/kits/evani-kit-proc-field/src", "examples/proc-field/apps/commons-render/src"] {
        hash_dir(&mut h, &root.join(d));
    }
    h.finalize().iter().take(16).map(|b| format!("{b:02x}")).collect()
}

struct Lock(PathBuf);

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn take_lock(out: &Path) -> Result<Lock, Outcome> {
    let p = out.join("compose.lock");
    if let Ok(m) = std::fs::metadata(&p) {
        let age = m.modified().ok().and_then(|t| SystemTime::now().duration_since(t).ok()).map_or(0, |d| d.as_secs());
        if age < LOCK_STALE_S {
            return Err(Outcome::wait("build-busy", format!("another compose of this scene is running ({} holds it)", p.display()), 30));
        }
        let _ = std::fs::remove_file(&p);
    }
    std::fs::OpenOptions::new().write(true).create_new(true).open(&p).map_err(|_| Outcome::wait("build-busy", "another compose of this scene started just now", 30))?;
    Ok(Lock(p))
}

/// Build the web scene into `<out>/site` (if its stamp changed) and write the
/// scene into its page. The proof of `compose`.
pub fn compose(root: &Path, def: &Value, cat: &Catalogue, own: &[Value], out: &Path, verify: bool) -> Result<Value, Outcome> {
    let t0 = Instant::now();
    std::fs::create_dir_all(out).map_err(|e| Outcome::no("error", format!("{}: {e}", out.display())))?;
    let _lock = take_lock(out)?;
    let feats = features(def, cat);
    let stamp = build_stamp(root, &feats);
    let site = out.join("site");
    let index = site.join("index.html");
    let old = read_json(&out.join("compose.json")).ok();
    let fresh = old.as_ref().and_then(|o| o.get("stamp")).and_then(Value::as_str) == Some(stamp.as_str()) && index.is_file();
    if !fresh {
        let mut list = vec!["community".to_string()];
        list.extend(feats.iter().cloned());
        eprintln!("commons scene: building the scene for the web ({} library blocks)", feats.len());
        let mut cmd = Command::new("trunk");
        cmd.env_remove("NO_COLOR")
            .current_dir(root.join(SCENE_APP))
            .args(["build", "--release", "--no-default-features", "--public-url", "./", "--features", &list.join(",")])
            .arg("--dist")
            .arg(&site)
            .stdout(Stdio::from(std::io::stderr()))
            .stderr(Stdio::inherit());
        if std::env::var_os("CARGO_BUILD_JOBS").is_none() {
            cmd.env("CARGO_BUILD_JOBS", "6");
        }
        let status = cmd.status().map_err(|e| Outcome::no("build-failed", format!("trunk could not start: {e}")))?;
        if !status.success() || !index.is_file() {
            return Err(Outcome::no("build-failed", format!("the scene's web build failed (trunk exit {:?}); its output is above", status.code())));
        }
    }
    // Every scene carries the standard Evani loading screen (the engine's own
    // loader, README "Loading screen"), titled with the scene's name.
    let title = def.get("name").and_then(Value::as_str).unwrap_or("Evani scene");
    crate::commons_fly::loader(root, &site, title)?;
    let run = run_lines(def, cat);
    let html = std::fs::read_to_string(&index).map_err(|e| Outcome::no("error", format!("{}: {e}", index.display())))?;
    std::fs::write(&index, with_scene(&html, &run)).map_err(|e| Outcome::no("error", format!("{}: {e}", index.display())))?;
    std::fs::write(out.join("scene.run"), &run).map_err(|e| Outcome::no("error", e.to_string()))?;
    let _ = write_atomic(&out.join("scene.json"), def);
    let _ = write_atomic(&out.join("compose.json"), &json!({ "stamp": stamp, "features": feats, "scene": def.get("id") }));
    let report = block_report(def, cat, own);
    let left_out: Vec<Value> = report.iter().filter(|b| b["state"] == "missing").map(|b| json!({ "ref": b["ref"], "block": b["block"], "why": b["why"] })).collect();
    let placed: Vec<Value> = report.iter().filter(|b| b["state"] != "missing").map(|b| b["ref"].clone()).collect();
    let verified = if verify { Some(verify_native(root, &feats, &out.join("scene.run")).map_err(|e| Outcome::no("build-failed", e))?) } else { None };
    // A block an engine module draws that the run handed to nothing (its
    // module missing, or no hand-over for it in a scene) would show as
    // nothing at all: refused loudly, never a quiet empty spot.
    if let Some(words) = verified.as_ref().and_then(undrawn_words) {
        return Err(Outcome::no("block-not-drawn", words));
    }
    // Every scene loads into the engine's free-fly camera (docs/SCENES.md "Free-fly").
    if let Some(v) = verified.as_ref().filter(|v| v["camera"].as_str() != Some("free-fly")) {
        let id = def.get("id").and_then(Value::as_str).unwrap_or("?");
        return Err(Outcome::no(
            crate::commons_fly::CODE,
            format!("scene {id}: its native run is not in the free-fly camera (camera `{}`), and every scene must load into free-fly with no character.\nfix: build the render app with its `community` feature (which brings `fly`) on an engine with free-fly (merge the main branch in), then compose again", v["camera"].as_str().unwrap_or("none")),
        ));
    }
    Ok(json!({
        "scene": def, "dir": site, "index": index, "open": "index.html?mode=free",
        "rebuilt": !fresh, "features": feats, "placed": placed, "left_out": left_out,
        "verify": verified, "seconds": t0.elapsed().as_secs(),
        "serve": "Serve dir as static files on a localhost port of your own (never 8096) and open index.html?mode=free; nothing is uploaded",
    }))
}

/// The plain words for a native run's `undrawn` blocks (placed, drawn by an
/// engine module, but handed to nothing, so nothing of them shows), `None`
/// when every placed block draws.
pub fn undrawn_words(verified: &Value) -> Option<String> {
    let list: Vec<String> = verified
        .get("undrawn")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|u| format!("{} ({}): {}", u["ref"].as_str().unwrap_or("?"), u["block"].as_str().unwrap_or("?"), u["why"].as_str().unwrap_or("its module draws nothing for it")))
        .collect();
    (!list.is_empty()).then(|| format!("the scene places blocks an engine module draws, but nothing of them would show: {}", list.join("; ")))
}

/// Run the scene natively (headless, 60 frames) and read its `evani-scene` line.
fn verify_native(root: &Path, feats: &[String], run: &Path) -> Result<Value, String> {
    let mut list = vec!["community".to_string()];
    list.extend(feats.iter().cloned());
    let out = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .current_dir(root.join("examples/proc-field"))
        .env("EVANI_SCENE_RUN", run)
        .args(["run", "-q", "-p", "evani-commons-render", "--no-default-features", "--features", &list.join(",")])
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("cargo run: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let scene = text.lines().rev().find_map(|l| l.strip_prefix("evani-scene ")).ok_or_else(|| format!("the native run gave no evani-scene line (exit {:?})", out.status.code()))?;
    let mut v: Value = serde_json::from_str(scene).map_err(|e| format!("evani-scene line: {e}"))?;
    if let Some(load) = text.lines().rev().find_map(|l| l.strip_prefix("evani-load ")).and_then(|l| serde_json::from_str::<Value>(l).ok()) {
        v["errors"] = load.get("errors").cloned().unwrap_or(json!([]));
    }
    Ok(v)
}

// ---- the command ----

fn opt(args: &[String], k: &str) -> Option<String> {
    let i = args.iter().position(|a| a == k)?;
    args.get(i + 1).filter(|v| !v.starts_with("--")).cloned()
}

fn has(args: &[String], k: &str) -> bool {
    args.iter().any(|a| a == k)
}

/// Every value of a flag given more than once (`--reference a --reference b`).
fn opt_all(args: &[String], k: &str) -> Vec<String> {
    args.iter().enumerate().filter(|(_, a)| *a == k).filter_map(|(i, _)| args.get(i + 1).filter(|v| !v.starts_with("--")).cloned()).collect()
}

/// `styles`: every catalogue style a scene may be made in, with how many
/// blocks the library draws in it and how many have a version in it here.
pub fn styles_list(cat: &Catalogue) -> Value {
    let keys: Vec<String> = cat.library.get("categories").and_then(Value::as_array).into_iter().flatten().flat_map(|c| c.get("assets").and_then(Value::as_array).into_iter().flatten()).filter_map(|a| a.get("feature").and_then(Value::as_str).map(String::from)).collect();
    let mut order: Vec<&StyleInfo> = cat.styles.iter().collect();
    // Photoreal first: the style every block is built in first.
    order.sort_by_key(|s| (s.id != DEFAULT_STYLE, s.wk.clone()));
    let styles: Vec<Value> = order
        .iter()
        .map(|s| {
            let native = keys.iter().filter(|k| !cat.module_drawn(k) && cat.native_styles(k).contains(&s.wk)).count();
            json!({ "id": s.id, "wk": s.wk, "name": s.name, "short": s.short, "mood": s.mood, "native": native, "versions": cat.versions_in(&s.id), "scene_ok": true })
        })
        .collect();
    json!({
        "styles": styles,
        "blocks": keys.iter().filter(|k| !cat.module_drawn(k)).count(),
        "custom": { "allowed": true, "field": "custom_style", "how": "a scene's own style: set style to its id and custom_style to {id, name, description, references}; every block counts as missing until it is built for that style as a community block" },
        "words": "A scene may be started in any of these styles or in your own. native: blocks the library draws in that style today; versions: blocks with a version in it on this PC. A block not built in a scene's style is reported missing and left out of the build, never drawn in another style.",
    })
}

fn file_arg(args: &[String]) -> Option<PathBuf> {
    let skip: BTreeSet<usize> = args.iter().enumerate().filter(|(_, a)| ["--own", "--out", "--op", "--from", "--name", "--id", "--style", "--reference", "--reference-source", "--custom-style", "--time"].contains(&a.as_str())).map(|(i, _)| i + 1).collect();
    args.iter().enumerate().skip(1).find(|(i, a)| !a.starts_with("--") && !skip.contains(i)).map(|(_, a)| PathBuf::from(a))
}

fn at(root: &Path, p: PathBuf) -> PathBuf {
    if p.is_absolute() { p } else { std::env::current_dir().map(|d| d.join(&p)).unwrap_or_else(|_| root.join(p)) }
}

fn invalid(probs: Vec<Value>) -> (Outcome, Option<Value>) {
    let words = probs.iter().filter_map(|p| p.get("words").and_then(Value::as_str)).collect::<Vec<_>>().join("; ");
    (Outcome::no("invalid-scene", words), Some(json!(probs)))
}

/// Read and check a definition file: the definition, or the refusal.
fn load_def(path: &Path, cat: &Catalogue, own: &[Value]) -> Result<Value, (Outcome, Option<Value>)> {
    let def = read_json(path).map_err(|e| (Outcome::no("invalid-scene", format!("the scene file can't be read: {e}")), None))?;
    let probs = problems(&def, cat, own);
    if probs.is_empty() { Ok(def) } else { Err(invalid(probs)) }
}

fn default_out(file: &Path, def: &Value) -> PathBuf {
    let id = def.get("id").and_then(Value::as_str).unwrap_or("scene");
    file.parent().map(|p| p.join(format!("{id}.build"))).unwrap_or_else(|| PathBuf::from(format!("{id}.build")))
}

fn run(root: &Path, args: &[String]) -> (Outcome, Option<Value>) {
    let sub = args.first().map(String::as_str).unwrap_or("");
    let cat = match Catalogue::load(root) {
        Ok(c) => c,
        Err(e) => return (Outcome::no("no-library", e), None),
    };
    let mut cat = cat;
    let own = match own_items(opt(args, "--own").map(|p| at(root, PathBuf::from(p))).as_deref()) {
        Ok(o) => o,
        Err(e) => return (Outcome::no("bad-arguments", e), None),
    };
    match sub {
        "styles" => (Outcome::Done(styles_list(&cat)), None),
        "blocks" => {
            let style = opt(args, "--style").unwrap_or_else(|| "photoreal".into());
            let from = if has(args, "--no-params") {
                if cat.params.is_some() { "code" } else { "catalogue" }
            } else {
                match build_params(root, &cat) {
                    Ok(m) => {
                        cat.params = Some(m);
                        "code"
                    }
                    Err(e) => {
                        eprintln!("commons scene: the settings could not be read from the code ({e}); listing the catalogue's");
                        "catalogue"
                    }
                }
            };
            (Outcome::Done(json!({ "style": style, "params_from": from, "evani_scenes": cat.evani_scenes(), "blocks": blocks_list(&cat, &style) })), None)
        }
        "new" => {
            let Some(out) = opt(args, "--out").map(|p| at(root, PathBuf::from(p))) else { return (Outcome::no("bad-arguments", format!("scene new needs --out <file>\n{}", usage())), None) };
            if in_catalogue(root, &out) {
                return (Outcome::no("built-in", "the catalogue is read only: keep community scenes outside it"), None);
            }
            if out.exists() && !has(args, "--force") {
                return (Outcome::no("scene-exists", format!("{} is already there (--force replaces it)", out.display())), None);
            }
            let from = opt(args, "--from");
            let name = opt(args, "--name").unwrap_or_else(|| from.as_deref().map_or("My scene".into(), |f| format!("My {}", name_of(&cat, &[], f).to_lowercase())));
            let stem = out.file_name().map(|n| n.to_string_lossy().trim_end_matches(".json").trim_end_matches(".scene").to_string()).unwrap_or_default();
            let id = opt(args, "--id").unwrap_or_else(|| slugify(&stem));
            let style = opt(args, "--style").unwrap_or_else(|| DEFAULT_STYLE.into());
            let style = cat.style(&style).map_or(style, |s| s.id.clone());
            // `--style custom-<id>`: the scene's own style, exactly as a new scene
            // followed by the custom-style op (id = that whole value, a name made
            // from it) gives. The file starts in the default style and the op
            // swaps it for the id, so no catalogue style stands in for a block
            // the own style lacks: those are missing, as with the op.
            let custom_id = custom_style_arg(&cat, &style);
            let style = if custom_id.is_some() { DEFAULT_STYLE.to_string() } else { style };
            let mut def = match new_scene(&cat, &id, &name, &style, from.as_deref()) {
                Ok(d) => d,
                Err(e) => return invalid(vec![problem("format", None, e)]),
            };
            // Reference pictures, an own style and a time of day, as edits of the new scene.
            let mut ops = Vec::new();
            let source = opt(args, "--reference-source").unwrap_or_else(|| "owner upload".into());
            for r in opt_all(args, "--reference") {
                ops.push(json!({ "op": "add-reference", "path": r, "source": source }));
            }
            if let Some(c) = opt(args, "--custom-style") {
                match serde_json::from_str::<Value>(&c) {
                    Ok(Value::Object(mut m)) => {
                        if let Some(sid) = &custom_id
                            && m.get("id").and_then(Value::as_str) != Some(sid.as_str())
                        {
                            return (Outcome::no("bad-arguments", format!("--style names the own style `{sid}` but --custom-style has another id: give one of them")), None);
                        }
                        m.insert("op".into(), json!("custom-style"));
                        ops.push(Value::Object(m));
                    }
                    _ => return (Outcome::no("bad-arguments", "--custom-style takes one JSON object {id, name, description, references}"), None),
                }
            } else if let Some(sid) = &custom_id {
                ops.push(json!({ "op": "custom-style", "id": sid, "name": custom_style_name(sid) }));
            }
            if let Some(t) = opt(args, "--time") {
                ops.push(json!({ "op": "light", "time": t }));
            }
            if !ops.is_empty() {
                let base = out.parent().map(Path::to_path_buf);
                match apply_ops_in(&def, &ops, base.as_deref()) {
                    Ok((d, _, _)) => def = d,
                    Err(e) => return (Outcome::no("bad-op", e), None),
                }
            }
            let probs = problems(&def, &cat, &own);
            if !probs.is_empty() {
                return invalid(probs);
            }
            match write_atomic(&out, &def) {
                Ok(()) => (Outcome::Done(json!({ "file": out, "scene": def })), None),
                Err(e) => (Outcome::no("error", e), None),
            }
        }
        "check" | "needs" => {
            let Some(file) = file_arg(args).map(|p| at(root, p)) else { return (Outcome::no("bad-arguments", format!("scene {sub} <file>\n{}", usage())), None) };
            let def = match load_def(&file, &cat, &own) {
                Ok(d) => d,
                Err(e) => return e,
            };
            if sub == "needs" {
                return (Outcome::Done(needs_report(&def, &cat, &own)), None);
            }
            let blocks = block_report(&def, &cat, &own);
            let drawable = blocks.iter().any(|b| b["state"] != "missing");
            let missing: Vec<Value> = blocks.iter().filter(|b| b["state"] == "missing").map(|b| b["ref"].clone()).collect();
            let base = file.parent();
            let references = reference_report(def.get("references"), base);
            let style_references = reference_report(def.pointer("/custom_style/references"), base);
            let reference_problems: Vec<Value> = references.iter().chain(&style_references).filter(|r| r["state"] != "ok").map(|r| r["words"].clone()).collect();
            let (time, el, az) = light_of(&def);
            (
                Outcome::Done(json!({
                    "scene": def, "style": scene_style(&def, &cat), "light": { "time": time, "sun_elevation": el, "sun_azimuth": az },
                    "blocks": blocks, "drawable": drawable, "missing": missing, "problems": [],
                    "references": references, "style_references": style_references, "reference_problems": reference_problems,
                })),
                None,
            )
        }
        "compose" => {
            let Some(file) = file_arg(args).map(|p| at(root, p)) else { return (Outcome::no("bad-arguments", format!("scene compose <file>\n{}", usage())), None) };
            let def = match load_def(&file, &cat, &own) {
                Ok(d) => d,
                Err(e) => return e,
            };
            let out = opt(args, "--out").map(|p| at(root, PathBuf::from(p))).unwrap_or_else(|| default_out(&file, &def));
            match compose(root, &def, &cat, &own, &out, has(args, "--verify")) {
                Ok(p) => (Outcome::Done(p), None),
                Err(o) => (o, None),
            }
        }
        "edit" => {
            let Some(file) = file_arg(args).map(|p| at(root, p)) else { return (Outcome::no("bad-arguments", format!("scene edit <file> --op '<json>'\n{}", usage())), None) };
            if in_catalogue(root, &file) {
                return (Outcome::no("built-in", "the built-in Evani scenes and the catalogue are read only: start a community scene with `scene new --from <key>`"), None);
            }
            let Some(op) = opt(args, "--op") else { return (Outcome::no("bad-arguments", "scene edit needs --op '<json op or list>'"), None) };
            let ops: Vec<Value> = match serde_json::from_str::<Value>(&op) {
                Ok(Value::Array(a)) => a,
                Ok(o @ Value::Object(_)) => vec![o],
                _ => return (Outcome::no("bad-op", "--op must be one JSON op object or a list of them"), None),
            };
            let def = match load_def(&file, &cat, &own) {
                Ok(d) => d,
                Err(e) => return e,
            };
            let (next, changed, added) = match apply_ops_in(&def, &ops, file.parent()) {
                Ok(x) => x,
                Err(e) => return (Outcome::no("bad-op", e), None),
            };
            let probs = problems(&next, &cat, &own);
            if !probs.is_empty() {
                // Nothing is written when the edit would break the scene.
                return invalid(probs);
            }
            if let Err(e) = write_atomic(&file, &next) {
                return (Outcome::no("error", e), None);
            }
            let composed = if has(args, "--compose") {
                let out = opt(args, "--out").map(|p| at(root, PathBuf::from(p))).unwrap_or_else(|| default_out(&file, &next));
                match compose(root, &next, &cat, &own, &out, has(args, "--verify")) {
                    Ok(p) => p,
                    Err(o) => return (o, None),
                }
            } else {
                Value::Null
            };
            (Outcome::Done(json!({ "file": file, "changed": changed, "added": added, "scene": next, "composed": composed })), None)
        }
        _ => (Outcome::no("bad-arguments", format!("commons scene: styles | blocks | new | check | needs | compose | edit\n{}", usage())), None),
    }
}

/// `cargo xtask commons scene ...`.
pub fn cmd(root: &Path, args: &[String]) -> Result<(), String> {
    let as_json = has(args, "--json");
    let (o, probs) = run(root, args);
    let mut answer = o.json();
    if let Some(p) = probs {
        answer["refused"]["problems"] = p;
    }
    if as_json {
        if let Some(w) = o.words() {
            eprintln!("commons scene: {w}");
        }
        println!("{answer}");
    } else if o.ok() {
        println!("{}", serde_json::to_string_pretty(o.proof().unwrap_or(&Value::Null)).unwrap_or_default());
    } else {
        eprintln!("commons scene: {}", o.words().unwrap_or(""));
    }
    match o.exit_code() {
        outcome::EXIT_OK => Ok(()),
        c => std::process::exit(c),
    }
}

#[cfg(test)]
#[path = "commons_scene_tests.rs"]
mod tests;
