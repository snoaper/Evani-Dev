//! One name per block (2026-11-25): a catalogue material has two block ids,
//! the long catalogue key `material-<category>-<subcategory>-<name>` (what
//! Evani.app's live items use) and the short library feature
//! `material-<name>`. The long one is the block's one name: every commons
//! command that reads or writes a block id or asset key resolves through
//! [`Ids`], records under the long id and accepts the short one as an alias.
//! Every other key (rocks, sky, terrain, vegetation, trees, buildings,
//! mechanics) has one name already and passes through unchanged.
//!
//! [`canonical_store`] brings a project's record (`catalog/procedural/commons.json`)
//! to one name per block: `local`, `adopted` and `versions` keyed by the long
//! id; when both ids were recorded for one block the current record is the one
//! with the higher trusted score ([`rank`]) and the other is kept, whole,
//! in the `merged` list. Nothing is ever dropped.

use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::path::Path;

/// The material catalogue in a checkout.
pub const MATERIALS: &str = "catalog/materials/materials.json";
/// The tables of the project's record that are keyed by block.
pub const TABLES: [&str; 3] = ["local", "adopted", "versions"];

/// One material row's names: (canonical asset, library feature, catalogue row id).
type Forms = (String, String, String);

/// The resolver: every spelling of a material asset key, to its one name.
#[derive(Clone, Default, Debug)]
pub struct Ids {
    forms: BTreeMap<String, Forms>,
}

impl Ids {
    /// From the material catalogue's bytes (none: no aliases, every key is itself).
    /// The same mapping as `commons_load::material_key_form`: the short form of a
    /// row wins over a long one that happens to spell the same, and the first row
    /// of a spelling wins.
    pub fn from_materials(materials: Option<&[u8]>) -> Ids {
        let mut forms = BTreeMap::new();
        let Some(mats) = materials.and_then(|m| serde_json::from_slice::<Value>(m).ok()) else { return Ids { forms } };
        let rows: Vec<&Value> = mats.get("rows").and_then(Value::as_array).into_iter().flatten().collect();
        let field = |r: &Value, k: &str| r.get(k).and_then(Value::as_str).map(crate::commons_load::name_slug).unwrap_or_default();
        let names = |r: &Value| -> Option<Forms> {
            let id = r.get("id").and_then(Value::as_str)?.to_string();
            let slug = field(r, "name");
            if slug.is_empty() {
                return None;
            }
            Some((format!("material-{}-{}-{slug}", field(r, "category"), field(r, "subcategory")), format!("material-{slug}"), id))
        };
        let all: Vec<Forms> = rows.iter().filter_map(|r| names(r)).collect();
        for f in &all {
            forms.entry(f.1.clone()).or_insert_with(|| f.clone());
        }
        for f in &all {
            forms.entry(f.0.clone()).or_insert_with(|| f.clone());
        }
        Ids { forms }
    }

    /// The resolver of a checkout (its working-tree material catalogue).
    pub fn at(root: &Path) -> Ids {
        Ids::from_materials(std::fs::read(root.join(MATERIALS)).ok().as_deref())
    }

    /// The resolver of a checkout at a commit (its material catalogue there),
    /// else the working tree's.
    pub fn at_commit(root: &Path, commit: &str) -> Ids {
        match crate::commons::git_show_pub(root, commit, MATERIALS) {
            Some(b) => Ids::from_materials(Some(&b)),
            None => Ids::at(root),
        }
    }

    fn form(&self, asset: &str) -> Option<&Forms> {
        self.forms.get(asset)
    }

    /// The asset's one name: a material's long catalogue key, else itself.
    pub fn asset(&self, asset: &str) -> String {
        self.form(asset).map_or_else(|| asset.to_string(), |f| f.0.clone())
    }

    /// The procedural library's Cargo feature for the asset: a material's short key, else itself.
    pub fn feature(&self, asset: &str) -> String {
        self.form(asset).map_or_else(|| asset.to_string(), |f| f.1.clone())
    }

    /// The catalogue material row the asset is, if it is one.
    pub fn material(&self, asset: &str) -> Option<&str> {
        self.form(asset).map(|f| f.2.as_str())
    }

