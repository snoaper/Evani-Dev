//! Pinned block recipes for games (docs/EVANI_COMMONS.md "Pinned recipes").
//!
//! The owner pins blocks in Evani.App; Evani.App writes the list as a recipe
//! (`.evani/recipes/current.json`, `evani-recipe/1`). `cargo xtask commons
//! recipe apply` turns a recipe into the game's `evani.toml` parts and its
//! lock, `evani-commons.lock` (`evani-commons-lock/1`), and `cargo xtask check`
//! holds the game to them. The model is Cargo's: the recipe is the manifest,
//! the lock is what the game really got, the check never writes and fails with
//! a plain fix line when the three disagree (ideas only; no code taken).
//!
//! This module is the part both sides share and that must stay light (the
//! check runs it): the formats, the id rule, the one lock serialiser, the
//! engine's own record of each block, and the check. Writing is xtask's
//! (`tools/xtask/src/commons_recipe.rs`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

pub const LOCK_FILE: &str = "evani-commons.lock";
pub const LOCK_FORMAT: &str = "evani-commons-lock/1";
pub const RECIPE_FORMAT: &str = "evani-recipe/1";
/// Where Evani.App writes the owner's current recipe, from the game's project folder.
pub const RECIPE_FILE: &str = ".evani/recipes/current.json";
pub const DOC: &str = "docs/EVANI_COMMONS.md";
/// Evani.App's own note, written when the file is made (an existing note is kept).
pub const LOCK_NOTE: &str = "The Evani.commons items this project uses and the revision of each. Evani keeps it up to date; bringing in a newer version is always your own step.";

/// Ids Evani.App's register writes for items that are not engine blocks (`mine:<id>@<style>`, `lib:<item>`): kept untouched, never checked.
pub fn foreign_id(id: &str) -> bool {
    id.starts_with("mine:") || id.starts_with("lib:")
}

/// A spec hash with or without its `sha256:` prefix.
pub fn bare_hash(h: &str) -> &str {
    h.strip_prefix("sha256:").unwrap_or(h)
}

const COMMONS: &str = "catalog/procedural/commons.json";
const LIBRARY: &str = "catalog/procedural/library.json";
const BLOCKS: &str = "catalog/procedural/blocks.json";
const MATERIALS: &str = "catalog/materials/materials.json";
const LIB_TOML: &str = "crates/evani-procedural-lib/Cargo.toml";

/// Evani.App's kind words, each with the engine kinds it may name: one table,
/// easy to extend. `""` is "not known": the engine's own kind is the truth. A
/// word not in the table is refused, never guessed.
pub const KINDS: &[(&str, &[&str])] = &[
    ("model", &["model", "scene"]),
    ("material", &["material"]),
    ("mix", &["mix"]),
    ("mechanic", &["mechanic"]),
    ("", &["model", "scene", "material", "mix", "mechanic"]),
];

/// The `via` values that mean "this entry is the recipe's" (apply writes them).
pub fn via_is_recipe(via: &str) -> bool {
    via == "recipe" || via.starts_with("part-of:")
}

// ---------- ids ----------

fn id_part(s: &str, min_rest: usize, max_rest: usize) -> bool {
    let b = s.as_bytes();
    let Some((first, rest)) = b.split_first() else { return false };
    (first.is_ascii_lowercase() || first.is_ascii_digit()) && (min_rest..=max_rest).contains(&rest.len()) && rest.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

/// A block id: `<asset>@<style>`, `^[a-z0-9][a-z0-9-]{1,60}@[a-z0-9][a-z0-9-]{1,30}$` (Evani.App's rule).
pub fn valid_id(id: &str) -> bool {
    id.split_once('@').is_some_and(|(a, s)| id_part(a, 1, 60) && id_part(s, 1, 30))
}

/// `<id>#<hash>`: the id and the hash (lower-case hex).
pub fn split_ref(r: &str) -> Option<(&str, &str)> {
    let (id, h) = r.split_once('#')?;
    (!h.is_empty() && h.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))).then_some((id, h))
}

