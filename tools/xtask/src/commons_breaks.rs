//! `over_local.breaks`: what taking a live version over this project's own
//! copy would break, found cheaply and without building (docs/EVANI_COMMONS.md
//! "Keep local when live can't be taken"; the evidence: columns 113 and 114,
//! `.evani/tmp/clouds-live/` and `.evani/tmp/sunmoon-live/`).
//!
//! `commons fold --package <dir> --explain` weighs every file `--over-local`
//! would write against the main branch's tip, read from git:
//!
//! - **catalogue**: entries of `catalog/procedural/library.json` (and every
//!   other catalogue file the version carries) that the live copy would drop,
//!   roll back to older content, change or add, other than the block's own
//!   (its own entry counts when another style of it shares that entry);
//! - **other-block**: blocks whose work this project's copy holds and the live
//!   copy does not (the main line's folds and imports that changed the file
//!   since the version's base, named from their records and commits), blocks
//!   built from a replaced module file (its feature gate), and blocks whose
//!   gated lines or module the live copy leaves out;
//! - **build**: what is known statically: a module a crate root leaves out that
//!   other code still uses, a public item a replaced file drops that other code
//!   still calls, a Cargo feature dropped that code still names.
//!
//! Nothing is built: an empty list means static detection found nothing, never
//! that the build passes (`--trial` builds and tests in a throwaway copy).

use crate::commons::{OverFile, git_s, git_show_pub};
use crate::commons_ids::Ids;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

pub const LIBRARY: &str = "catalog/procedural/library.json";
const RECORDS: &str = "catalog/procedural/commons.json";
const STYLES: &str = "kits/evani-kit-material-view/data/styles.json";
/// How far back the main line is read per file.
const HISTORY_N: usize = 80;
/// At most this many catalogue entries are named per file (the rest are counted).
const MAX_ENTRIES: usize = 60;
const ROOTS: &[&str] = &["lib.rs", "main.rs", "mod.rs"];
/// In a module's gate: it is compiled for tests only.
const TEST_ONLY: &str = "#test";

/// One thing taking the live copy would break.
#[derive(Debug, Clone, PartialEq)]
pub struct Break {
    /// "build" | "catalogue" | "other-block".
    pub kind: &'static str,
    /// The block, canonical: `<asset>@<style>`, or the asset alone for a
    /// catalogue entry every style of it shares.
    pub block: Option<String>,
    pub words: String,
    pub files: Vec<String>,
    pub entries: Vec<String>,
    /// "static" (read from git) or "trial" (a build in a throwaway copy).
    pub source: &'static str,
}

impl Break {
    pub fn to_json(&self) -> Value {
        // One plain sentence of at most 300 characters (what Evani.App shows on the column).
        let words = if self.words.chars().count() > 300 { format!("{}...", self.words.chars().take(297).collect::<String>()) } else { self.words.clone() };
        let mut v = json!({ "kind": self.kind, "words": words, "source": self.source });
        if let Some(b) = &self.block {
            v["block"] = json!(b);
            v["asset"] = json!(b.split_once('@').map_or(b.as_str(), |(a, _)| a));
        }
        if !self.files.is_empty() {
            v["files"] = json!(self.files);
        }
        if !self.entries.is_empty() {
            v["entries"] = json!(self.entries);
        }
        v
    }
}

/// Where the version is weighed: the main branch at its tip.
pub struct Ctx<'a> {
    pub root: &'a Path,
    pub tip: &'a str,
    pub ids: &'a Ids,
    /// The version's own block, canonical.
    pub block: &'a str,
}

/// What [`find`] answers.
pub struct Found {
    pub breaks: Vec<Break>,
    /// Per replaced file: how its base was found on the main line and the commits since.
    pub history: Vec<Value>,
}

// ---------- the library ----------

struct Entry {
    asset: String,
    value: Value,
}

/// The library's assets: `<category>/<id>` -> (asset key, the entry).
fn entries(lib: &Value) -> BTreeMap<String, Entry> {
    let mut m = BTreeMap::new();
    for c in lib["categories"].as_array().into_iter().flatten() {
        let cid = c["id"].as_str().unwrap_or("");
        for a in c["assets"].as_array().into_iter().flatten() {
            let id = a["id"].as_str().map(str::to_string).or_else(|| a["feature"].as_str().map(str::to_string)).unwrap_or_default();
            let asset = a["feature"].as_str().map_or_else(|| format!("{cid}-{id}"), str::to_string);
            let entry = format!("{cid}/{id}");
            m.insert(entry, Entry { asset, value: a.clone() });
        }
    }
    m
}

fn words_of(s: &str) -> BTreeSet<String> {
    s.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_ascii_lowercase).collect()
}

/// What is known at the tip: the library, the records, the styles.
struct Known {
    lib: BTreeMap<String, Entry>,
    /// asset key -> name.
    names: BTreeMap<String, String>,
    /// Every block a record names (canonical).
    recorded: BTreeSet<String>,
    /// round commit -> block, from the records.
    rounds: BTreeMap<String, String>,
    styles: BTreeSet<String>,
}