    /// The asset's other spellings (a material's short key), never its one name.
    pub fn aliases(&self, asset: &str) -> Vec<String> {
        match self.form(asset) {
            Some(f) if f.1 != f.0 => vec![f.1.clone()],
            _ => vec![],
        }
    }

    /// Every spelling of the asset, its one name first.
    pub fn spellings(&self, asset: &str) -> Vec<String> {
        let mut v = vec![self.asset(asset)];
        v.extend(self.aliases(asset));
        if !v.iter().any(|s| s == asset) {
            v.push(asset.to_string());
        }
        v
    }

    /// A block's one name: `<asset>@<style>` with the asset resolved (the style
    /// is never changed). A key with no `@` is an asset.
    /// Every catalogue material's short library key (`material-<name>`).
    pub fn short_materials(&self) -> Vec<String> {
        self.forms.iter().filter(|(k, f)| **k == f.1).map(|(k, _)| k.clone()).collect()
    }

    pub fn block(&self, block: &str) -> String {
        match block.split_once('@') {
            Some((a, s)) => format!("{}@{s}", self.asset(a)),
            None => self.asset(block),
        }
    }

    /// A block's other spellings (`material-<short>@<style>`).
    pub fn block_aliases(&self, block: &str) -> Vec<String> {
        match block.split_once('@') {
            Some((a, s)) => self.aliases(a).into_iter().map(|x| format!("{x}@{s}")).collect(),
            None => self.aliases(block),
        }
    }

    /// Two spellings of one block?
    pub fn same(&self, a: &str, b: &str) -> bool {
        self.block(a) == self.block(b)
    }

    /// What every answer that names a block says about its name: the id as it
    /// was given, its one name, the library feature, and whether the given one
    /// was an alias.
    pub fn named(&self, given: &str) -> Value {
        let canonical = self.block(given);
        let asset = given.split_once('@').map_or(given, |(a, _)| a);
        json!({ "given": given, "canonical": canonical, "feature": self.feature(asset), "aliased": canonical != given })
    }

    /// `commons ids --resolve <asset or block>`: every name of it.
    pub fn resolve(&self, given: &str) -> Value {
        let (asset, style) = match given.split_once('@') {
            Some((a, s)) => (a, Some(s)),
            None => (given, None),
        };
        let with = |a: String| style.map_or_else(|| a.clone(), |s| format!("{a}@{s}"));
        let canonical = with(self.asset(asset));
        json!({
            "given": given, "canonical": canonical, "feature": self.feature(asset),
            "aliases": self.aliases(asset).into_iter().map(with).collect::<Vec<_>>(),
            "aliased": canonical != given, "material": self.material(asset),
        })
    }

    /// Every entry of a record table (`local`, `adopted`, `versions`) that is
    /// this block under any of its names, its one name first.
    pub fn entries<'a>(&self, table: &'a Value, block: &str) -> Vec<(&'a String, &'a Value)> {
        let c = self.block(block);
        let mut v: Vec<(&String, &Value)> = table.as_object().into_iter().flatten().filter(|(k, _)| self.block(k) == c).collect();
        v.sort_by_key(|(k, _)| **k != c);
        v
    }
}

/// How a record ranks against another record of the same block: its trusted
/// score (`score.total`), then its stars, then its time. The higher is current.
pub fn rank(e: &Value) -> (f64, f64, String) {
    let s = &e["score"];
    let total = s["total"].as_f64().unwrap_or(-1.0);
    let stars = s["stars"].as_f64().or_else(|| e["server_score"].as_f64()).or_else(|| s.as_f64()).unwrap_or(-1.0);
    let at = e["at"].as_str().or_else(|| e["adopted_at"].as_str()).unwrap_or("").to_string();
    (total, stars, at)
}

/// A `versions` entry ranks by its current version's adopted record.
fn rank_in(table: &str, e: &Value) -> (f64, f64, String) {
    if table != "versions" {
        return rank(e);
    }
    let cur = e["current"].as_str();
    let h = e["history"].as_array().into_iter().flatten().find(|v| cur.is_some() && v["id"].as_str() == cur);
    h.map_or((-1.0, -1.0, String::new()), |v| rank(&v["adopted"]))
}