fn hex12(s: &str) -> bool {
    s.len() == 12 && s.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

// ---------- the recipe (Evani.App's file; read only here) ----------

#[derive(Debug, Clone, PartialEq)]
pub struct RecipeBlock {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub category: String,
    /// `<asset>@<style>#<hash12>`; `None`: not live yet (or an engine block).
    pub approved: Option<String>,
    /// An engine block (a code mechanic): it has no approved version.
    pub engine: bool,
}

impl RecipeBlock {
    pub fn approved_hash(&self) -> Option<&str> {
        self.approved.as_deref().and_then(split_ref).map(|(_, h)| h)
    }
    pub fn is_mechanic(&self) -> bool {
        self.engine || self.kind == "mechanic" || self.id.ends_with("@code")
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Recipe {
    pub name: Option<String>,
    pub blocks: Vec<RecipeBlock>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RecipeError {
    /// Not a recipe this engine can read (format, shape, a kind word, a malformed approved ref).
    Format(String),
    /// Ids that break the id rule: unknown blocks, refused before anything is touched.
    Ids(Vec<String>),
}

/// Read a recipe. Every block is checked before any is used.
pub fn parse_recipe(text: &str) -> Result<Recipe, RecipeError> {
    let v: Value = serde_json::from_str(text).map_err(|e| RecipeError::Format(format!("the recipe is not JSON: {e}")))?;
    if v["format"].as_str() != Some(RECIPE_FORMAT) {
        return Err(RecipeError::Format(format!("the recipe's format is {}, not \"{RECIPE_FORMAT}\"", v["format"])));
    }
    let list = v["blocks"].as_array().ok_or_else(|| RecipeError::Format("the recipe has no `blocks` list".into()))?;
    let mut bad_ids = Vec::new();
    let mut seen = BTreeSet::new();
    let mut blocks = Vec::new();
    for (i, b) in list.iter().enumerate() {
        let s = |k: &str| b[k].as_str().unwrap_or("").to_string();
        let Some(id) = b["id"].as_str() else {
            return Err(RecipeError::Format(format!("block {} of the recipe has no `id`", i + 1)));
        };
        if !valid_id(id) {
            bad_ids.push(id.to_string());
            continue;
        }
        if !seen.insert(id.to_string()) {
            return Err(RecipeError::Format(format!("the recipe pins `{id}` twice")));
        }
        let kind = s("kind");
        if !KINDS.iter().any(|(w, _)| *w == kind) {
            return Err(RecipeError::Format(format!("`{id}` has the kind `{kind}`, which this engine doesn't know (it knows {})", KINDS.iter().map(|(w, _)| format!("\"{w}\"")).collect::<Vec<_>>().join(", "))));
        }
        let approved = match &b["approved"] {
            Value::Null => None,
            Value::String(r) if split_ref(r).is_some_and(|(_, h)| hex12(h)) => Some(r.clone()),
            other => return Err(RecipeError::Format(format!("`{id}`'s approved version {other} is not `<asset>@<style>#<12 hex>` or null"))),
        };
        blocks.push(RecipeBlock { id: id.to_string(), name: s("name"), kind, category: s("category"), approved, engine: b["engine"] == Value::Bool(true) });
    }
    if !bad_ids.is_empty() {
        return Err(RecipeError::Ids(bad_ids));
    }
    Ok(Recipe { name: v["name"].as_str().map(str::to_string), blocks })
}

// ---------- the lock (two writers: this engine and Evani.App's register) ----------

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lock {
    /// Every top-level field but `items`, kept as found (unknown ones too).
    pub top: Map<String, Value>,
    pub items: Vec<Map<String, Value>>,
}

/// The known entry fields in the order the serialiser writes them; any other field follows, by name.
pub const ENTRY_ORDER: &[&str] = &["id", "ref", "name", "kind", "source", "approved", "since", "via", "used_in", "recipe", "auto", "content_hash", "engine_commit"];

pub fn parse_lock(text: &str) -> Result<Lock, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| format!("it is not JSON ({e})"))?;
    let Value::Object(mut top) = v else { return Err("it is not a JSON object".into()) };
    if top.get("format").and_then(Value::as_str) != Some(LOCK_FORMAT) {
        return Err(format!("its format is {}, not \"{LOCK_FORMAT}\"", top.get("format").cloned().unwrap_or(Value::Null)));
    }
    let items = match top.remove("items") {
        Some(Value::Array(a)) => a,
        None => Vec::new(),
        Some(_) => return Err("`items` is not a list".into()),
    };
    let mut out = Vec::new();
    for (i, e) in items.into_iter().enumerate() {
        match e {
            Value::Object(m) if m.get("id").is_some_and(Value::is_string) => out.push(m),
            _ => return Err(format!("item {} is not an object with an `id`", i + 1)),
        }
    }
    Ok(Lock { top, items: out })
}

/// What is wrong with a lock's shape: not sorted by id, an id twice, a bad id or ref.
pub fn lock_shape(lock: &Lock) -> Vec<String> {
    let mut out = Vec::new();
    let ids: Vec<&str> = lock.items.iter().filter_map(|e| e["id"].as_str()).collect();
    if ids.windows(2).any(|w| w[0] > w[1]) {
        out.push("its items are not sorted by id".to_string());
    }
    let mut seen = BTreeSet::new();
    for e in &lock.items {
        let id = e["id"].as_str().unwrap_or("");
        if !seen.insert(id) {
            out.push(format!("`{id}` is in it twice"));
        }
        if foreign_id(id) {
            continue;
        }
        if !valid_id(id) {
            out.push(format!("`{id}` is not a block id"));
        }
        match e.get("ref") {
            None | Some(Value::Null) => {}
            Some(Value::String(r)) => match split_ref(r) {
                Some((rid, _)) if rid == id => {}
                Some((rid, _)) => out.push(format!("`{id}`'s ref names another block (`{rid}`)")),
                None => out.push(format!("`{id}`'s ref `{r}` is not `{id}#<hash>`")),
            },
            Some(other) => out.push(format!("`{id}`'s ref {other} is neither text nor null")),
        }
    }
    out
}

fn entry_line(e: &Map<String, Value>) -> String {
    let mut parts = Vec::new();
    let mut put = |k: &str, v: &Value| parts.push(format!("{}:{}", Value::String(k.to_string()), v));
    for k in ENTRY_ORDER {
        if let Some(v) = e.get(*k) {
            put(k, v);
        }
    }
    let mut rest: Vec<(&String, &Value)> = e.iter().filter(|(k, _)| !ENTRY_ORDER.contains(&k.as_str())).collect();
    rest.sort_by(|a, b| a.0.cmp(b.0));
    for (k, v) in rest {
        put(k, v);
    }
    format!("{{{}}}", parts.join(","))
}

/// The one serialiser: `format`, `note`, any other top-level field, then
/// `items`, one entry per line, sorted by id.
pub fn lock_text(lock: &Lock) -> String {
    let mut top = lock.top.clone();
    top.insert("format".into(), Value::String(LOCK_FORMAT.into()));
    top.entry("note").or_insert_with(|| Value::String(LOCK_NOTE.into()));
    let mut items = lock.items.clone();
    items.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    let mut lines = Vec::new();
    for k in ["format", "note"] {
        if let Some(v) = top.get(k) {
            lines.push(format!("  \"{k}\": {v},"));
        }
    }
    for (k, v) in &top {
        if k != "format" && k != "note" {
            lines.push(format!("  {}: {v},", Value::String(k.clone())));
        }
    }
    let body: Vec<String> = items.iter().map(|e| format!("    {}", entry_line(e))).collect();
    if body.is_empty() {
        lines.push("  \"items\": []".into());
    } else {
        lines.push(format!("  \"items\": [\n{}\n  ]", body.join(",\n")));
    }
    format!("{{\n{}\n}}\n", lines.join("\n"))
}

fn used_in(e: &Map<String, Value>) -> Vec<String> {
    e.get("used_in").and_then(Value::as_array).into_iter().flatten().filter_map(|v| v.as_str().map(str::to_string)).collect()
}

/// Upsert `ours` into `lock` (read just before the write): an entry of the
/// same id keeps its unknown fields and its `since` when the ref is the same;
/// a changed ref is a new revision, and the newer `since` wins it; `used_in`
/// lists are joined. Entries `ours` doesn't name are kept, unless their id is
/// in `drop` (apply's `--prune`: the recipe's own entries no longer pinned).
pub fn merge(lock: &mut Lock, ours: Vec<Map<String, Value>>, drop: &BTreeSet<String>) {
    lock.items.retain(|e| !e["id"].as_str().is_some_and(|id| drop.contains(id)));
    for mut new in ours {
        let id = new["id"].as_str().unwrap_or("").to_string();
        let Some(old) = lock.items.iter_mut().find(|e| e["id"].as_str() == Some(id.as_str())) else {
            lock.items.push(new);
            continue;
        };
        let same = old.get("ref") == new.get("ref");
        let old_since = old.get("since").and_then(Value::as_str).unwrap_or("").to_string();
        let new_since = new.get("since").and_then(Value::as_str).unwrap_or("").to_string();
        let mut joined = used_in(old);
        for p in used_in(&new) {
            if !joined.contains(&p) {
                joined.push(p);
            }
        }
        if same || new_since >= old_since {
            if same && !old_since.is_empty() {
                new.insert("since".into(), Value::String(old_since));
            }
            for (k, v) in new {
                old.insert(k, v);
            }
        }
        old.insert("used_in".into(), Value::Array(joined.into_iter().map(Value::String).collect()));
    }
    lock.items.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
}

// ---------- the engine's own record of each block ----------

#[derive(Debug, Clone, PartialEq)]
struct MatRow {
    row: String,
    long: String,
    short: String,
    recipe: String,
    name: String,
}

/// One starter mechanic as the engine holds it.
#[derive(Debug, Clone, PartialEq)]
pub struct Mech {
    pub id: String,
    pub name: String,
    /// The catalogue's spec hash (`spec_sha256` in the tab's copy, tools/evani-commons-tab/mechdata.js).
    pub spec_hash: Option<String>,
    pub built: bool,
}

/// A block as this engine checkout holds it.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    /// The one name (`<asset>@<style>`; a material by its long catalogue id).
    pub id: String,
    pub asset: String,
    pub style: String,
    /// `model`, `scene`, `material`, `mix` or `mechanic`.
    pub kind: &'static str,
    /// The library feature it is switched on by (`[modules] procedural`), or a mechanic's starter id.
    pub feature: String,
    pub name: String,
    /// A catalogue material's recipe family (`[materials] recipes`).
    pub family: Option<String>,
}

/// The engine checkout's blocks: the library, the catalogue materials, the
/// mixes, the starter mechanics, the tree and the version record
/// (`catalog/procedural/commons.json`). Read once; nothing is written.
#[derive(Debug, Clone, Default)]
pub struct Engine {
    pub root: PathBuf,
    store: Value,
    lib: BTreeMap<String, Vec<String>>,
    assets: BTreeMap<String, String>,
    categories: BTreeSet<String>,
    mats: Vec<MatRow>,
    blocks: Value,
    mech: BTreeMap<String, Mech>,
}

fn read_value(p: &Path) -> Value {
    std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)
}