impl Known {
    fn at(c: &Ctx) -> Known {
        let read = |p: &str| git_show_pub(c.root, c.tip, p).and_then(|b| serde_json::from_slice::<Value>(&b).ok()).unwrap_or(Value::Null);
        let lib = entries(&read(LIBRARY));
        let mut names: BTreeMap<String, String> = lib.values().map(|e| (e.asset.clone(), e.value["name"].as_str().unwrap_or(&e.asset).to_string())).collect();
        // A catalogue material's name, under its long id.
        for r in read(crate::commons_ids::MATERIALS)["rows"].as_array().into_iter().flatten() {
            if let Some(n) = r["name"].as_str() {
                names.entry(c.ids.asset(&format!("material-{}", crate::commons_load::name_slug(n)))).or_insert_with(|| n.to_string());
            }
        }
        let store = read(RECORDS);
        let (store, _) = crate::commons_ids::canonical_store(&store, c.ids, "", crate::commons_ids::WHY);
        let mut recorded = BTreeSet::new();
        let mut rounds = BTreeMap::new();
        for t in ["local", "adopted", "versions"] {
            for (k, v) in store[t].as_object().into_iter().flatten() {
                let b = c.ids.block(k);
                if let Some(rc) = v["round_commit"].as_str() {
                    rounds.insert(rc.to_string(), b.clone());
                }
                for h in v["history"].as_array().into_iter().flatten() {
                    if let Some(rc) = h["round_commit"].as_str().or_else(|| h["adopted"]["round_commit"].as_str()) {
                        rounds.insert(rc.to_string(), b.clone());
                    }
                }
                recorded.insert(b);
            }
        }
        for m in store["merged"].as_array().into_iter().flatten() {
            if let (Some(into), Some(rc)) = (m["into"].as_str(), m["record"]["round_commit"].as_str()) {
                rounds.insert(rc.to_string(), c.ids.block(into));
            }
        }
        let mut styles: BTreeSet<String> = ["photoreal", "voxel"].iter().map(|s| s.to_string()).collect();
        for s in read(STYLES)["styles"].as_array().into_iter().flatten() {
            if let Some(short) = s["short"].as_str() {
                styles.insert(short.to_ascii_lowercase());
            }
        }
        Known { lib, names, recorded, rounds, styles }
    }

    /// A block's plain name: "Volumetric-looking clouds (voxel)".
    fn label(&self, ids: &Ids, block: &str) -> String {
        let (asset, style) = block.split_once('@').map_or((block, None), |(a, s)| (a, Some(s)));
        let name = self.names.get(asset).or_else(|| self.names.get(&ids.feature(asset))).cloned().unwrap_or_else(|| asset.to_string());
        style.map_or(name.clone(), |s| format!("{name} ({s})"))
    }

    /// An asset named by words ("dark loam soil", "volumetric-looking clouds").
    fn asset_by_words(&self, ids: &Ids, text: &str) -> Option<String> {
        let w = words_of(text);
        if w.is_empty() {
            return None;
        }
        if let Some(e) = self.lib.values().find(|e| words_of(e.value["name"].as_str().unwrap_or("")) == w) {
            return Some(ids.asset(&e.asset));
        }
        ids.short_materials().into_iter().find(|m| words_of(m.trim_start_matches("material-")) == w).map(|m| ids.asset(&m))
    }

    /// An asset named by a column branch's slug (`dynamic-sky-dome`, `soil-dark-loam`).
    fn asset_by_slug(&self, ids: &Ids, slug: &str) -> Option<String> {
        if let Some(e) = self.lib.values().find(|e| e.value["id"].as_str() == Some(slug) || e.asset == slug) {
            return Some(ids.asset(&e.asset));
        }
        let m = format!("material-{slug}");
        ids.material(&m).map(|_| ids.asset(&m))
    }

    /// The block a main-line commit's subject names, if any.
    fn subject_block(&self, ids: &Ids, subject: &str) -> Option<String> {
        for p in ["Fold: ", "Import over the local copy: ", "Import: ", "Keep local: "] {
            if let Some(rest) = subject.strip_prefix(p) {
                let tok = rest.split_whitespace().next().unwrap_or("").trim_end_matches([',', ':', ';']);
                if tok.contains('@') {
                    return Some(ids.block(tok));
                }
                // "Fold: volumetric-looking clouds, Voxel style (Asset Studio column 84) round 1"
                if let Some((name, after)) = rest.split_once(", ")
                    && let Some(style) = after.split_whitespace().next().map(str::to_ascii_lowercase).filter(|s| self.styles.contains(s))
                    && after.split_whitespace().nth(1) == Some("style")
                    && let Some(a) = self.asset_by_words(ids, name)
                {
                    return Some(format!("{a}@{style}"));
                }
            }
        }
        // "Join asset-studio/col78-dynamic-sky-dome-c7z7gnr (4e542ac0) into m1-foundation: fold: dynamic sky dome round 4"
        let rest = subject.split("asset-studio/col").nth(1)?;
        let branch = rest.split_whitespace().next()?;
        let mut parts: Vec<&str> = branch.split('-').collect();
        if parts.first().is_some_and(|n| n.chars().all(|c| c.is_ascii_digit())) {
            parts.remove(0);
        }
        if parts.last().is_some_and(|p| p.starts_with("fold") && p[4..].chars().all(|c| c.is_ascii_digit())) {
            parts.pop();
        }
        parts.pop(); // the branch's random tail
        let asset = self.asset_by_slug(ids, &parts.join("-"))?;
        let what = subject.split(": fold: ").nth(1).unwrap_or("");
        let style = what
            .split('(')
            .nth(1)
            .and_then(|s| s.split(')').next())
            .map(str::to_ascii_lowercase)
            .filter(|s| self.styles.contains(s))
            .unwrap_or_else(|| "photoreal".to_string());
        Some(format!("{asset}@{style}"))
    }

    /// The styles this project knows a block of `asset` in (always photoreal, the library's own).
    fn blocks_of(&self, asset: &str, seen: &BTreeSet<String>) -> Vec<String> {
        let mut v: BTreeSet<String> = self.recorded.iter().chain(seen.iter()).filter(|b| b.split_once('@').is_some_and(|(a, _)| a == asset)).cloned().collect();
        v.insert(format!("{asset}@photoreal"));
        v.into_iter().collect()
    }

    /// The asset a library feature (or a material's short key) names.
    fn asset_of_feature(&self, ids: &Ids, f: &str) -> Option<String> {
        if self.lib.values().any(|e| e.asset == f) || ids.material(f).is_some() {
            return Some(ids.asset(f));
        }
        None
    }
}

// ---------- git ----------

fn git_lines(root: &Path, args: &[&str]) -> Vec<String> {
    git_s(root, args).map(|t| t.lines().map(str::to_string).filter(|l| !l.is_empty()).collect()).unwrap_or_default()
}