fn better(table: &str, a: &Value, b: &Value) -> bool {
    let (x, y) = (rank_in(table, a), rank_in(table, b));
    x.0.total_cmp(&y.0).then(x.1.total_cmp(&y.1)).then(x.2.cmp(&y.2)).is_gt()
}

/// One block's records in one table brought to one name: (the table's new
/// entries for it, the changes, the records moved to `merged`). `only`: the
/// block to settle (None: every block).
/// What [`settle_table`] answers.
type Settled = (Map<String, Value>, Vec<Value>, Vec<(String, Value)>);

fn settle_table(table: &str, t: &Map<String, Value>, ids: &Ids, only: Option<&str>) -> Settled {
    let mut groups: BTreeMap<String, Vec<(&String, &Value)>> = BTreeMap::new();
    for (k, v) in t {
        groups.entry(ids.block(k)).or_default().push((k, v));
    }
    let (mut out, mut changes, mut moved) = (Map::new(), vec![], vec![]);
    for (c, mut g) in groups {
        if only.is_some_and(|o| ids.block(o) != c) || (g.len() == 1 && *g[0].0 == c) {
            for (k, v) in g {
                out.insert(k.clone(), v.clone());
            }
            continue;
        }
        // The current record first: the best ranked, then the one already under the one name.
        g.sort_by(|a, b| {
            if better(table, a.1, b.1) {
                std::cmp::Ordering::Less
            } else if better(table, b.1, a.1) {
                std::cmp::Ordering::Greater
            } else {
                (*a.0 != c).cmp(&(*b.0 != c))
            }
        });
        let (wk, wv) = g[0];
        out.insert(c.clone(), wv.clone());
        let version = |v: &Value| v["version"].as_str().or_else(|| v["version_id"].as_str()).or_else(|| v["current"].as_str()).map(str::to_string);
        if *wk != c {
            changes.push(json!({ "table": table, "action": "renamed", "from": wk, "to": c, "version": version(wv) }));
        }
        for (k, v) in g.into_iter().skip(1) {
            changes.push(json!({ "table": table, "action": "merged", "from": k, "into": c, "version": version(v), "current": version(wv) }));
            moved.push((k.clone(), v.clone()));
        }
    }
    (out, changes, moved)
}

/// The project's record with every block (or, with `only`, one block) under
/// its one name: (the new record, what changed). A block recorded under two
/// names keeps the better-ranked record as current; the other is appended,
/// whole, to `merged` as `{ block, into, table, record, at, why }`. Running it
/// on its own answer changes nothing.
pub fn settle(store: &Value, ids: &Ids, only: Option<&str>, at: &str, why: &str) -> (Value, Vec<Value>) {
    let mut out = store.clone();
    let mut changes = vec![];
    let mut merged: Vec<Value> = store["merged"].as_array().cloned().unwrap_or_default();
    for table in TABLES {
        let Some(t) = store[table].as_object() else { continue };
        let (nt, ch, moved) = settle_table(table, t, ids, only);
        if ch.is_empty() {
            continue;
        }
        out[table] = Value::Object(nt);
        changes.extend(ch);
        for (k, v) in moved {
            let rec = json!({ "block": k, "into": ids.block(&k), "table": table, "record": v, "at": at, "why": why });
            let same = |m: &Value| m["block"] == rec["block"] && m["table"] == rec["table"] && m["record"] == rec["record"];
            if !merged.iter().any(same) {
                merged.push(rec);
            }
        }
    }
    if !merged.is_empty() && out.is_object() {
        out["merged"] = Value::Array(merged);
    }
    (out, changes)
}