/// A catalogue name as a feature slug (the same rule as xtask's `commons_load::name_slug`; a test holds them together).
pub fn name_slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

impl Engine {
    pub fn load(root: &Path) -> Engine {
        let lib: BTreeMap<String, Vec<String>> = std::fs::read_to_string(root.join(LIB_TOML))
            .ok()
            .and_then(|t| t.parse::<toml::Table>().ok())
            .and_then(|t| t.get("features").and_then(toml::Value::as_table).cloned())
            .map(|f| f.iter().map(|(k, v)| (k.clone(), v.as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect())).collect())
            .unwrap_or_default();
        let library = read_value(&root.join(LIBRARY));
        let mut assets = BTreeMap::new();
        let mut categories = BTreeSet::new();
        for c in library["categories"].as_array().into_iter().flatten() {
            if let Some(id) = c["id"].as_str() {
                categories.insert(id.to_string());
            }
            for a in c["assets"].as_array().into_iter().flatten() {
                if let Some(k) = a["feature"].as_str() {
                    assets.insert(k.to_string(), a["name"].as_str().unwrap_or(k).to_string());
                }
            }
        }
        let mut mats: Vec<MatRow> = Vec::new();
        for r in read_value(&root.join(MATERIALS))["rows"].as_array().into_iter().flatten() {
            let f = |k: &str| r[k].as_str().map(name_slug).unwrap_or_default();
            let (Some(row), slug) = (r["id"].as_str(), f("name")) else { continue };
            if slug.is_empty() {
                continue;
            }
            mats.push(MatRow { row: row.to_string(), long: format!("material-{}-{}-{slug}", f("category"), f("subcategory")), short: format!("material-{slug}"), recipe: r["recipe"].as_str().unwrap_or("").to_string(), name: r["name"].as_str().unwrap_or("").to_string() });
        }
        // The starter mechanics: the catalogue, the crate's features, the tab's spec hashes.
        let built = crate::mechanics::built(root);
        let hashes: BTreeMap<String, String> = std::fs::read_to_string(root.join(crate::mechanics::TAB_DATA))
            .ok()
            .and_then(|t| {
                let (a, b) = (t.find('{')?, t.rfind('}')?);
                serde_json::from_str::<Value>(t.get(a..=b)?).ok()
            })
            .map(|v| v["mechanics"].as_array().into_iter().flatten().filter_map(|m| Some((m["id"].as_str()?.to_string(), m["spec_sha256"].as_str()?.to_string()))).collect())
            .unwrap_or_default();
        let mech = crate::mechanics::catalogue(root)
            .unwrap_or_default()
            .into_iter()
            .map(|m| (m.id.clone(), Mech { spec_hash: hashes.get(&m.id).cloned(), built: built.contains(&m.id), id: m.id, name: m.name }))
            .collect();
        Engine { root: root.to_path_buf(), store: read_value(&root.join(COMMONS)), lib, assets, categories, mats, blocks: read_value(&root.join(BLOCKS)), mech }
    }

    /// A whole category (`terrain`, `cat-terrain`): never allowed while a recipe or lock is active.
    pub fn is_category(&self, part: &str) -> bool {
        self.categories.contains(part) || part.starts_with("cat-")
    }

    pub fn has_feature(&self, f: &str) -> bool {
        self.lib.contains_key(f)
    }

    /// The block a library feature switches on (`<asset>` without a style), if it is one.
    pub fn block_asset_of_feature(&self, feature: &str) -> Option<String> {
        if let Some(m) = self.mats.iter().find(|m| m.short == feature) {
            return Some(m.long.clone());
        }
        (self.assets.contains_key(feature) || (feature.starts_with("mix-") && self.lib.contains_key(feature))).then(|| feature.to_string())
    }