/// `git cat-file --batch` for `<commit>:<path>` specs: each one's bytes (None: no file).
pub(crate) fn cat_files(root: &Path, specs: &[String]) -> Vec<Option<Vec<u8>>> {
    let Ok(mut child) = Command::new("git").arg("-C").arg(root).args(["cat-file", "--batch"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else {
        return specs.iter().map(|_| None).collect();
    };
    let input = specs.iter().map(|s| format!("{s}\n")).collect::<String>();
    let feed = child.stdin.take().map(|mut i| std::thread::spawn(move || i.write_all(input.as_bytes())));
    let out = child.wait_with_output().map(|o| o.stdout).unwrap_or_default();
    if let Some(f) = feed {
        let _ = f.join();
    }
    let mut res = vec![];
    let mut i = 0usize;
    for _ in specs {
        let Some(nl) = out[i.min(out.len())..].iter().position(|b| *b == b'\n') else {
            res.push(None);
            continue;
        };
        let head = String::from_utf8_lossy(&out[i..i + nl]).to_string();
        i += nl + 1;
        let f: Vec<&str> = head.split_whitespace().collect();
        match (f.get(1), f.get(2).and_then(|n| n.parse::<usize>().ok())) {
            (Some(&"blob"), Some(n)) if i + n <= out.len() => {
                res.push(Some(out[i..i + n].to_vec()));
                i += n + 1;
            }
            (Some(&"missing"), _) | (Some(&"ambiguous"), _) => res.push(None),
            (_, Some(n)) => {
                res.push(None);
                i += n + 1;
            }
            _ => res.push(None),
        }
    }
    res
}

/// The git blob id of some bytes (what `git hash-object` says, computed here: nothing is written).
pub fn blob_id(bytes: &[u8]) -> String {
    let mut h = Sha1::new();
    h.update(format!("blob {}\0", bytes.len()).as_bytes());
    h.update(bytes);
    h.hex()
}

/// Lines in one and not the other, counted with repeats.
fn line_distance(a: &[u8], b: &[u8]) -> usize {
    let mut m: BTreeMap<&[u8], i64> = BTreeMap::new();
    for l in a.split(|c| *c == b'\n') {
        *m.entry(l).or_default() += 1;
    }
    for l in b.split(|c| *c == b'\n') {
        *m.entry(l).or_default() -= 1;
    }
    m.values().map(|v| v.unsigned_abs() as usize).sum()
}

fn lf(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\r' && b.get(i + 1) == Some(&b'\n') {
            i += 1;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

// ---------- Rust and TOML, read the cheap way ----------

fn is_ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// `needle` in `text` as a whole word (the chars on either side are not part of an identifier).
fn has_word(text: &[u8], needle: &str) -> bool {
    let n = needle.as_bytes();
    if n.is_empty() || text.len() < n.len() {
        return false;
    }
    let mut i = 0;
    while i + n.len() <= text.len() {
        if &text[i..i + n.len()] == n {
            let before = i == 0 || !is_ident(text[i - 1]) || !is_ident(n[0]);
            let after = i + n.len() == text.len() || !is_ident(text[i + n.len()]) || !is_ident(n[n.len() - 1]);
            if before && after {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// The `feature = "x"` names in a cfg attribute or a line.
fn features_in(line: &str) -> Vec<String> {
    let mut out = vec![];
    let mut rest = line;
    while let Some(i) = rest.find("feature") {
        rest = &rest[i + 7..];
        let t = rest.trim_start();
        if let Some(t) = t.strip_prefix('=') {
            let t = t.trim_start();
            if let Some(t) = t.strip_prefix('"')
                && let Some(end) = t.find('"')
            {
                out.push(t[..end].to_string());
            }
        }
    }
    out
}

/// A Rust file's `mod` declarations (`mod x;`, not inline ones) with the features their cfg attributes name.
fn mods(text: &str) -> BTreeMap<String, Vec<String>> {
    let mut out = BTreeMap::new();
    let mut gate: Vec<String> = vec![];
    for l in text.lines().map(str::trim) {
        if l.starts_with("#[cfg") {
            gate.extend(features_in(l));
            // A test-only module (`#[cfg(test)]`, `all(test, ...)`): no block's shipped code.
            if l.starts_with("#[cfg(") && l.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|w| w == "test") {
                gate.push(TEST_ONLY.to_string());
            }
            continue;
        }
        if l.starts_with("#[") || l.starts_with("//") || l.is_empty() {
            continue;
        }
        let decl = l.strip_prefix("pub(crate) ").or_else(|| l.strip_prefix("pub ")).unwrap_or(l);
        if let Some(name) = decl.strip_prefix("mod ").map(str::trim).and_then(|n| n.strip_suffix(';')).map(str::trim)
            && name.bytes().all(is_ident)
        {
            out.insert(name.to_string(), std::mem::take(&mut gate));
            continue;
        }
        gate.clear();
    }
    out
}

/// A Rust file's public items (`pub fn x`, `pub struct X`, `pub(crate) const X` ...), outside `mod`s.
fn pub_items(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for l in text.lines() {
        // Only items at the file's top level: no indentation.
        if l.starts_with(' ') || l.starts_with('\t') {
            continue;
        }
        let Some(rest) = l.strip_prefix("pub(crate) ").or_else(|| l.strip_prefix("pub ")) else { continue };
        let mut toks = rest.split(|c: char| c.is_whitespace() || c == '(' || c == '<' || c == ':' || c == '{' || c == ';' || c == '=').filter(|t| !t.is_empty()).peekable();
        while let Some(t) = toks.next() {
            match t {
                "async" | "unsafe" | "extern" | "\"C\"" => continue,
                "const" if toks.peek().is_some_and(|n| *n == "fn" || *n == "unsafe") => continue,
                "fn" | "struct" | "enum" | "const" | "static" | "type" | "trait" | "union" => {
                    if let Some(n) = toks.next().map(|n| n.trim_start_matches("mut ")).filter(|n| n.bytes().all(is_ident) && !n.is_empty()) {
                        out.insert(n.to_string());
                    }
                    break;
                }
                _ => break,
            }
        }
    }
    out
}

/// The keys of a Cargo.toml's `[features]` table.
fn toml_features(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut on = false;
    for l in text.lines().map(str::trim) {
        if l.starts_with('[') {
            on = l == "[features]";
            continue;
        }
        if on && let Some((k, _)) = l.split_once('=') {
            let k = k.trim().trim_matches('"');
            if !k.is_empty() && !k.starts_with('#') && k.bytes().all(|c| is_ident(c) || c == b'-') {
                out.insert(k.to_string());
            }
        }
    }
    out
}

/// The crate a path is in: (its folder, its Rust name), from the nearest Cargo.toml above it at the tip.
fn crate_of(c: &Ctx, path: &str) -> Option<(String, String)> {
    let mut dir = path.rsplit_once('/')?.0.to_string();
    loop {
        if let Some(t) = git_show_pub(c.root, c.tip, &format!("{dir}/Cargo.toml")) {
            let text = String::from_utf8_lossy(&t);
            let name = text.lines().map(str::trim).find_map(|l| l.strip_prefix("name").map(str::trim).and_then(|r| r.strip_prefix('=')).map(|r| r.trim().trim_matches('"').to_string()))?;
            return Some((dir, name.replace('-', "_")));
        }
        dir = dir.rsplit_once('/')?.0.to_string();
    }
}

// ---------- finding ----------

struct Finder<'a> {
    c: &'a Ctx<'a>,
    k: Known,
    /// What the version writes: path -> its file (None: deleted).
    written: BTreeMap<String, Option<Vec<u8>>>,
    breaks: Vec<Break>,
    /// Blocks met in the main line's history.
    seen: BTreeSet<String>,
}

impl Finder<'_> {
    fn own_asset(&self) -> &str {
        self.c.block.split_once('@').map_or(self.c.block, |(a, _)| a)
    }

    fn push(&mut self, b: Break) {
        // One break per kind, block and words; a second file joins the first.
        if let Some(x) = self.breaks.iter_mut().find(|x| x.kind == b.kind && x.block == b.block && x.words == b.words) {
            for f in b.files {
                if !x.files.contains(&f) {
                    x.files.push(f);
                }
            }
            return;
        }
        self.breaks.push(b);
    }

    /// The paths at the tip (outside what the version writes) and in the version's own files
    /// that name any of `needles` as a whole word, in files matching `spec`.
    fn users(&self, needles: &[String], spec: &str, skip: &str) -> Vec<String> {
        if needles.is_empty() {
            return vec![];
        }
        let mut args = vec!["grep".to_string(), "-l".into(), "-w".into(), "-F".into()];
        for n in needles {
            args.push("-e".into());
            args.push(n.clone());
        }
        args.push(self.c.tip.to_string());
        args.push("--".into());
        args.push(spec.to_string());
        let a: Vec<&str> = args.iter().map(String::as_str).collect();
        let prefix = format!("{}:", self.c.tip);
        let ext = spec.rsplit('.').next().unwrap_or("");
        let mut out: Vec<String> = git_lines(self.c.root, &a).into_iter().map(|l| l.strip_prefix(&prefix).unwrap_or(&l).to_string()).filter(|p| !self.written.contains_key(p) && p != skip).collect();
        for (p, b) in &self.written {
            if p != skip && p.ends_with(&format!(".{ext}")) && let Some(b) = b && needles.iter().any(|n| has_word(b, n)) {
                out.push(p.clone());
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// The blocks a file is built for: its module's feature gate in the crate root (a block's own feature only).
    fn gated_blocks(&self, path: &str) -> Vec<String> {
        let Some((dir, stem)) = path.rsplit_once('/').and_then(|(d, f)| f.strip_suffix(".rs").map(|s| (d, s))) else { return vec![] };
        if ROOTS.contains(&format!("{stem}.rs").as_str()) {
            return vec![];
        }
        let root_file = format!("{dir}/lib.rs");
        let text = match self.written.get(&root_file) {
            Some(Some(b)) => String::from_utf8_lossy(b).to_string(),
            _ => git_show_pub(self.c.root, self.c.tip, &root_file).map(|b| String::from_utf8_lossy(&b).to_string()).unwrap_or_default(),
        };
        let gates = mods(&text);
        let mut out = vec![];
        for f in gates.get(stem).into_iter().flatten() {
            if let Some(a) = self.k.asset_of_feature(self.c.ids, f) {
                out.extend(self.k.blocks_of(&a, &self.seen));
            }
        }
        out.sort();
        out.dedup();
        out
    }

    // (a) the catalogue
    fn catalogue(&mut self, f: &OverFile) {
        let parse = |b: &Option<Vec<u8>>| b.as_deref().and_then(|b| serde_json::from_slice::<Value>(b).ok());
        let (Some(ours), theirs, base) = (parse(&f.ours), parse(&f.theirs), parse(&f.base)) else { return };
        let theirs = theirs.unwrap_or(Value::Null);
        if f.path == LIBRARY {
            self.library(&f.path, &ours, &theirs, base.as_ref());
        } else {
            self.catalogue_file(&f.path, &ours, &theirs, base.as_ref());
        }
    }

    fn library(&mut self, path: &str, ours: &Value, theirs: &Value, base: Option<&Value>) {
        let (o, t) = (entries(ours), entries(theirs));
        let b = base.map(entries);
        let own = self.own_asset().to_string();
        let diff = |x: &Value, y: &Value| -> Vec<String> {
            let ks: BTreeSet<&String> = x.as_object().into_iter().flatten().map(|(k, _)| k).chain(y.as_object().into_iter().flatten().map(|(k, _)| k)).collect();
            ks.into_iter().filter(|k| x[k.as_str()] != y[k.as_str()]).cloned().collect()
        };
        let mut named = 0usize;
        let mut more = 0usize;
        let mut add = |me: &mut Self, block: String, entry: &str, words: String| {
            if named >= MAX_ENTRIES {
                more += 1;
                return;
            }
            named += 1;
            me.push(Break { kind: "catalogue", block: Some(block), words, files: vec![path.to_string()], entries: vec![entry.to_string()], source: "static" });
        };
        for (key, e) in &o {
            let asset = self.c.ids.asset(&e.asset);
            let name = e.value["name"].as_str().unwrap_or(&e.asset).to_string();
            let Some(te) = t.get(key) else {
                if asset != own {
                    add(self, asset, key, format!("The live library file has no entry for {name} ({key}): taking it drops that block from the library"));
                }
                continue;
            };
            let fields = diff(&e.value, &te.value);
            if fields.is_empty() {
                continue;
            }
            let be = b.as_ref().and_then(|b| b.get(key));
            let (local, live): (Vec<String>, Vec<String>) = match be {
                Some(be) => (diff(&be.value, &e.value).into_iter().filter(|f| fields.contains(f)).collect(), diff(&be.value, &te.value).into_iter().filter(|f| fields.contains(f)).collect()),
                None => (fields.clone(), vec![]),
            };
            if asset == own {
                // The block's own entry: it counts only for another style of it that shares the entry.
                if local.is_empty() {
                    continue;
                }
                let others: Vec<String> = self.k.blocks_of(&own, &self.seen).into_iter().filter(|x| x != self.c.block).collect();
                for other in others {
                    let label = self.k.label(self.c.ids, &other);
                    add(self, other, key, format!("The live library file rolls back this PC's newer {} of {name} ({key}), which {label} shares", local.join(", ")));
                }
                continue;
            }
            let words = if !local.is_empty() {
                format!("The live library file rolls back this PC's newer {} of {name} ({key})", local.join(", "))
            } else if !live.is_empty() {
                format!("The live library file changes the {} of {name} ({key}), another block's entry", live.join(", "))
            } else {
                format!("The live library file differs from this PC's in the {} of {name} ({key})", fields.join(", "))
            };
            add(self, asset, key, words);
        }
        for (key, e) in &t {
            if !o.contains_key(key) && self.c.ids.asset(&e.asset) != own {
                let name = e.value["name"].as_str().unwrap_or(&e.asset).to_string();
                add(self, self.c.ids.asset(&e.asset), key, format!("The live library file adds an entry for {name} ({key}), a block this PC does not have"));
            }
        }
        if more > 0 {
            self.push(Break { kind: "catalogue", block: None, words: format!("The live library file changes {more} more entries of other blocks"), files: vec![path.to_string()], entries: vec![], source: "static" });
        }
        let top = |v: &Value| -> Vec<String> { v["categories"].as_array().into_iter().flatten().filter_map(|c| c["id"].as_str().map(str::to_string)).collect() };
        if top(ours) != top(theirs) {
            self.push(Break { kind: "catalogue", block: None, words: "The live library file has a different list of categories".into(), files: vec![path.to_string()], entries: vec![], source: "static" });
        }
    }

    /// Any other catalogue file: its entries two levels deep (an array of objects by `id`).
    fn catalogue_file(&mut self, path: &str, ours: &Value, theirs: &Value, base: Option<&Value>) {
        fn flat(v: &Value) -> BTreeMap<String, Value> {
            let mut m = BTreeMap::new();
            let kids = |v: &Value, pre: &str, m: &mut BTreeMap<String, Value>| match v {
                Value::Object(o) => {
                    for (k, x) in o {
                        m.insert(format!("{pre}{k}"), x.clone());
                    }
                }
                Value::Array(a) if a.iter().all(|x| x["id"].is_string()) && !a.is_empty() => {
                    for x in a {
                        m.insert(format!("{pre}{}", x["id"].as_str().unwrap_or("")), x.clone());
                    }
                }
                _ => {}
            };
            if let Value::Object(o) = v {
                for (k, x) in o {
                    let mut inner = BTreeMap::new();
                    kids(x, &format!("{k}/"), &mut inner);
                    if inner.is_empty() {
                        m.insert(k.clone(), x.clone());
                    } else {
                        m.extend(inner);
                    }
                }
            }
            m
        }
        let (o, t) = (flat(ours), flat(theirs));
        let b = base.map(flat);
        let own = self.own_asset().to_string();
        let mut n = 0usize;
        for (k, ov) in &o {
            let tv = t.get(k);
            if tv == Some(ov) {
                continue;
            }
            let asset = k.split('/').find_map(|seg| self.k.asset_of_feature(self.c.ids, seg));
            if asset.as_deref() == Some(own.as_str()) {
                continue;
            }
            let local = b.as_ref().is_none_or(|b| b.get(k) != Some(ov));
            let words = match (tv, local) {
                (None, _) => format!("The live copy of {path} drops `{k}`"),
                (Some(_), true) => format!("The live copy of {path} rolls back this PC's newer `{k}`"),
                (Some(_), false) => format!("The live copy of {path} changes `{k}`"),
            };
            n += 1;
            if n > MAX_ENTRIES {
                continue;
            }
            self.push(Break { kind: "catalogue", block: asset, words, files: vec![path.to_string()], entries: vec![k.clone()], source: "static" });
        }
        if n > MAX_ENTRIES {
            self.push(Break { kind: "catalogue", block: None, words: format!("The live copy of {path} changes {} more entries", n - MAX_ENTRIES), files: vec![path.to_string()], entries: vec![], source: "static" });
        }
    }

    // (b) other blocks' work in a replaced file, from the main line
    fn lost_work(&mut self, f: &OverFile) -> Value {
        let path = f.path.as_str();
        let log = git_lines(self.c.root, &["log", "--first-parent", "-n", &HISTORY_N.to_string(), "--format=%H%x1f%P%x1f%s", self.c.tip, "--", path]);
        let commits: Vec<(String, Vec<String>, String)> = log
            .iter()
            .filter_map(|l| {
                let mut p = l.splitn(3, '\u{1f}');
                Some((p.next()?.to_string(), p.next()?.split_whitespace().map(str::to_string).collect(), p.next().unwrap_or("").to_string()))
            })
            .collect();
        // Where the version's base sits on the main line: the newest commit whose copy is the
        // base (exact), else the one nearest to it line by line, else (an added file) none.
        let specs: Vec<String> = commits.iter().map(|(c, _, _)| format!("{c}:{path}")).collect();
        let copies = cat_files(self.c.root, &specs);
        let base_blob = f.base_blob.clone().or_else(|| f.base.as_deref().map(blob_id));
        let (mut cut, mut how) = (commits.len(), "unknown");
        if let Some(bb) = &base_blob
            && let Some(i) = copies.iter().position(|c| c.as_deref().map(blob_id).as_deref() == Some(bb.as_str()))
        {
            (cut, how) = (i, "exact");
        } else if let Some(base) = &f.base {
            let best = copies.iter().enumerate().filter_map(|(i, c)| c.as_deref().map(|c| (line_distance(&lf(c), base), i))).min_by_key(|(d, i)| (*d, usize::MAX - i));
            if let Some((_, i)) = best {
                (cut, how) = (i, "nearest");
            }
        } else {
            how = "added";
        }
        let mut newer = vec![];
        let mut per_block: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (commit, parents, subject) in commits.iter().take(cut) {
            let mut block = self.k.subject_block(self.c.ids, subject);
            if block.is_none()
                && parents.len() == 2
                && let (Some(p1), Some(p2)) = (parents.first(), parents.get(1))
            {
                let brought = git_lines(self.c.root, &["rev-list", "-n", "400", &format!("{p1}..{p2}")]);
                block = brought.iter().find_map(|c| self.k.rounds.get(c).cloned());
            }
            if let Some(b) = &block {
                self.seen.insert(b.clone());
                if !self.c.ids.same(b, self.c.block) {
                    per_block.entry(b.clone()).or_default().push(commit[..12.min(commit.len())].to_string());
                }
            }
            newer.push(json!({ "commit": commit, "subject": subject, "block": block }));
        }
        for (b, cs) in per_block {
            let label = self.k.label(self.c.ids, &b);
            self.push(Break {
                kind: "other-block",
                block: Some(b),
                words: format!("{label} loses its work in this PC's copy (main-line commit {}): the live copy replaces the file whole", cs.join(", ")),
                files: vec![path.to_string()],
                entries: vec![],
                source: "static",
            });
        }
        json!({ "path": path, "state": f.state, "base": how, "base_commit": commits.get(cut).map(|c| c.0.clone()), "newer": newer })
    }

    /// Blocks built from a replaced module file (its own feature gate).
    fn built_from(&mut self, f: &OverFile) {
        for b in self.gated_blocks(&f.path) {
            if self.c.ids.same(&b, self.c.block) {
                continue;
            }
            let label = self.k.label(self.c.ids, &b);
            self.push(Break {
                kind: "other-block",
                block: Some(b),
                words: format!("{label} is built from {} too, and the live copy replaces this PC's copy of it, so {label} changes as well", f.path),
                files: vec![f.path.clone()],
                entries: vec![],
                source: "static",
            });
        }
    }

    // (c) build, statically
    fn rust(&mut self, f: &OverFile) {
        let (Some(ours), Some(theirs)) = (&f.ours, &f.theirs) else { return };
        let (ours, theirs) = (String::from_utf8_lossy(ours).to_string(), String::from_utf8_lossy(theirs).to_string());
        let path = f.path.as_str();
        let Some((dir, file)) = path.rsplit_once('/') else { return };
        let stem = file.trim_end_matches(".rs");
        let is_root = ROOTS.contains(&file);
        let krate = crate_of(self.c, path);
        let cname = krate.as_ref().map_or(String::new(), |k| k.1.clone());
        // The module path of this file from the crate root: "" for a root, "x::" for src/x.rs.
        let modpath = if is_root { String::new() } else { format!("{stem}::") };
        // 1. Modules the live copy leaves out.
        let (om, tm) = (mods(&ours), mods(&theirs));
        for (m, gate) in om.iter().filter(|(m, _)| !tm.contains_key(*m)) {
            let mdir = if is_root { dir.to_string() } else { format!("{dir}/{stem}") };
            let files = [format!("{mdir}/{m}.rs"), format!("{mdir}/{m}/mod.rs")];
            let Some(mfile) = files.iter().find(|p| !matches!(self.written.get(*p), Some(None)) && (self.written.contains_key(*p) || git_show_pub(self.c.root, self.c.tip, p).is_some())) else { continue };
            if gate.iter().any(|g| g == TEST_ONLY) {
                continue;
            }
            let blocks: Vec<String> = gate.iter().filter_map(|g| self.k.asset_of_feature(self.c.ids, g)).flat_map(|a| self.k.blocks_of(&a, &self.seen)).filter(|b| !self.c.ids.same(b, self.c.block)).collect();
            let mut needles = vec![format!("crate::{modpath}{m}")];
            if !cname.is_empty() {
                needles.push(format!("{cname}::{modpath}{m}"));
            }
            let users: Vec<String> = self.users(&needles, "*.rs", path).into_iter().filter(|u| !u.starts_with(&format!("{mdir}/{m}"))).collect();
            if !users.is_empty() {
                let mut ub: Vec<String> = users.iter().flat_map(|u| self.gated_blocks(u)).filter(|b| !self.c.ids.same(b, self.c.block)).collect();
                ub.extend(blocks.iter().cloned());
                ub.sort();
                ub.dedup();
                let words = format!("The live copy of {path} leaves out `mod {m};`, but {} still use{} it, so {} would no longer build", users.join(", "), if users.len() == 1 { "s" } else { "" }, if cname.is_empty() { "its crate".to_string() } else { cname.replace('_', "-") });
                if ub.is_empty() {
                    self.push(Break { kind: "build", block: None, words: words.clone(), files: vec![path.to_string()], entries: vec![], source: "static" });
                }
                for b in ub {
                    self.push(Break { kind: "build", block: Some(b), words: words.clone(), files: vec![path.to_string()], entries: vec![], source: "static" });
                }
            }
            for b in blocks {
                let label = self.k.label(self.c.ids, &b);
                self.push(Break { kind: "other-block", block: Some(b), words: format!("{label}'s code ({mfile}) is no longer part of the build: the live copy of {path} leaves out `mod {m};`"), files: vec![path.to_string()], entries: vec![], source: "static" });
            }
        }
        // 2. Public items the live copy drops that other code still names.
        let (oi, ti) = (pub_items(&ours), pub_items(&theirs));
        let dropped: Vec<&String> = oi.iter().filter(|i| !ti.contains(*i) && !tm.contains_key(*i) && !om.contains_key(*i)).collect();
        for item in dropped {
            let mut needles = vec![format!("crate::{modpath}{item}")];
            if !modpath.is_empty() {
                needles.push(format!("{modpath}{item}"));
            }
            if !cname.is_empty() {
                needles.push(format!("{cname}::{modpath}{item}"));
            }
            let users = self.users(&needles, "*.rs", path);
            if users.is_empty() {
                continue;
            }
            let words = format!("The live copy of {path} no longer has `{}{item}`, which {} still use{}: it would no longer build", modpath, users.join(", "), if users.len() == 1 { "s" } else { "" });
            let ub: Vec<String> = users.iter().flat_map(|u| self.gated_blocks(u)).filter(|b| !self.c.ids.same(b, self.c.block)).collect::<BTreeSet<_>>().into_iter().collect();
            if ub.is_empty() {
                self.push(Break { kind: "build", block: None, words, files: vec![path.to_string()], entries: vec![], source: "static" });
            } else {
                for b in ub {
                    self.push(Break { kind: "build", block: Some(b), words: words.clone(), files: vec![path.to_string()], entries: vec![], source: "static" });
                }
            }
        }
        // 3. Lines gated by another block's feature that the live copy has none of.
        let (of, tf): (BTreeSet<String>, BTreeSet<String>) = (features_in(&ours).into_iter().collect(), features_in(&theirs).into_iter().collect());
        for feat in of.difference(&tf) {
            let Some(asset) = self.k.asset_of_feature(self.c.ids, feat) else { continue };
            for b in self.k.blocks_of(&asset, &self.seen).into_iter().filter(|b| !self.c.ids.same(b, self.c.block)) {
                let label = self.k.label(self.c.ids, &b);
                self.push(Break { kind: "other-block", block: Some(b), words: format!("{label} loses its lines in {path} (`feature = \"{feat}\"`): the live copy has none of them"), files: vec![path.to_string()], entries: vec![], source: "static" });
            }
        }
    }

    fn cargo_toml(&mut self, f: &OverFile) {
        let (Some(ours), Some(theirs)) = (&f.ours, &f.theirs) else { return };
        let (of, tf) = (toml_features(&String::from_utf8_lossy(ours)), toml_features(&String::from_utf8_lossy(theirs)));
        let dir = f.path.rsplit_once('/').map_or("", |(d, _)| d).to_string();
        let name = String::from_utf8_lossy(ours).lines().map(str::trim).find_map(|l| l.strip_prefix("name").map(str::trim).and_then(|r| r.strip_prefix('=')).map(|r| r.trim().trim_matches('"').to_string())).unwrap_or_default();
        for feat in of.difference(&tf) {
            let in_code = self.users(&[format!("feature = \"{feat}\"")], &if dir.is_empty() { "*.rs".to_string() } else { format!("{dir}/*.rs") }, &f.path);
            let in_tomls = if name.is_empty() { vec![] } else { self.users(&[format!("{name}/{feat}")], "*Cargo.toml", &f.path) };
            let users: Vec<String> = in_code.into_iter().chain(in_tomls).collect();
            let block = self.k.asset_of_feature(self.c.ids, feat).filter(|a| a != self.own_asset());
            if !users.is_empty() {
                self.push(Break {
                    kind: "build",
                    block: block.map(|a| format!("{a}@photoreal")),
                    words: format!("The live copy of {} drops the feature `{feat}`, which {} still name{}: it would no longer build", f.path, users.join(", "), if users.len() == 1 { "s" } else { "" }),
                    files: vec![f.path.clone()],
                    entries: vec![],
                    source: "static",
                });
            }
        }
    }
}

/// What taking the version's files over this project's copy at the tip would
/// break, statically. `files`: [`crate::commons::over_local_files_at`].
pub fn find(c: &Ctx, files: &[OverFile]) -> Found {
    let mut f = Finder { c, k: Known::at(c), written: files.iter().map(|x| (x.path.clone(), x.theirs.clone())).collect(), breaks: vec![], seen: BTreeSet::new() };
    let mut history = vec![];
    // History first: the blocks it meets name the styles the other checks use.
    for x in files.iter().filter(|x| x.state == "conflict" || x.state == "merges") {
        history.push(f.lost_work(x));
    }
    for x in files {
        if x.path.starts_with("catalog/") && x.path.ends_with(".json") && x.path != RECORDS {
            f.catalogue(x);
        }
        if x.path.ends_with(".rs") {
            f.rust(x);
        }
        if x.path.ends_with("/Cargo.toml") || x.path == "Cargo.toml" {
            f.cargo_toml(x);
        }
        if x.state == "conflict" || x.state == "merges" {
            f.built_from(x);
        }
    }
    // Most serious first: build, then other blocks, then the catalogue.
    let rank = |k: &str| match k {
        "build" => 0,
        "other-block" => 1,
        _ => 2,
    };
    f.breaks.sort_by_key(|b| rank(b.kind));
    Found { breaks: f.breaks, history }
}

/// `commons own-copy` (commons_own.rs): the block a commit subject names, read
/// exactly as [`block_files`] and the other-block breaks read it (read only).
pub(crate) fn subject_reader<'a>(c: &Ctx<'a>) -> impl Fn(&str) -> Option<String> + 'a {
    let k = Known::at(c);
    let ids = c.ids;
    move |s: &str| k.subject_block(ids, s)
}

/// A block's own code files at the tip: every file the main line's folds and
/// imports of it changed (named from their commit subjects), that is still
/// there, outside the catalogue, the docs and the decisions log (those change
/// for every block).
pub fn block_files(c: &Ctx, block: &str) -> Vec<String> {
    let k = Known::at(c);
    let log = git_s(c.root, &["log", "--first-parent", "-n", "3000", "--name-only", "--format=%x1e%s", c.tip]).unwrap_or_default();
    let mut files = BTreeSet::new();
    for rec in log.split('\u{1e}') {
        let mut lines = rec.lines();
        let subject = lines.next().unwrap_or("");
        if !k.subject_block(c.ids, subject).is_some_and(|b| c.ids.same(&b, block)) {
            continue;
        }
        files.extend(lines.map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("catalog/") && !l.starts_with("docs/") && *l != "DECISIONS.md").map(str::to_string));
    }
    let specs: Vec<String> = files.iter().map(|f| format!("{}:{f}", c.tip)).collect();
    let there = cat_files(c.root, &specs);
    files.into_iter().zip(there).filter(|(_, b)| b.is_some()).map(|(f, _)| f).collect()
}

/// Each file's git blob id at a commit (None: no file there).
pub fn blobs_at(root: &Path, commit: &str, files: &[String]) -> Vec<Option<String>> {
    let specs: Vec<String> = files.iter().map(|f| format!("{commit}:{f}")).collect();
    cat_files(root, &specs).into_iter().map(|b| b.as_deref().map(blob_id)).collect()
}

/// One plain sentence over the breaks.
pub fn words(breaks: &[Value], trial: Option<&Value>) -> String {
    let count = |k: &str| breaks.iter().filter(|b| b["kind"] == k).count();
    let blocks: BTreeSet<&str> = breaks.iter().filter_map(|b| b["block"].as_str()).collect();
    let trial_words = match trial {
        Some(t) if t["passed"] == json!(true) => " The trial build and tests in a throwaway copy passed.".to_string(),
        Some(t) if t["ran"] == json!(true) => " The trial build and tests in a throwaway copy failed.".to_string(),
        _ => " Nothing was built: this is what reading the files finds, not proof that the build passes.".to_string(),
    };
    if breaks.is_empty() {
        return format!("Static detection found nothing that taking the live version over this PC's copy would break.{trial_words}");
    }
    format!(
        "Taking the live version over this PC's copy would break {} thing(s): {} in the build, {} in other blocks, {} in the catalogue ({} block(s) named).{trial_words}",
        breaks.len(),
        count("build"),
        count("other-block"),
        count("catalogue"),
        blocks.len()
    )
}

// ---------- SHA-1 for git blob ids (no new dependency) ----------

struct Sha1 {
    h: [u32; 5],
    buf: Vec<u8>,
    len: u64,
}

impl Sha1 {
    fn new() -> Sha1 {
        Sha1 { h: [0x6745_2301, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476, 0xC3D2_E1F0], buf: vec![], len: 0 }
    }

    fn update(&mut self, b: &[u8]) {
        self.len += b.len() as u64;
        self.buf.extend_from_slice(b);
        let full = self.buf.len() / 64 * 64;
        let blocks: Vec<u8> = self.buf.drain(..full).collect();
        for chunk in blocks.chunks(64) {
            self.block(chunk);
        }
    }

    fn block(&mut self, chunk: &[u8]) {
        let mut w = [0u32; 80];
        for (i, word) in chunk.chunks(4).enumerate().take(16) {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = self.h;
        for (i, wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = t;
        }
        for (x, y) in self.h.iter_mut().zip([a, b, c, d, e]) {
            *x = x.wrapping_add(y);
        }
    }

    fn hex(mut self) -> String {
        let bits = self.len.wrapping_mul(8);
        let mut pad = vec![0x80u8];
        while (self.buf.len() + pad.len()) % 64 != 56 {
            pad.push(0);
        }
        pad.extend_from_slice(&bits.to_be_bytes());
        let tail: Vec<u8> = self.buf.drain(..).chain(pad).collect();
        for chunk in tail.chunks(64) {
            self.block(chunk);
        }
        self.h.iter().map(|x| format!("{x:08x}")).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blob_ids_are_gits() {
        // `printf 'hello\n' | git hash-object --stdin`, and the empty blob.
        assert_eq!(blob_id(b"hello\n"), "ce013625030ba8dba906f756967f9e9ca394464a");
        assert_eq!(blob_id(b""), "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391");
        let long = vec![b'x'; 1000];
        let mut h = Sha1::new();
        h.update(b"blob 1000\0");
        h.update(&long[..300]);
        h.update(&long[300..]);
        assert_eq!(h.hex(), blob_id(&long));
    }

    #[test]
    fn rust_is_read_the_cheap_way() {
        let root = "pub mod clock;\n#[cfg(feature = \"sky-distance-fog\")]\npub mod fog;\n#[cfg(any(feature = \"a\", feature = \"b\"))]\n#[cfg_attr(x, allow(dead_code))]\nmod both;\nmod inline {\n}\n";
        let m = mods(root);
        assert_eq!(m.get("clock"), Some(&vec![]));
        assert_eq!(m.get("fog"), Some(&vec!["sky-distance-fog".to_string()]));
        assert_eq!(m.get("both"), Some(&vec!["a".to_string(), "b".to_string()]));
        assert!(!m.contains_key("inline"));
        let items = pub_items("pub fn held(w: &World) {}\npub(crate) const X: u32 = 1;\npub const fn y() {}\npub struct S<T>;\n    pub fn inner() {}\npub use a::b;\n");
        assert_eq!(items.into_iter().collect::<Vec<_>>(), vec!["S", "X", "held", "y"]);
        assert!(has_word(b"let h = crate::clock::held(w);", "crate::clock"));
        assert!(!has_word(b"crate::clocks::x", "crate::clock"));
        assert_eq!(toml_features("[package]\nname = \"x\"\n[features]\ndefault = []\nsky-fog = [\"a\"]\n# note\n[dependencies]\nz = 1\n"), ["default", "sky-fog"].iter().map(|s| s.to_string()).collect());
        assert_eq!(line_distance(b"a\nb\nc", b"a\nc\nd"), 2);
    }
}