/// Before a writer (a fold, an import) records `block` under its one name: every
/// record of it still under an alias goes to `merged`, whole, so the record the
/// writer then puts under the one name is the block's only one (the writer's
/// record is current whatever the alias scored). The changes, as [`settle`]'s.
pub fn retire_aliases(store: &mut Value, ids: &Ids, block: &str, at: &str, why: &str) -> Vec<Value> {
    let c = ids.block(block);
    let mut changes = vec![];
    let mut merged: Vec<Value> = store["merged"].as_array().cloned().unwrap_or_default();
    for table in TABLES {
        let Some(t) = store.get_mut(table).and_then(Value::as_object_mut) else { continue };
        let gone: Vec<String> = t.keys().filter(|k| **k != c && ids.block(k) == c).cloned().collect();
        for k in gone {
            let Some(v) = t.remove(&k) else { continue };
            let version = v["version"].as_str().or_else(|| v["version_id"].as_str()).or_else(|| v["current"].as_str()).map(str::to_string);
            changes.push(json!({ "table": table, "action": "merged", "from": k, "into": c, "version": version }));
            let rec = json!({ "block": k, "into": c, "table": table, "record": v, "at": at, "why": why });
            if !merged.iter().any(|m| m["block"] == rec["block"] && m["table"] == rec["table"] && m["record"] == rec["record"]) {
                merged.push(rec);
            }
        }
    }
    if !changes.is_empty() {
        store["merged"] = Value::Array(merged);
    }
    changes
}

/// [`settle`] for every block: what a reader of the record works from, and
/// what `commons ids migrate` writes.
pub fn canonical_store(store: &Value, ids: &Ids, at: &str, why: &str) -> (Value, Vec<Value>) {
    settle(store, ids, None, at, why)
}

/// Why a migration or a write moved a record (the `merged` entry's `why`).
pub const WHY: &str = "one name per block: the short library id is an alias of the long catalogue id (cargo xtask commons ids)";

#[cfg(test)]
mod tests {
    use super::*;

    const MATS: &str = include_str!("../../../catalog/materials/materials.json");
    const SNOW_LONG: &str = "material-land-snow-ice-ground-snow-fresh-powder";
    const SNOW_SHORT: &str = "material-snow-fresh-powder";

    fn ids() -> Ids {
        Ids::from_materials(Some(MATS.as_bytes()))
    }

    #[test]
    fn a_material_resolves_both_ways_to_its_long_id() {
        let i = ids();
        for given in [SNOW_LONG, SNOW_SHORT] {
            assert_eq!(i.asset(given), SNOW_LONG);
            assert_eq!(i.feature(given), SNOW_SHORT);
            assert_eq!(i.material(given), Some("ground.snow.fresh"));
            assert_eq!(i.block(&format!("{given}@photoreal")), format!("{SNOW_LONG}@photoreal"));
        }
        assert!(i.same(&format!("{SNOW_SHORT}@photoreal"), &format!("{SNOW_LONG}@photoreal")));
        assert!(!i.same(&format!("{SNOW_SHORT}@photoreal"), &format!("{SNOW_LONG}@voxel")), "the style is never changed");
        let n = i.named(&format!("{SNOW_SHORT}@photoreal"));
        assert_eq!((n["canonical"].as_str(), n["feature"].as_str(), n["aliased"].as_bool()), (Some(&*format!("{SNOW_LONG}@photoreal")), Some(SNOW_SHORT), Some(true)));
        assert_eq!(i.named(&format!("{SNOW_LONG}@photoreal"))["aliased"], false);
        let r = i.resolve(SNOW_SHORT);
        assert_eq!((r["canonical"].as_str(), r["aliases"][0].as_str()), (Some(SNOW_LONG), Some(SNOW_SHORT)));
        // The trap the investigation found: two different materials, two different names.
        assert_ne!(i.asset("material-pine-needles"), i.asset("material-needles-pine"));
    }

    #[test]
    fn every_catalogue_material_agrees_with_the_load_plans_mapping() {
        let i = ids();
        let mats: Value = serde_json::from_str(MATS).unwrap();
        let mut n = 0;
        for r in mats["rows"].as_array().unwrap() {
            let short = format!("material-{}", crate::commons_load::name_slug(r["name"].as_str().unwrap()));
            let long = i.asset(&short);
            let (id, s) = crate::commons_load::material_key_form(MATS.as_bytes(), &long).unwrap();
            assert_eq!((i.material(&long), i.feature(&long)), (Some(id.as_str()), s.clone()), "{long}");
            assert_eq!(i.asset(&long), long, "the long id is its own one name");
            assert!(long.len() <= 80, "{long} is longer than a package key may be");
            n += 1;
        }
        assert!(n > 1000);
    }