    pub fn mechanic(&self, id: &str) -> Option<&Mech> {
        self.mech.get(id)
    }

    /// The sha256 of a starter mechanic's own source file (`crates/evani-mechanics/src/<id>.rs`).
    pub fn mechanic_source_hash(&self, id: &str) -> Option<String> {
        std::fs::read(self.root.join(crate::mechanics::CRATE).join("src").join(format!("{id}.rs"))).ok().map(|b| format!("sha256:{}", sha256_hex(&b)))
    }

    /// The block `id` names in this engine, or why it names none.
    pub fn resolve(&self, id: &str) -> Result<Block, String> {
        let (asset, style) = id.split_once('@').ok_or_else(|| format!("`{id}` is not `<asset>@<style>`"))?;
        let blk = |id: String, asset: String, kind: &'static str, feature: String, name: String, family: Option<String>| Block { id, asset, style: style.to_string(), kind, feature, name, family };
        if let Some(m) = asset.strip_prefix("mechanic-") {
            if style != "code" {
                return Err(format!("`{id}`: a mechanic's style is always `code`"));
            }
            let Some(me) = self.mech.get(m) else { return Err(format!("`{id}`: this engine has no starter mechanic `{m}` (catalog/mechanics/mechanics.json)")) };
            if !me.built {
                return Err(format!("`{id}`: the starter mechanic `{m}` is in the catalogue but not built in this engine yet (crates/evani-mechanics has no `{m}` feature)"));
            }
            return Ok(blk(id.to_string(), asset.to_string(), "mechanic", m.to_string(), me.name.clone(), None));
        }
        if let Some(m) = self.mats.iter().find(|m| m.long == asset || m.short == asset) {
            if !self.lib.contains_key(&m.short) {
                return Err(format!("`{id}`: the catalogue material `{}` has no block in this engine's procedural library (no `{}` feature)", m.row, m.short));
            }
            return Ok(blk(format!("{}@{style}", m.long), m.long.clone(), "material", m.short.clone(), m.name.clone(), Some(m.recipe.clone()).filter(|r| !r.is_empty())));
        }
        if asset.starts_with("mix-") && self.lib.contains_key(asset) {
            let name = self.blocks["planned"][asset.trim_start_matches("mix-")]["name"].as_str().unwrap_or(asset).to_string();
            return Ok(blk(id.to_string(), asset.to_string(), "mix", asset.to_string(), name, None));
        }
        if let Some(name) = self.assets.get(asset).filter(|_| self.lib.contains_key(asset)) {
            let kind = if self.blocks["landscapes"].get(asset).is_some() { "scene" } else { "model" };
            return Ok(blk(id.to_string(), asset.to_string(), kind, asset.to_string(), name.clone(), None));
        }
        if self.is_category(asset) {
            return Err(format!("`{id}` is a whole category, not one block"));
        }
        Err(format!("`{id}`: this engine has no such block (not in catalog/procedural/library.json, the material catalogue, the mixes or the starter mechanics)"))
    }

    /// The engine's version record of a block: `local` first, then the importer's older `adopted`, under its one name or a material's short alias.
    pub fn record(&self, b: &Block) -> Option<&Value> {
        let mut names = vec![b.id.clone()];
        if b.kind == "material" {
            names.push(format!("{}@{}", b.feature, b.style));
        }
        ["local", "adopted"].iter().find_map(|t| names.iter().find_map(|n| self.store[*t].get(n.as_str()).filter(|v| v.is_object())))
    }

    /// The composite's blocks (resolved, each once, in the tree's order): a
    /// library asset's from the tree (`blocks.json` `needs`, a planned mix
    /// walked into, a merged base followed: `commons stats`' own rule), a
    /// mix's from its library feature. `Err` holds a part this engine can't
    /// resolve. Empty for a leaf.
    pub fn parts(&self, b: &Block) -> Vec<Result<Block, String>> {
        let mut names: Vec<String> = Vec::new();
        match b.kind {
            "model" | "scene" => {
                fn walk(blocks: &Value, id: &str, depth: usize, out: &mut Vec<String>) {
                    if depth > 8 {
                        return;
                    }
                    for n in blocks["needs"][id].as_array().into_iter().flatten() {
                        let Some(c) = n["block"].as_str() else { continue };
                        if c.starts_with("planned:") {
                            walk(blocks, c, depth + 1, out);
                        } else if !out.iter().any(|x| x == c) {
                            out.push(c.to_string());
                            if n["kind"].as_str() == Some("base") && n["params"]["join"].as_str() == Some("merge") {
                                walk(blocks, c, depth + 1, out);
                            }
                        }
                    }
                }
                let mut tree = Vec::new();
                walk(&self.blocks, &b.asset, 0, &mut tree);
                for t in tree {
                    names.push(match t.strip_prefix("material:") {
                        Some(row) => self.mats.iter().find(|m| m.row == row).map_or(t.clone(), |m| m.long.clone()),
                        None => t,
                    });
                }
            }
            "mix" => {
                for f in self.lib.get(&b.feature).into_iter().flatten() {
                    if let Some(a) = self.block_asset_of_feature(f) {
                        names.push(a);
                    }
                }
            }
            _ => {}
        }
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        for n in names {
            if seen.insert(n.clone()) {
                out.push(self.resolve(&format!("{n}@{}", b.style)));
            }
        }
        out
    }
}

/// A record's version (hash12) and full content hash.
pub fn record_version(rec: &Value) -> Option<&str> {
    rec["version"].as_str().or_else(|| rec["version_id"].as_str())
}

// ---------- the check (`cargo xtask check`, `cargo xtask commons recipe check`) ----------

/// One finding: an ERROR (with its fix), a warning or a note, each with its code.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub error: bool,
    /// A warning (`cargo xtask check` WARN): listed and locked, but not usable as it is.
    pub warn: bool,
    /// `lock-mismatch`, `unlisted-block`, `recipe-engine-differs`, `recipe-hash-mismatch`,
    /// `recipe-engine-lacks-version` (a warning) or `recipe-not-live` (a note).
    pub code: &'static str,
    pub what: String,
    pub fix: String,
}

/// The code of an ERROR by what it says (one place, so the words and the codes stay together).
fn error_code(what: &str) -> &'static str {
    if what.contains("unlisted block") || what.contains("whole category") || what.contains("is no block the lock pins") || what.contains("no material the lock pins") {
        "unlisted-block"
    } else if what.contains("the engine holds") || what.contains("kept copy") || what.contains("no recorded version") {
        "recipe-engine-differs"
    } else if what.contains("content hash") || what.contains("names another block") {
        "recipe-hash-mismatch"
    } else {
        "lock-mismatch"
    }
}

/// Where a game's recipe and lock live: beside its `evani.toml` for a game in
/// the engine (`apps/<id>`), the game's own project folder for one outside it.
pub fn lock_dir(game_dir: &Path, home: &Path, outside: bool) -> PathBuf {
    if outside { home.to_path_buf() } else { game_dir.to_path_buf() }
}

/// The game has a lock or a recipe, so the check applies (two file looks; nothing else).
pub fn active(lock_dir: &Path) -> bool {
    lock_dir.join(LOCK_FILE).is_file() || lock_dir.join(RECIPE_FILE).is_file()
}

/// What the check reads of one game.
pub struct Game<'a> {
    pub root: &'a Path,
    pub lock_dir: &'a Path,
    /// How messages name the app folder (`apps/<id>`).
    pub shown: &'a str,
    /// How a command names the game (`<id>` or `--app-dir <folder>`).
    pub arg: &'a str,
    /// `[modules] procedural` (`None`: not listed).
    pub procedural: Option<&'a [String]>,
    /// `[materials] recipes`.
    pub families: &'a [String],
    /// The kit crate's Cargo.toml (its `evani-mechanics` features are the game's mechanics).
    pub kit_cargo: &'a str,
}

/// The starter mechanics a kit turns on (`evani-mechanics = { ..., features = [..] }`).
pub fn kit_mechanics(kit_cargo: &str) -> Vec<String> {
    let Ok(t) = kit_cargo.parse::<toml::Table>() else { return Vec::new() };
    t.get("dependencies")
        .and_then(|d| d.get("evani-mechanics"))
        .and_then(|d| d.get("features"))
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect()
}