    #[test]
    fn ids_without_a_pair_pass_through_unchanged() {
        let i = ids();
        for k in ["rocks-pebbles", "sky-distance-fog", "terrain-flat-terrain", "vegetation-moss-patches", "trees-pine-trees", "buildings-apartment-buildings", "mechanic-cards", "material-no-such-thing", "mix-turf", ""] {
            assert_eq!(i.asset(k), k);
            assert_eq!(i.feature(k), k);
            assert!(i.aliases(k).is_empty(), "{k}");
            assert_eq!(i.block(&format!("{k}@voxel")), format!("{k}@voxel"));
            assert_eq!(i.named(&format!("{k}@photoreal"))["aliased"], false);
        }
        // No catalogue: nothing has an alias.
        assert_eq!(Ids::default().asset(SNOW_SHORT), SNOW_SHORT);
    }

    fn snow_store() -> Value {
        json!({
            "format": "evani-commons-adopted/1", "adopted": {},
            "local": {
                "material-land-snow-ice-ground-snow-fresh-powder@photoreal": { "version": "ff5941277e89", "round": "r76", "score": { "stars": 3, "total": 57.8 }, "at": "2026-11-24T20:42:30Z", "source": "fold" },
                "material-snow-fresh-powder@photoreal": { "version": "5f0870ac97c3", "round": "r112", "score": { "stars": 2.5, "total": 52.8 }, "at": "2026-11-25T00:26:01Z", "source": "fold" },
                "rocks-pebbles@photoreal": { "version": "479c7e1bfeaf", "score": { "stars": 4 } }
            }
        })
    }

    #[test]
    fn a_double_record_keeps_the_higher_score_and_moves_the_other_to_merged() {
        let (s, ch) = canonical_store(&snow_store(), &ids(), "2026-11-25T12:00:00Z", WHY);
        let local = s["local"].as_object().unwrap();
        assert_eq!(local.len(), 2, "{s:#}");
        assert_eq!(s["local"][format!("{SNOW_LONG}@photoreal")]["version"], "ff5941277e89");
        assert_eq!(s["local"]["rocks-pebbles@photoreal"], snow_store()["local"]["rocks-pebbles@photoreal"], "other blocks untouched");
        assert_eq!(ch.len(), 1, "{ch:#?}");
        assert_eq!((ch[0]["action"].as_str(), ch[0]["version"].as_str(), ch[0]["current"].as_str()), (Some("merged"), Some("5f0870ac97c3"), Some("ff5941277e89")));
        let m = s["merged"].as_array().unwrap();
        assert_eq!((m.len(), m[0]["block"].as_str(), m[0]["record"]["version"].as_str()), (1, Some(&*format!("{SNOW_SHORT}@photoreal")), Some("5f0870ac97c3")));
        // Idempotent: the answer settled again changes nothing.
        let (again, ch2) = canonical_store(&s, &ids(), "2026-11-26T00:00:00Z", WHY);
        assert!(ch2.is_empty(), "{ch2:#?}");
        assert_eq!(again, s);
    }

    #[test]
    fn a_short_only_record_is_renamed_and_the_better_alias_wins() {
        let i = ids();
        let only_short = json!({ "local": { "material-snow-fresh-powder@photoreal": { "version": "aaa", "score": { "total": 40 } } } });
        let (s, ch) = canonical_store(&only_short, &i, "t", WHY);
        assert_eq!(s["local"][format!("{SNOW_LONG}@photoreal")]["version"], "aaa");
        assert!(s.get("merged").is_none(), "a rename merges nothing");
        assert_eq!(ch[0]["action"], "renamed");
        // When the short one scored higher, it becomes current under the long name.
        let mut st = snow_store();
        st["local"]["material-snow-fresh-powder@photoreal"]["score"]["total"] = json!(70.0);
        let (s, _) = canonical_store(&st, &i, "t", WHY);
        assert_eq!(s["local"][format!("{SNOW_LONG}@photoreal")]["version"], "5f0870ac97c3");
        assert_eq!(s["merged"][0]["record"]["version"], "ff5941277e89");
        assert_eq!(s["merged"][0]["block"], format!("{SNOW_LONG}@photoreal"));
        // settle with `only` leaves every other block as it was.
        let (s, ch) = settle(&snow_store(), &i, Some("rocks-pebbles@photoreal"), "t", WHY);
        assert!(ch.is_empty());
        assert_eq!(s, snow_store());
    }
}