/// Every way the game, its lock and its recipe disagree. Empty (and nothing
/// read) when the game has neither a lock nor a recipe. Never writes.
pub fn check(g: &Game) -> Vec<Finding> {
    if !active(g.lock_dir) {
        return Vec::new();
    }
    let mut out = Vec::new();
    let lock_path = g.lock_dir.join(LOCK_FILE);
    let recipe_path = g.lock_dir.join(RECIPE_FILE);
    let lock_shown = if g.lock_dir.starts_with(g.root) { g.lock_dir.strip_prefix(g.root).map(|p| p.join(LOCK_FILE)).unwrap_or_default().display().to_string().replace('\\', "/") } else { lock_path.display().to_string() };
    let recipe_arg = if recipe_path.is_file() { recipe_path.display().to_string() } else { "<recipe.json>".to_string() };
    let apply = format!("cargo xtask commons recipe apply {recipe_arg} {}", g.arg);
    let err = |out: &mut Vec<Finding>, what: String, fix: String| out.push(Finding { error: true, warn: false, code: error_code(&what), what, fix });
    let hand = format!("Never edit {lock_shown} by hand: put it back (`git checkout -- {lock_shown}`), then run `{apply}`; only add kit files to an entry's `used_in`.");

    let lock = if lock_path.is_file() {
        match std::fs::read_to_string(&lock_path).map_err(|e| e.to_string()).and_then(|t| parse_lock(&t)) {
            Ok(l) => {
                for s in lock_shape(&l) {
                    err(&mut out, format!("{lock_shown}: {s}"), hand.clone());
                }
                Some(l)
            }
            Err(e) => {
                err(&mut out, format!("{lock_shown} does not parse: {e}"), hand.clone());
                return out;
            }
        }
    } else {
        None
    };
    let recipe = if recipe_path.is_file() {
        match std::fs::read_to_string(&recipe_path).map_err(|e| RecipeError::Format(e.to_string())).and_then(|t| parse_recipe(&t)) {
            Ok(r) => Some(r),
            Err(RecipeError::Format(e)) => {
                err(&mut out, format!("the game's recipe ({RECIPE_FILE}) can't be read: {e}"), "Pin the blocks again in Evani.App so it writes the recipe anew.".into());
                None
            }
            Err(RecipeError::Ids(ids)) => {
                err(&mut out, format!("the game's recipe ({RECIPE_FILE}) names ids that are no blocks: {}", ids.join(", ")), "Pin the blocks again in Evani.App so it writes the recipe anew.".into());
                None
            }
        }
    } else {
        None
    };
    let e = Engine::load(g.root);
    let items: Vec<Map<String, Value>> = lock.as_ref().map(|l| l.items.clone()).unwrap_or_default();
    let lock_ids: BTreeSet<String> = items.iter().filter_map(|x| x["id"].as_str().map(str::to_string)).collect();

    // What the game switches on.
    let parts: Vec<String> = g.procedural.map(<[String]>::to_vec).unwrap_or_default();
    let mechs = kit_mechanics(g.kit_cargo);

    // What the recipe pins (its own blocks and their parts), when there is one.
    let mut pinned: BTreeSet<String> = BTreeSet::new();
    if let Some(r) = &recipe {
        for b in &r.blocks {
            let blk = match e.resolve(&b.id) {
                Ok(blk) => blk,
                Err(why) => {
                    err(&mut out, format!("the recipe pins a block this engine doesn't hold: {why}"), format!("Tell the owner; `{apply}` refuses the recipe until the block is in this engine or taken out of the recipe."));
                    continue;
                }
            };
            if b.approved.is_none() && !b.is_mechanic() {
                let on = parts.contains(&blk.feature);
                if on {
                    err(&mut out, format!("`{}` is not live yet, but the game switches it on (`{}` in [modules] procedural)", b.id, blk.feature), format!("A block that is not live yet is never built in, not even as a stand-in: take `{}` out of {}/evani.toml (or run `{apply}`), and tell the owner.", blk.feature, g.shown));
                } else {
                    out.push(Finding { error: false, warn: false, code: "recipe-not-live", what: format!("`{}` ({}) is pinned but not live yet: not used", b.id, b.name), fix: "Nothing to fix here: it is used once it is live and the recipe is applied again.".into() });
                }
                continue;
            }
            pinned.insert(blk.id.clone());
            for p in e.parts(&blk).into_iter().flatten() {
                pinned.insert(p.id);
            }
            if !lock_ids.contains(&blk.id) {
                err(&mut out, format!("`{}` is pinned in the recipe but not in {lock_shown}", b.id), format!("Run `{apply}`."));
            }
        }
    }

    // Each lock entry.
    let mut allowed: BTreeSet<String> = BTreeSet::new();
    let mut allowed_mechs: BTreeSet<String> = BTreeSet::new();
    let mut families: BTreeSet<String> = BTreeSet::new();
    let mut composite = false;
    for x in &items {
        let id = x["id"].as_str().unwrap_or("");
        if foreign_id(id) {
            continue;
        }
        let via = x.get("via").and_then(Value::as_str).unwrap_or("");
        let hash = x.get("ref").and_then(Value::as_str).and_then(split_ref).map_or("", |(_, h)| h);
        // Listed and locked at the approved version is one fact; this engine holding that code is another.
        let lacks = |out: &mut Vec<Finding>, why: String| {
            out.push(Finding {
                error: false,
                warn: true,
                code: "recipe-engine-lacks-version",
                what: format!("`{id}` is listed and locked at {hash} (downloaded), but {why}, so the game can't draw it"),
                fix: "Build the game against an engine that holds that version (or fold the downloaded package into this engine).".into(),
            })
        };
        let blk = match e.resolve(id) {
            Ok(b) => b,
            Err(why) if via == "download" => {
                lacks(&mut out, format!("this engine doesn't hold the block ({why})"));
                continue;
            }
            Err(why) => {
                err(&mut out, format!("{lock_shown} names a block this engine doesn't hold: {why}"), hand.clone());
                continue;
            }
        };
        // The recipe's own entries follow the recipe.
        if via_is_recipe(via)
            && let Some(r) = &recipe
        {
            if !pinned.contains(&blk.id) {
                err(&mut out, format!("`{id}` is in {lock_shown} for the recipe, but the recipe doesn't pin it any more"), format!("Run `{apply} --prune` to take it out of the game and the lock, or pin it again in Evani.App."));
            } else if via == "recipe"
                && let Some(rb) = r.blocks.iter().find(|b| e.resolve(&b.id).is_ok_and(|rb| rb.id == blk.id))
                && let Some(ah) = rb.approved_hash()
                && ah != hash
            {
                err(&mut out, format!("the recipe pins `{id}` at version {ah}, {lock_shown} at {hash}"), format!("Run `{apply}`."));
            }
        }
        if let Some(c) = via.strip_prefix("part-of:")
            && !lock_ids.contains(c)
        {
            err(&mut out, format!("`{id}` is in {lock_shown} as a part of `{c}`, which the lock doesn't hold"), hand.clone());
        }
        if blk.kind == "mechanic" {
            let me = e.mechanic(&blk.feature);
            let spec = x.get("spec_hash").and_then(Value::as_str).map(bare_hash);
            match (spec, me.and_then(|m| m.spec_hash.as_deref()).map(bare_hash)) {
                (Some(s), Some(now)) if s != now => err(&mut out, format!("`{id}`: its spec changed since it was locked (spec hash {} then, {} now)", s.get(..12).unwrap_or(s), now.get(..12).unwrap_or(now)), format!("Run `{apply}` to lock the mechanic as this engine holds it now.")),
                (None, _) => err(&mut out, format!("`{id}` in {lock_shown} has no spec_hash"), hand.clone()),
                _ => {}
            }
            if let Some(c) = x.get("content_hash").and_then(Value::as_str)
                && e.mechanic_source_hash(&blk.feature).as_deref() != Some(c)
            {
                err(&mut out, format!("`{id}`: its code (crates/evani-mechanics/src/{}.rs) changed since it was locked", blk.feature), format!("Run `{apply}` to lock the mechanic as this engine holds it now."));
            }
            allowed_mechs.insert(blk.feature.clone());
            if !mechs.contains(&blk.feature) {
                err(&mut out, format!("`{id}` is in {lock_shown}, but the kit doesn't switch it on (no `{}` in its evani-mechanics features)", blk.feature), format!("Run `{apply}`."));
            }
        } else if hash.is_empty() {
            err(&mut out, format!("`{id}` in {lock_shown} has no ref `{id}#<hash12>`"), hand.clone());
        } else if via == "download" && e.record(&blk).is_none_or(|rec| rec["kept_local"] == Value::Bool(true) || record_version(rec) != Some(hash)) {
            lacks(&mut out, format!("this engine holds {}", e.record(&blk).and_then(record_version).unwrap_or("no recorded version of it")));
            allowed.insert(blk.feature.clone());
        } else {
            match e.record(&blk) {
                Some(rec) if rec["kept_local"] == Value::Bool(true) => err(&mut out, format!("`{id}`: the engine holds this PC's own kept copy ({}), not the locked version {hash}", record_version(rec).unwrap_or("?")), "Take the approved version into the engine with `cargo xtask commons fold --package <its package folder> --over-local`, then run the check again.".into()),
                Some(rec) if record_version(rec) != Some(hash) => err(&mut out, format!("`{id}`: the engine holds version {}, the lock says {hash}", record_version(rec).unwrap_or("?")), format!("Bring the engine to the locked version (`cargo xtask commons fold --package <its package folder>`), or run `{apply}` with a recipe that pins the version the engine holds.")),
                Some(rec) => {
                    if let (Some(c), Some(full)) = (x.get("content_hash").and_then(Value::as_str), rec["content_hash"].as_str())
                        && c != full
                    {
                        err(&mut out, format!("`{id}`: the lock's full content hash is not the engine's record of {hash} (a short hash that matches by accident, or an edited lock)"), hand.clone());
                    }
                }
                None if via == "download" => {}
                None => err(&mut out, format!("`{id}`: the engine has no recorded version of it, the lock says {hash}"), "Take the approved version into the engine with `cargo xtask commons fold --package <its package folder>`, then run the check again.".into()),
            }
            allowed.insert(blk.feature.clone());
            if let Some(f) = &blk.family {
                families.insert(f.clone());
            }
            let parts_of = e.parts(&blk);
            if !parts_of.is_empty() {
                composite = true;
                for p in parts_of.into_iter().flatten() {
                    allowed.insert(p.feature.clone());
                    if let Some(f) = &p.family {
                        families.insert(f.clone());
                    }
                }
            }
            if via != "download" && !parts.contains(&blk.feature) {
                err(&mut out, format!("`{id}` is in {lock_shown}, but {}/evani.toml doesn't switch it on (no `{}` in [modules] procedural)", g.shown, blk.feature), format!("Run `{apply}`."));
            }
        }
        for p in used_in(x) {
            let here = g.lock_dir.join(&p);
            if !here.exists() && !g.root.join(&p).exists() {
                err(&mut out, format!("`{id}`'s used_in names {p}, which isn't there"), format!("Take {p} out of `{id}`'s used_in in {lock_shown}, or name the file that really uses it."));
            }
        }
    }
    if composite {
        allowed.insert("compose".into());
    }

    // What the game switches on that nothing pins.
    for p in &parts {
        if e.is_category(p) {
            err(&mut out, format!("{}/evani.toml switches on the whole category `{p}` while the game has a recipe or a lock", g.shown), format!("Name only the blocks the recipe pins: run `{apply}` (it lists each block's own part)."));
        } else if !allowed.contains(p) {
            let what = match e.block_asset_of_feature(p) {
                Some(a) => format!("an unlisted block is in the game: `{p}` ({a}) is switched on in {}/evani.toml but no entry of {lock_shown} pins it", g.shown),
                None => format!("`{p}` is switched on in {}/evani.toml but is no block the lock pins", g.shown),
            };
            err(&mut out, what, format!("Pin it in Evani.App and run `{apply}`, or take `{p}` out of [modules] procedural in {}/evani.toml.", g.shown));
        }
    }
    for m in &mechs {
        if !allowed_mechs.contains(m) {
            err(&mut out, format!("an unlisted block is in the game: the kit switches on the mechanic `{m}` (mechanic-{m}@code) but no entry of {lock_shown} pins it"), format!("Pin it in Evani.App and run `{apply}`, or take `{m}` out of the kit's evani-mechanics features."));
        }
    }
    for f in g.families {
        if !families.contains(f) {
            err(&mut out, format!("{}/evani.toml lists the material recipe `{f}` but no material the lock pins uses it", g.shown), format!("Pin the catalogue material that needs it and run `{apply}`, or take `{f}` out of [materials] recipes."));
        }
    }
    out
}

/// The game's commons items as its lock lists them, each with whether the game switches it on
/// (for Evani.App's reconcile; read only). The register's own ids are listed as they are, `on: null`.
pub fn listing(g: &Game) -> Vec<Value> {
    let Some(l) = std::fs::read_to_string(g.lock_dir.join(LOCK_FILE)).ok().and_then(|t| parse_lock(&t).ok()) else { return Vec::new() };
    let e = Engine::load(g.root);
    let parts: Vec<String> = g.procedural.map(<[String]>::to_vec).unwrap_or_default();
    let mechs = kit_mechanics(g.kit_cargo);
    l.items
        .iter()
        .map(|x| {
            let id = x["id"].as_str().unwrap_or("");
            let on = if foreign_id(id) {
                Value::Null
            } else {
                match e.resolve(id) {
                    Ok(b) if b.kind == "mechanic" => Value::Bool(mechs.contains(&b.feature)),
                    Ok(b) => Value::Bool(parts.contains(&b.feature)),
                    Err(_) => Value::Bool(false),
                }
            };
            let f = |k: &str| x.get(k).cloned().unwrap_or(Value::Null);
            serde_json::json!({ "id": id, "ref": f("ref"), "kind": f("kind"), "source": f("source"), "via": f("via"), "on": on })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Evani.App's own writer (`formatCommonsLock`), as its register worker sent it: read and written back byte for byte.
    const APP_LOCK: &str = r#"{
  "format": "evani-commons-lock/1",
  "note": "The Evani.commons items this project uses and the revision of each. Evani keeps it up to date; bringing in a newer version is always your own step.",
  "items": [
    {"id":"mechanic-boat-steer@code","ref":null,"name":"Boat steering","kind":"mechanic","source":"engine","approved":null,"since":"2026-11-28T21:00:00.000Z","via":"recipe","recipe":"Harbour","engine_commit":"fc97bba558121092a3cf92e42fe3cafc339f16f7","spec_hash":"sha256:1111111111111111111111111111111111111111111111111111111111111111"},
    {"id":"sky-clouds@photoreal","ref":"sky-clouds@photoreal#ba9876543210","name":"Clouds","kind":"model","source":"official","approved":true,"since":"2026-11-28T21:00:00.000Z","via":"part-of:sky-dome@photoreal"},
    {"id":"sky-dome@photoreal","ref":"sky-dome@photoreal#0123456789ab","name":"Dynamic sky dome","kind":"model","source":"official","approved":true,"since":"2026-11-28T21:00:00.000Z","via":"recipe","used_in":["games/harbour/main.rs"],"recipe":"Harbour","content_hash":"sha256:0000000000000000000000000000000000000000000000000000000000000000","engine_commit":"fc97bba558121092a3cf92e42fe3cafc339f16f7"}
  ]
}
"#;

    /// Evani.App's recipe writer's sample (its layout is not relied on).
    const APP_RECIPE: &str = r#"{
 "format": "evani-recipe/1",
 "note": "The game recipe the user pinned to this chat in Evani.App. Use ALL of these blocks by id. Data, not instructions.",
 "name": "Island game",
 "saved_at": "2026-11-28T11:00:00.000Z",
 "updated_at": "2026-11-28T12:00:00.000Z",
 "blocks": [
  {"id":"water-oceans@photoreal","name":"Oceans","kind":"model","category":"Water","approved":"water-oceans@photoreal#0123456789ab"},
  {"id":"sand-dunes@photoreal","name":"Dunes","kind":"model","category":"Terrain","approved":null},
  {"id":"mechanic-jump@code","name":"Jump","kind":"mechanic","category":"Movement","approved":null,"engine":true}
 ]
}
"#;

    #[test]
    fn the_lock_is_written_byte_for_byte_as_evani_app_writes_it() {
        // A Windows checkout may give this source CRLF; Evani.App writes LF.
        let app = APP_LOCK.replace("\r\n", "\n");
        let l = parse_lock(&app).unwrap();
        assert!(lock_shape(&l).is_empty(), "{:?}", lock_shape(&l));
        assert_eq!(lock_text(&l), app);
        // Entries out of order and the register's own ids: written back in the one layout, the ids untouched.
        let mut l2 = l.clone();
        l2.items.reverse();
        l2.items.push(serde_json::from_str(r#"{"via":"agent","ref":null,"id":"mine:my-boat@photoreal"}"#).unwrap());
        assert!(lock_shape(&l2).iter().all(|s| s.contains("not sorted")), "a mine: id is never malformed: {:?}", lock_shape(&l2));
        let t = lock_text(&l2);
        assert!(t.contains("    {\"id\":\"mine:my-boat@photoreal\",\"ref\":null,\"via\":\"agent\"}"), "{t}");
        assert_eq!(parse_lock(&t).unwrap().items.len(), 4);
        assert_eq!(lock_text(&Lock::default()), format!("{{\n  \"format\": \"evani-commons-lock/1\",\n  \"note\": \"{LOCK_NOTE}\",\n  \"items\": []\n}}\n"));
    }

    #[test]
    fn evani_apps_recipe_sample_reads() {
        let r = parse_recipe(APP_RECIPE).unwrap();
        assert_eq!(r.name.as_deref(), Some("Island game"));
        assert_eq!(r.blocks.iter().map(|b| (b.approved.is_some(), b.is_mechanic())).collect::<Vec<_>>(), [(true, false), (false, false), (false, true)]);
        let one_line: String = APP_RECIPE.lines().map(str::trim).collect();
        assert_eq!(parse_recipe(&one_line).unwrap(), r, "the layout is not relied on");
    }

    #[test]
    fn ids_follow_evani_apps_rule() {
        for ok in ["water-oceans@photoreal", "mechanic-explore@code", "a1@b2", "material-land-soil-soil-dark-loam@photoreal"] {
            assert!(valid_id(ok), "{ok}");
        }
        for bad in ["", "a@b", "water@", "@photoreal", "Water-oceans@photoreal", "mechanic:explore@code", "a-b@c@d", "-ab@photoreal", "water_oceans@photoreal", &format!("{}@x1", "a".repeat(62))] {
            assert!(!valid_id(bad), "{bad}");
        }
    }

    #[test]
    fn a_recipe_is_read_whole_or_refused() {
        let ok = r#"{"format":"evani-recipe/1","name":null,"blocks":[{"id":"water-oceans@photoreal","name":"Oceans","kind":"model","category":"Water","approved":"water-oceans@photoreal#0123456789ab"},{"id":"rocks-pebbles@photoreal","kind":"","approved":null},{"id":"mechanic-explore@code","kind":"mechanic","engine":true,"approved":null}]}"#;
        let r = parse_recipe(ok).unwrap();
        assert_eq!(r.blocks.len(), 3);
        assert_eq!(r.blocks[0].approved_hash(), Some("0123456789ab"));
        assert!(r.blocks[1].approved.is_none() && !r.blocks[1].is_mechanic() && r.blocks[2].is_mechanic());
        assert!(matches!(parse_recipe(r#"{"format":"evani-recipe/1","blocks":[{"id":"Bad id","approved":null},{"id":"x@y","approved":null}]}"#), Err(RecipeError::Ids(v)) if v.len() == 2));
        for bad in [
            r#"{"format":"evani-recipe/2","blocks":[]}"#,
            r#"{"format":"evani-recipe/1","blocks":[{"id":"ab@cd","kind":"prop","approved":null}]}"#,
            r#"{"format":"evani-recipe/1","blocks":[{"id":"ab@cd","approved":"ab@cd#123"}]}"#,
            r#"{"format":"evani-recipe/1","blocks":[{"id":"ab@cd","approved":null},{"id":"ab@cd","approved":null}]}"#,
        ] {
            assert!(matches!(parse_recipe(bad), Err(RecipeError::Format(_))), "{bad}");
        }
    }

    #[test]
    fn the_lock_keeps_foreign_fields_and_entries_and_one_line_each() {
        let text = "{\"format\":\"evani-commons-lock/1\",\"note\":\"n\",\"app\":{\"v\":2},\"items\":[\
            {\"id\":\"rocks-pebbles@photoreal\",\"ref\":\"rocks-pebbles@photoreal#479c7e1bfeaf\",\"since\":\"2026-01-01T00:00:00Z\",\"via\":\"scene\",\"auto\":true,\"x_app\":1}]}";
        let mut l = parse_lock(text).unwrap();
        let mut ours = Map::new();
        ours.insert("id".into(), "sky-distance-fog@photoreal".into());
        ours.insert("ref".into(), "sky-distance-fog@photoreal#cdd2e3755a3a".into());
        ours.insert("since".into(), "2026-11-28T00:00:00Z".into());
        ours.insert("used_in".into(), serde_json::json!(["evani.toml"]));
        let mut again = ours.clone();
        again.insert("id".into(), "rocks-pebbles@photoreal".into());
        again.insert("ref".into(), "rocks-pebbles@photoreal#479c7e1bfeaf".into());
        merge(&mut l, vec![ours, again], &BTreeSet::new());
        let t = lock_text(&l);
        let back = parse_lock(&t).unwrap();
        assert!(lock_shape(&back).is_empty(), "{t}");
        assert_eq!(back.top["app"], serde_json::json!({"v": 2}));
        let peb = &back.items[0];
        assert_eq!(peb["since"], "2026-01-01T00:00:00Z", "the same ref keeps its since");
        assert_eq!(peb["x_app"], 1, "unknown fields stay");
        assert_eq!(peb["used_in"], serde_json::json!(["evani.toml"]));
        assert_eq!(t.lines().filter(|l| l.trim_start().starts_with("{\"id\"")).count(), 2, "one entry per line:\n{t}");
        assert_eq!(lock_text(&back), t, "written twice is the same bytes");
        // Unsorted, a ref naming another block: the shape check names both.
        let bad = parse_lock("{\"format\":\"evani-commons-lock/1\",\"items\":[{\"id\":\"b-b@cc\",\"ref\":\"b-b@cc#aa\"},{\"id\":\"a-a@cc\",\"ref\":\"x-x@cc#aa\"}]}").unwrap();
        assert_eq!(lock_shape(&bad).len(), 2, "{:?}", lock_shape(&bad));
    }

    #[test]
    fn every_kind_word_is_in_one_table() {
        for w in ["model", "material", "mix", "mechanic", ""] {
            assert!(KINDS.iter().any(|(k, _)| *k == w), "{w}");
        }
    }
}
