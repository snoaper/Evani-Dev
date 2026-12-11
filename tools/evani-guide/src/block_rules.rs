//! The decomposition rules for the building-block trees
//! (`catalog/procedural/blocks.json` `rules`; DECISIONS.md "Building-block
//! trees: decomposition rules"; docs/ASSET_STUDIO_GUIDE.md "Building blocks").
//!
//! The same check as tools/procedural/block_rules.mjs, which the generator
//! (tools/procedural/gen_blocks.mjs) runs before it writes the tab's and the
//! engine's copies. Here `cargo xtask check` runs it over the whole
//! catalogue, so a tree that breaks a rule fails the gate even when nobody
//! ran the generator. Both sides run the shared cases in
//! tools/procedural/fixtures/block-rules-cases.json and must give the same
//! lines, so they can't drift apart.
//!
//! One plain line per broken rule, each starting with the rule's id:
//! - R1 one subject per block (a family of like things is listed in `families`).
//! - R2 a link is a true part, never an order of work (a weather scene may wet
//!   or cover its own ground; any other sky block is made of sky blocks only;
//!   a movable prop, a block of a category in `props.categories`, is never a
//!   part of anything outside its category).
//! - R3 a material is always a leaf.
//! - R4 a mix (`planned:<id>`) has two or more parts; no two mixes are the same.
//! - R5 shared, never copied.
//! - R6 every scene is built the same way (its ground, and outdoors its sky and fog).
//! - R7 no orphans: every block is reached from a scene.
//! - R8 the graph is sound: every id exists, every link has its why and kind, no cycles.
//! - R9 framing follows the role: a scene from the player's view, every other block alone;
//!   an asset marked `single_block` is never a scene.
//! - R10 a target description names only its own subject and its listed parts.
//! - R11 every block can be built: an asset or material is a catalogue entry
//!   the tab can make a column for; a mix has no generator of its own and is
//!   built as an assembly of its parts, so its parts must be buildable.
//!
//! R8 here covers ids, whys, kinds, self links and cycles; a link's params
//! are checked by gen_blocks.mjs `checkEdge` (and the engine's own table
//! tests in crates/evani-procedural-lib).

use serde_json::{Map, Value};
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

const MATERIAL: &str = "material:";
const PLANNED: &str = "planned:";
/// A new block (`new:<id>`): found in a scene's reference, not started, its catalogue entry in blocks.json `new_blocks`.
const NEW: &str = "new:";
/// Where a scene is: under the sky, or closed in (a cave).
pub const SETTINGS: [&str; 2] = ["outdoor", "enclosed"];
/// The link kinds (how a block feeds its parent).
pub const EDGE_KINDS: [&str; 3] = ["layer", "scatter", "base"];
/// The rules this module checks, in order.
pub const RULE_IDS: [&str; 11] = ["R1", "R2", "R3", "R4", "R5", "R6", "R7", "R8", "R9", "R10", "R11"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Asset,
    Material,
    Planned,
    New,
}

fn kind_of(id: &str) -> Kind {
    if id.starts_with(MATERIAL) {
        Kind::Material
    } else if id.starts_with(PLANNED) {
        Kind::Planned
    } else if id.starts_with(NEW) {
        Kind::New
    } else {
        Kind::Asset
    }
}

/// A library asset as the rules see it.
struct Asset {
    cat: String,
    name: String,
    cls: String,
    staging: String,
    /// library.json `single_block`: why it is one block and never a scene ("" when unmarked).
    single: String,
}

fn obj_of(v: Option<&Value>) -> Option<&Map<String, Value>> {
    v.and_then(Value::as_object)
}

fn field<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.as_object().and_then(|o| o.get(key))
}

/// A non-empty string field.
fn text<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    field(v, key).and_then(Value::as_str).filter(|s| !s.is_empty())
}

/// JavaScript's truthiness, for the few places the two sides must agree on it.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// The words of a text: lower-case runs of the letters a to z.
pub fn words_of(text: &str) -> Vec<String> {
    text.to_lowercase().split(|c: char| !c.is_ascii_lowercase()).filter(|w| !w.is_empty()).map(str::to_owned).collect()
}

/// Does `word` match the term? `grass*` matches every word that starts with
/// `grass`; `sun` only `sun`.
pub fn term_hits(term: &str, word: &str) -> bool {
    term.strip_suffix('*').map_or(word == term, |stem| word.starts_with(stem))
}

/// Does a name join two things ("and", "with", `&`, `+`)?
fn joins_two(name: &str) -> bool {
    name.contains(['&', '+']) || name.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).any(|w| w.eq_ignore_ascii_case("and") || w.eq_ignore_ascii_case("with"))
}

/// The four catalogue files, read once.
struct Trees<'a> {
    needs: Option<&'a Map<String, Value>>,
    lands: Option<&'a Map<String, Value>>,
    planned: Option<&'a Map<String, Value>>,
    /// blocks.json `new_blocks`: the not-started blocks found in scene references (name, category, kind).
    new_blocks: Option<&'a Map<String, Value>>,
    /// Library assets by key, with the order they are listed in.
    assets: HashMap<String, Asset>,
    asset_order: Vec<String>,
    /// Catalogue material names by id, with the order they are listed in.
    mat_names: HashMap<String, String>,
    mat_order: Vec<String>,
    /// Catalogue material categories by id ("" when a row has none).
    mat_cats: HashMap<String, String>,
    sky: String,
    fog: String,
    sky_cat: String,
    /// Movable props (R2): the library categories in blocks.json `props.categories` (vehicles).
    props: BTreeSet<String>,
}

impl<'a> Trees<'a> {
    fn new(blocks: &'a Value, library: &Value, materials: &Value) -> Self {
        let mut assets = HashMap::new();
        let mut asset_order = Vec::new();
        for c in field(library, "categories").and_then(Value::as_array).into_iter().flatten() {
            let cat = text(c, "id").unwrap_or_default();
            for a in field(c, "assets").and_then(Value::as_array).into_iter().flatten() {
                let key = format!("{cat}-{}", text(a, "id").unwrap_or_default());
                let cls = text(a, "ref_class").or_else(|| text(c, "ref_class")).unwrap_or("object");
                let asset = Asset { cat: cat.to_owned(), name: text(a, "name").unwrap_or_default().to_owned(), cls: cls.to_owned(), staging: text(a, "staging").unwrap_or_default().to_owned(), single: text(a, "single_block").unwrap_or_default().to_owned() };
                if assets.insert(key.clone(), asset).is_none() {
                    asset_order.push(key);
                }
            }
        }
        let mut mat_names = HashMap::new();
        let mut mat_order = Vec::new();
        let mut mat_cats = HashMap::new();
        for r in field(materials, "rows").and_then(Value::as_array).into_iter().flatten() {
            if let Some(id) = text(r, "id") {
                mat_cats.insert(id.to_owned(), text(r, "category").unwrap_or_default().to_owned());
                if mat_names.insert(id.to_owned(), text(r, "name").unwrap_or_default().to_owned()).is_none() {
                    mat_order.push(id.to_owned());
                }
            }
        }
        let atm = field(blocks, "atmosphere");
        let sky = atm.and_then(|a| text(a, "sky")).unwrap_or_default().to_owned();
        let fog = atm.and_then(|a| text(a, "fog")).unwrap_or_default().to_owned();
        let sky_cat = assets.get(&sky).map(|a| a.cat.clone()).filter(|c| !c.is_empty()).unwrap_or_else(|| "sky".to_owned());
        let props = field(blocks, "props").and_then(|p| field(p, "categories")).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).filter(|c| !c.is_empty()).map(str::to_owned).collect();
        Self { needs: obj_of(field(blocks, "needs")), lands: obj_of(field(blocks, "landscapes")), planned: obj_of(field(blocks, "planned")), new_blocks: obj_of(field(blocks, "new_blocks")), assets, asset_order, mat_names, mat_order, mat_cats, sky, fog, sky_cat, props }
    }

    /// A block's name, or its id when it has none.
    fn name_of(&self, id: &str) -> String {
        let name = match kind_of(id) {
            Kind::Material => self.mat_names.get(&id[MATERIAL.len()..]).map(String::as_str),
            Kind::Planned => self.planned.and_then(|p| p.get(&id[PLANNED.len()..])).and_then(|p| text(p, "name")),
            Kind::New => self.new_entry(id).and_then(|p| text(p, "name")),
            Kind::Asset => self.assets.get(id).map(|a| a.name.as_str()),
        };
        name.filter(|n| !n.is_empty()).unwrap_or(id).to_owned()
    }

    /// `Name (id)`, or the id alone when it has no name.
    fn label(&self, id: &str) -> String {
        let name = self.name_of(id);
        if name == id {
            name
        } else {
            format!("{name} ({id})")
        }
    }

    /// Does the id name a block (a library asset, a catalogue material or a planned mix with a name)?
    fn resolves(&self, id: &str) -> bool {
        match kind_of(id) {
            Kind::Material => self.mat_names.contains_key(&id[MATERIAL.len()..]),
            Kind::Planned => self.planned.and_then(|p| p.get(&id[PLANNED.len()..])).is_some_and(|p| text(p, "name").is_some_and(|n| !n.trim().is_empty())),
            Kind::New => self.new_entry(id).is_some_and(|p| text(p, "name").is_some_and(|n| !n.trim().is_empty())),
            Kind::Asset => self.assets.contains_key(id),
        }
    }

    /// A new block's catalogue entry (blocks.json `new_blocks.<id>`).
    fn new_entry(&self, id: &str) -> Option<&'a Value> {
        id.strip_prefix(NEW).and_then(|k| self.new_blocks.and_then(|n| n.get(k)))
    }

    /// Is the block worn as a surface material: a catalogue material, or a new block of kind material?
    fn is_material(&self, id: &str) -> bool {
        match kind_of(id) {
            Kind::Material => true,
            Kind::New => self.new_entry(id).and_then(|p| text(p, "kind")) == Some("material"),
            _ => false,
        }
    }

    /// Can the tab make a column for the block: a library asset with a name
    /// and a category, or a catalogue material with a name and a category?
    /// (A mix is never buildable itself: it needs no building.)
    fn buildable(&self, id: &str) -> bool {
        match kind_of(id) {
            Kind::Asset => self.assets.get(id).is_some_and(|a| !a.name.is_empty() && !a.cat.is_empty()),
            Kind::Material => {
                let key = &id[MATERIAL.len()..];
                self.mat_names.get(key).is_some_and(|n| !n.is_empty()) && self.mat_cats.get(key).is_some_and(|c| !c.is_empty())
            }
            Kind::Planned => false,
            // A new block is built when its column starts: its entry names it, its library category and its kind.
            Kind::New => self.new_entry(id).is_some_and(|p| text(p, "name").is_some_and(|n| !n.trim().is_empty()) && text(p, "category").is_some() && matches!(text(p, "kind"), Some("object" | "material"))),
        }
    }

    /// A block's links: the entries of its `needs` list that name a block.
    fn kids(&self, id: &str) -> Vec<(&'a str, &'a Value)> {
        let list = self.needs.and_then(|n| n.get(id)).and_then(Value::as_array);
        list.into_iter().flatten().filter_map(|x| text_or_empty(x, "block").map(|b| (b, x))).collect()
    }

    fn cat_of(&self, id: &str) -> &str {
        if kind_of(id) == Kind::Asset {
            self.assets.get(id).map_or("", |a| a.cat.as_str())
        } else {
            ""
        }
    }

    fn is_root(&self, id: &str) -> bool {
        self.lands.is_some_and(|l| l.contains_key(id))
    }

    fn is_sky(&self, id: &str) -> bool {
        kind_of(id) == Kind::Asset && self.cat_of(id) == self.sky_cat
    }

    /// Every block under `id` (not `id` itself, unless a loop leads back to it).
    fn under(&self, id: &str) -> BTreeSet<String> {
        let mut seen = BTreeSet::new();
        let mut todo = vec![id.to_owned()];
        while let Some(at) = todo.pop() {
            for (k, _) in self.kids(&at) {
                if seen.insert(k.to_owned()) {
                    todo.push(k.to_owned());
                }
            }
        }
        seen
    }

    /// Every id in the trees: each parent, each scene and each linked block.
    fn nodes(&self) -> BTreeSet<String> {
        let mut out: BTreeSet<String> = self.needs.into_iter().flat_map(|n| n.keys().cloned()).collect();
        out.extend(self.lands.into_iter().flat_map(|l| l.keys().cloned()));
        for id in self.needs.into_iter().flat_map(|n| n.keys()) {
            out.extend(self.kids(id).into_iter().map(|(k, _)| k.to_owned()));
        }
        out
    }
}

/// A string field that may be empty (a link's `block` is any string).
fn text_or_empty<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    field(v, key).and_then(Value::as_str)
}

/// A link's kind and its join, as the messages word them.
fn kind_and_join(x: &Value) -> (&str, &str) {
    let kind = text_or_empty(x, "kind").unwrap_or("undefined");
    let join = field(x, "params").and_then(|p| text_or_empty(p, "join")).unwrap_or("undefined");
    (kind, join)
}

fn sorted_keys(m: Option<&Map<String, Value>>) -> Vec<&String> {
    let mut keys: Vec<&String> = m.into_iter().flat_map(Map::keys).collect();
    keys.sort();
    keys
}

/// R8: the graph's own soundness (every id exists, every link has its
/// one-line why and a known kind, no block needs itself, no cycles).
pub fn graph_problems(blocks: &Value, library: &Value, materials: &Value) -> Vec<String> {
    let t = Trees::new(blocks, library, materials);
    let mut out = Vec::new();
    for id in sorted_keys(t.needs) {
        if !t.resolves(id) {
            out.push(format!("R8 needs.{id}: no such block (a library asset key, material:<id>, planned:<id> or new:<id>)"));
        }
        let list = t.needs.and_then(|n| n.get(id.as_str())).and_then(Value::as_array);
        let Some(list) = list.filter(|l| !l.is_empty()) else {
            out.push(format!("R8 needs.{id}: must list one or more blocks (leave a block with none out)"));
            continue;
        };
        let mut seen = BTreeSet::new();
        for (i, x) in list.iter().enumerate() {
            let at = format!("needs.{id}[{i}]");
            let Some(block) = text_or_empty(x, "block") else {
                out.push(format!("R8 {at}: needs a block id"));
                continue;
            };
            if !t.resolves(block) {
                out.push(format!("R8 {at}: {block} is not a library asset, catalogue material, planned block or new block"));
            }
            if block == id {
                out.push(format!("R8 {at}: {} can't need itself", t.label(id)));
            }
            if !seen.insert(block) {
                out.push(format!("R8 {at}: {} is listed twice", t.label(block)));
            }
            if !text_or_empty(x, "why").is_some_and(|w| !w.trim().is_empty()) {
                out.push(format!("R8 {at}: the link {} -> {} needs a one-line why (how it helps its parent)", t.label(block), t.label(id)));
            }
            if !text_or_empty(x, "kind").is_some_and(|k| EDGE_KINDS.contains(&k)) {
                out.push(format!("R8 {at}: the link {} -> {} needs a kind (layer, scatter or base)", t.label(block), t.label(id)));
            }
        }
    }
    for key in sorted_keys(t.lands) {
        if kind_of(key) != Kind::Asset || !t.assets.contains_key(key.as_str()) {
            out.push(format!("R8 landscapes.{key}: not a procedural asset in library.json"));
        }
        if t.kids(key).is_empty() {
            out.push(format!("R8 landscapes.{key}: has no blocks in needs"));
        }
    }
    for cycle in cycles(&t) {
        let path: Vec<String> = cycle.iter().map(|id| t.label(id)).collect();
        out.push(format!("R8 cycle: {} (a block can't be made of itself; remove one of these links)", path.join(" -> ")));
    }
    out
}

/// The loops in the trees, each as the id path that closes on itself.
fn cycles(t: &Trees<'_>) -> Vec<Vec<String>> {
    // 1 = on the path being walked, 2 = finished.
    fn visit(t: &Trees<'_>, id: &str, state: &mut HashMap<String, u8>, stack: &mut Vec<String>, found: &mut Vec<Vec<String>>, seen: &mut BTreeSet<String>) {
        state.insert(id.to_owned(), 1);
        stack.push(id.to_owned());
        for (k, _) in t.kids(id) {
            match state.get(k).copied() {
                Some(1) => {
                    let from = stack.iter().position(|s| s == k).unwrap_or(0);
                    let mut members: Vec<String> = stack[from..].to_vec();
                    let mut sig = members.clone();
                    sig.sort();
                    if seen.insert(sig.join("|")) {
                        members.push(k.to_owned());
                        found.push(members);
                    }
                }
                Some(_) => {}
                None => visit(t, k, state, stack, found, seen),
            }
        }
        stack.pop();
        state.insert(id.to_owned(), 2);
    }
    let (mut state, mut stack, mut found, mut seen) = (HashMap::new(), Vec::new(), Vec::new(), BTreeSet::new());
    for id in sorted_keys(t.needs) {
        if !state.contains_key(id.as_str()) {
            visit(t, id, &mut state, &mut stack, &mut found, &mut seen);
        }
    }
    found
}

/// Rules R1 to R7 and R9 to R11 over the four catalogue documents: one line
/// per broken rule, each starting with the rule's id; empty when every tree
/// conforms. The same lines as tools/procedural/block_rules.mjs `checkRules`
/// (in another order: compare them sorted).
pub fn rule_problems(blocks: &Value, library: &Value, materials: &Value, ref_classes: &Value) -> Vec<String> {
    let t = Trees::new(blocks, library, materials);
    let nodes = t.nodes();
    let mut out = Vec::new();
    rule_one_subject(&t, blocks, &nodes, &mut out);
    rule_true_parts(&t, &mut out);
    rule_mixes(&t, &nodes, &mut out);
    rule_scenes(&t, blocks, &mut out);
    // R7: no orphans.
    let mut reached: BTreeSet<String> = t.lands.into_iter().flat_map(|l| l.keys().cloned()).collect();
    for k in sorted_keys(t.lands) {
        reached.extend(t.under(k));
    }
    // A movable prop stands alone: a game places it (R2), so it and its own parts are never orphans.
    for id in nodes.iter().filter(|id| t.props.contains(t.cat_of(id))) {
        reached.insert(id.clone());
        reached.extend(t.under(id));
    }
    for id in nodes.iter().filter(|id| !reached.contains(*id)) {
        out.push(format!("R7 {}: no scene uses it (an orphan): link it under a scene or remove it", t.label(id)));
    }
    rule_buildable(&t, &nodes, &mut out);
    rule_framing_and_words(&t, blocks, ref_classes, &nodes, &mut out);
    out
}

/// R11: every block can be built (a mix is built as an assembly of its parts, so they must be buildable).
fn rule_buildable(t: &Trees<'_>, nodes: &BTreeSet<String>, out: &mut Vec<String>) {
    for id in nodes {
        let kind = kind_of(id);
        if kind == Kind::Planned {
            let ks = t.kids(id);
            if ks.is_empty() {
                out.push(format!("R11 {}: can never be built: it has no parts and no catalogue entry of its own (a placeholder for an asset to be made later). Add the asset to the library and link that, or list the parts it is laid from", t.label(id)));
            }
            for (c, _) in ks {
                if kind_of(c) != Kind::Planned && !t.buildable(c) {
                    out.push(format!("R11 {}: can never be ready: its part {} can't be built", t.label(id), t.label(c)));
                }
            }
        } else if !t.buildable(id) {
            let what = match kind {
                Kind::Material => "a catalogue material with a name and a category",
                Kind::New => "a new block with a name, a library category and a kind (object or material) in blocks.json new_blocks",
                _ => "a library asset with a name",
            };
            out.push(format!("R11 {}: can never be built: it is not {what}, so no column, reference prompt or picture can be made for it", t.label(id)));
        }
    }
}

/// R1: one subject per block.
fn rule_one_subject(t: &Trees<'_>, blocks: &Value, nodes: &BTreeSet<String>, out: &mut Vec<String>) {
    let fam = obj_of(field(blocks, "families"));
    for id in nodes.iter().filter(|id| kind_of(id) != Kind::Material) {
        let listed = fam.and_then(|f| f.get(id.as_str())).and_then(Value::as_str).is_some_and(|why| !why.trim().is_empty());
        if joins_two(&t.name_of(id)) && !listed {
            out.push(format!("R1 {}: its name joins two things; one block is one subject. Split it into its parts, or, when it is a family of like things, list it in blocks.json families with the reason", t.label(id)));
        }
    }
    for id in sorted_keys(fam).into_iter().filter(|id| !nodes.contains(*id)) {
        out.push(format!("R1 families.{id}: no such block in the trees (remove the entry)"));
    }
}

/// R2 and R3: a link is a true part; a material is a leaf.
fn rule_true_parts(t: &Trees<'_>, out: &mut Vec<String>) {
    for pid in sorted_keys(t.needs) {
        if kind_of(pid) == Kind::Material {
            out.push(format!("R3 {}: a material is always a leaf and can't have blocks of its own", t.label(pid)));
            continue;
        }
        for (c, x) in t.kids(pid) {
            let ck = kind_of(c);
            let at = format!("{} -> {}:", t.label(c), t.label(pid));
            let (kind, join) = kind_and_join(x);
            if kind == "base" && join == "surface" && !t.is_material(c) {
                out.push(format!("R2 {at} only a catalogue material can be a surface. \"Made of the same stone as\" or \"prove it small first\" is an order of work, not a part: remove the link, or link the material both wear"));
            }
            if t.is_sky(c) && !(t.is_root(pid) || t.is_sky(pid)) {
                out.push(format!("R2 {at} the sky and its weather belong to a scene, never to a thing in it: link it from the scene itself"));
            }
            // A weather scene (a sky asset that is a scene root: rain, snowfall) wets or covers its own ground.
            if t.is_sky(pid) && !t.is_root(pid) && !t.is_sky(c) {
                out.push(format!("R2 {at} a sky block is made of sky blocks only (no ground, plants or rock in the sky)"));
            }
            if t.is_root(c) && kind != "base" {
                out.push(format!("R2 {at} a scene inside a scene is a base (merge or part), never a {kind}"));
            }
            if t.is_root(c) && kind == "base" && join == "surface" {
                out.push(format!("R2 {at} a scene can't be a surface"));
            }
            if ck == Kind::Planned && !(kind == "layer" || (kind == "base" && join == "merge")) {
                let how = if kind == "base" { format!("a base {join}") } else { format!("a {kind}") };
                out.push(format!("R2 {at} a mix is laid on its parent (a layer, or a base merge), never {how}"));
            }
            if ck == Kind::Asset && t.assets.get(c).is_some_and(|a| a.cls == "behaviour") {
                out.push(format!("R2 {at} a behaviour (wind, currents, a rig) is not a part of anything: remove the link"));
            }
            // A movable prop (a vehicle) is placed by a game: a road never waits for its traffic (the owner, 2026-12-07).
            let cc = t.cat_of(c);
            if t.props.contains(cc) && !t.props.contains(t.cat_of(pid)) {
                out.push(format!("R2 {at} a movable prop ({cc}) is placed by a game, never a part of a place: its parent's column would wait for it (a road for its traffic). Remove the link"));
            }
        }
    }
}

/// R4 and R5: mixes.
fn rule_mixes(t: &Trees<'_>, nodes: &BTreeSet<String>, out: &mut Vec<String>) {
    // Every name in use (lower case) and the block that has it: assets first (a later one wins), then materials.
    let mut names: HashMap<String, String> = HashMap::new();
    for k in &t.asset_order {
        if let Some(a) = t.assets.get(k) {
            names.insert(a.name.to_lowercase(), k.clone());
        }
    }
    for k in &t.mat_order {
        if let Some(n) = t.mat_names.get(k) {
            names.entry(n.to_lowercase()).or_insert_with(|| format!("{MATERIAL}{k}"));
        }
    }
    let mut sets: HashMap<String, String> = HashMap::new();
    for pid in sorted_keys(t.planned) {
        let id = format!("{PLANNED}{pid}");
        if !nodes.contains(&id) {
            continue; // R8 (gen_blocks.mjs): "no parent uses it"
        }
        let ks: Vec<&str> = t.kids(&id).into_iter().map(|(k, _)| k).collect();
        if ks.len() < 2 {
            out.push(format!("R4 {}: a mix has two or more parts (with one part, link that part itself)", t.label(&id)));
        }
        for c in &ks {
            if kind_of(c) == Kind::Planned {
                out.push(format!("R4 {}: a mix can't hold another mix ({}): list its parts here", t.label(&id), t.label(c)));
            } else if t.is_root(c) {
                out.push(format!("R4 {}: a mix can't hold a scene ({})", t.label(&id), t.label(c)));
            } else if t.is_sky(c) {
                out.push(format!("R4 {}: a mix can't hold a sky block ({})", t.label(&id), t.label(c)));
            }
        }
        if !ks.is_empty() {
            let mut parts = ks.clone();
            parts.sort_unstable();
            let sig = parts.join("|");
            if let Some(other) = sets.get(&sig) {
                out.push(format!("R4 {} has the same parts as {}: they are one mix. Keep one; where and how it is laid belongs on each link", t.label(&id), t.label(other)));
            } else {
                sets.insert(sig, id.clone());
            }
        }
        let name = t.planned.and_then(|p| p.get(pid.as_str())).and_then(|p| text(p, "name")).unwrap_or_default().to_lowercase();
        if name.is_empty() {
            continue;
        }
        if let Some(owner) = names.get(&name) {
            out.push(format!("R5 {}: its name is already {owner}'s; a block needed in several places is one shared block, so link that one", t.label(&id)));
        } else {
            names.insert(name, id);
        }
    }
}

/// R6: every scene is built the same way.
fn rule_scenes(t: &Trees<'_>, blocks: &Value, out: &mut Vec<String>) {
    let scene_cats: Vec<&str> = field(blocks, "scene_categories").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
    for k in &t.asset_order {
        let Some(a) = t.assets.get(k) else { continue };
        if scene_cats.contains(&a.cat.as_str()) && !t.is_root(k) {
            out.push(format!("R6 {}: every {} asset is a scene, so it needs its tree: add it to landscapes and needs (node tools/procedural/gen_blocks.mjs --new-scene <spec.json>)", t.label(k), a.cat));
        }
    }
    if t.lands.is_some_and(|l| !l.is_empty()) && !(t.is_sky(&t.sky) && t.is_sky(&t.fog)) {
        out.push("R6 blocks.json atmosphere must name the sky and the fog blocks ({ sky, fog }: two sky assets)".to_owned());
    }
    for k in sorted_keys(t.lands) {
        let setting = t.lands.and_then(|l| l.get(k.as_str())).and_then(|l| text_or_empty(l, "setting")).unwrap_or_default();
        if !SETTINGS.contains(&setting) {
            out.push(format!("R6 landscapes.{k}: setting must be {}", SETTINGS.join(" or ")));
            continue;
        }
        let mine = t.kids(k);
        if !mine.iter().any(|(b, _)| !t.is_sky(b)) {
            out.push(format!("R6 {}: a scene needs at least one block of its own ground (a surface, a cover, rocks or water), not only its sky", t.label(k)));
        }
        if setting == "outdoor" {
            for (what, id) in [("sky dome", &t.sky), ("distance fog", &t.fog)] {
                if id.is_empty() {
                    continue;
                }
                match mine.iter().find(|(b, _)| *b == id.as_str()) {
                    None => out.push(format!("R6 {}: an outdoor scene links the {what} ({id}) itself: every scene is flown through, so its sky and far distance are always seen", t.label(k))),
                    Some((_, x)) if kind_and_join(x) != ("base", "part") => out.push(format!("R6 {}: the {what} is its own part of the scene (kind base, join part)", t.label(k))),
                    Some(_) => {}
                }
            }
        } else {
            for c in t.under(k).iter().filter(|c| t.is_sky(c)) {
                out.push(format!("R6 {}: an enclosed scene has no sky block, but {} is in its tree", t.label(k), t.label(c)));
            }
        }
    }
}

/// The neutral props a staging (or a staged entry) lists: words its pictures may use.
fn neutral_of(v: Option<&Value>) -> Vec<&str> {
    v.and_then(|x| field(x, "neutral")).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect()
}

/// R9 and R10: framing follows the role; a description names only its own subject.
fn rule_framing_and_words(t: &Trees<'_>, blocks: &Value, rc: &Value, nodes: &BTreeSet<String>, out: &mut Vec<String>) {
    let stagings = field(rc, "staging");
    let rc_assets = field(rc, "assets");
    // A staged block's own entry: its staging exists and it has a `staged` entry.
    let staged = |id: &str| -> Option<&Value> {
        let a = t.assets.get(id)?;
        if a.staging.is_empty() || !stagings.and_then(|s| field(s, &a.staging)).is_some_and(truthy) {
            return None;
        }
        rc_assets.and_then(|r| field(r, id)).and_then(|own| field(own, "staged")).filter(|s| truthy(s))
    };
    for id in nodes.iter().filter(|id| kind_of(id) == Kind::Asset) {
        let Some(a) = t.assets.get(id.as_str()) else { continue };
        if t.is_root(id) {
            if a.cls != "scene" {
                out.push(format!("R9 {}: a scene is shown from the player's view, so its reference class must be scene (it is {})", t.label(id), a.cls));
            }
            if !a.staging.is_empty() {
                out.push(format!("R9 {}: a scene is shown whole, in its place; take its staging ({}) off in library.json", t.label(id), a.staging));
            }
            if !a.single.is_empty() {
                out.push(format!("R9 {}: it is marked a single block (single_block in library.json), so it can't be a scene: take the mark off, or take it out of landscapes", t.label(id)));
            }
        } else if a.cls == "scene" && staged(id).is_none() {
            out.push(format!("R9 {}: a block inside a scene is shown alone, but its picture is the player's view of a whole landscape (a skyline, sky and scenery). Give it a subject-only staging: staging in library.json and its staged entry in ref_classes.json", t.label(id)));
        }
    }

    // R10. The word list: each key (a block id, or the start of one) owns its terms.
    let terms = obj_of(field(blocks, "words").and_then(|w| field(w, "terms")));
    let term_keys = sorted_keys(terms);
    let list_of = |key: &str| -> Vec<&str> { terms.and_then(|m| m.get(key)).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect() };
    let terms_of = |id: &str| -> Vec<&str> { term_keys.iter().filter(|k| id.starts_with(k.as_str())).flat_map(|k| list_of(k)).collect() };
    // The first block (ids in order) that owns the word.
    let owner_of = |word: &str| term_keys.iter().find(|k| list_of(k).iter().any(|term| term_hits(term, word))).map(|k| k.as_str());
    let mut scan = |id: &str, place: &str, wording: &str, allowed: &BTreeSet<&str>| {
        let mut bad: Vec<(String, &str)> = Vec::new();
        for w in words_of(wording) {
            if allowed.iter().any(|term| term_hits(term, &w)) || bad.iter().any(|(seen, _)| *seen == w) {
                continue;
            }
            if let Some(owner) = owner_of(&w) {
                bad.push((w, owner));
            }
        }
        for (w, owner) in bad {
            out.push(format!("R10 {}: {place} names \"{w}\" (the word of {}), which is not this block or one of its blocks. Take it out of the wording, or add the block to its tree", t.label(id), t.name_of(owner)));
        }
    };
    for id in nodes.iter().filter(|id| kind_of(id) == Kind::Asset) {
        let Some(a) = t.assets.get(id.as_str()) else { continue };
        let under = t.under(id);
        let mut allowed: BTreeSet<&str> = terms_of(id).into_iter().collect();
        for c in &under {
            allowed.extend(terms_of(c));
        }
        let own = rc_assets.and_then(|r| field(r, id));
        if let Some(st) = staged(id) {
            allowed.extend(neutral_of(stagings.and_then(|s| field(s, &a.staging))));
            allowed.extend(neutral_of(Some(st)));
            for f in ["show", "focus", "subject"] {
                if let Some(wording) = text(st, f) {
                    scan(id, &format!("staged.{f}"), wording, &allowed);
                }
            }
        } else if a.cls == "scene" {
            let own_show = own.and_then(|o| text(o, "show"));
            let cat_show = field(rc, "categories").and_then(|c| field(c, &a.cat)).and_then(|c| text(c, "show"));
            let place = if own_show.is_some() { "show".to_owned() } else { format!("the {} category's show", a.cat) };
            scan(id, &place, own_show.or(cat_show).unwrap_or_default(), &allowed);
            for (v, f) in own.and_then(|o| obj_of(field(o, "view_frame"))).into_iter().flatten() {
                if let Some(wording) = text(f, "show") {
                    scan(id, &format!("view_frame.{v}.show"), wording, &allowed);
                }
            }
            let subject = field(rc, "subjects").and_then(|s| field(s, "assets")).and_then(|s| field(s, id)).and_then(|s| text(s, "subject"));
            if let Some(wording) = subject {
                scan(id, "subjects.assets subject", wording, &allowed);
            }
        }
    }
}

/// Every problem with the trees: R8 (the graph's soundness), then the
/// decomposition rules.
pub fn problems(blocks: &Value, library: &Value, materials: &Value, ref_classes: &Value) -> Vec<String> {
    let mut out = graph_problems(blocks, library, materials);
    out.extend(rule_problems(blocks, library, materials, ref_classes));
    out
}

/// The catalogue files the rules read, in the order `problems` takes them.
pub const FILES: [&str; 4] = ["catalog/procedural/blocks.json", "catalog/procedural/library.json", "catalog/materials/materials.json", "catalog/procedural/ref_classes.json"];

/// Every problem with the trees of the project at `root`. A project with no
/// `catalog/procedural/blocks.json` has no trees and nothing to check.
pub fn problems_at(root: &Path) -> Vec<String> {
    if !root.join(FILES[0]).is_file() {
        return Vec::new();
    }
    let mut docs = Vec::new();
    for file in FILES {
        let parsed = std::fs::read_to_string(root.join(file)).map_err(|e| e.to_string()).and_then(|s| serde_json::from_str::<Value>(&s).map_err(|e| e.to_string()));
        match parsed {
            Ok(v) => docs.push(v),
            Err(e) => return vec![format!("R8 {file} can't be read: {e}")],
        }
    }
    match docs.as_slice() {
        [blocks, library, materials, ref_classes] => problems(blocks, library, materials, ref_classes),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn cases() -> Value {
        let text = std::fs::read_to_string(root().join("tools/procedural/fixtures/block-rules-cases.json")).expect("the shared cases");
        serde_json::from_str(&text).expect("json")
    }

    /// The cases' patch (tools/procedural/fixtures/patch.mjs): set or remove
    /// at /key/key/...; an array step is its index, and `-` appends.
    fn apply(sound: &Value, patch: &Value) -> Value {
        let mut out = sound.clone();
        for p in patch.as_array().expect("a patch list") {
            let path = p["path"].as_str().expect("path");
            let steps: Vec<&str> = path.split('/').skip(1).collect();
            let (last, walk) = steps.split_last().expect("a path");
            let mut at = &mut out[p["doc"].as_str().expect("doc")];
            for s in walk {
                at = if at.is_array() { &mut at[s.parse::<usize>().expect("an index")] } else { &mut at[*s] };
            }
            match (p["op"].as_str().expect("op"), at) {
                ("set", Value::Array(list)) if *last == "-" => list.push(p["value"].clone()),
                ("set", Value::Array(list)) => list[last.parse::<usize>().expect("an index")] = p["value"].clone(),
                ("set", at) => at[*last] = p["value"].clone(),
                ("remove", Value::Array(list)) => {
                    list.remove(last.parse::<usize>().expect("an index"));
                }
                ("remove", Value::Object(map)) => {
                    map.remove(*last);
                }
                (op, _) => panic!("patch: can't {op} at {path}"),
            }
        }
        out
    }

    fn rules_of(d: &Value) -> Vec<String> {
        let mut lines = rule_problems(&d["blocks"], &d["library"], &d["materials"], &d["ref_classes"]);
        lines.sort();
        lines
    }

    #[test]
    fn the_shared_cases_give_the_same_lines_as_the_javascript_check() {
        let f = cases();
        assert_eq!(rules_of(&f["sound"]), Vec::<String>::new(), "the sound catalogue");
        assert_eq!(graph_problems(&f["sound"]["blocks"], &f["sound"]["library"], &f["sound"]["materials"]), Vec::<String>::new(), "the sound catalogue's graph");
        let list = f["cases"].as_array().expect("cases");
        assert!(list.len() >= 30, "the cases file holds every rule's cases");
        for c in list {
            let name = c["name"].as_str().expect("name");
            let d = apply(&f["sound"], &c["patch"]);
            let expect: Vec<String> = c["expect"].as_array().expect("expect").iter().map(|l| l.as_str().expect("a line").to_owned()).collect();
            assert_eq!(rules_of(&d), expect, "{name}");
            let graph = graph_problems(&d["blocks"], &d["library"], &d["materials"]);
            if c["rule"] == "R8" {
                assert!(graph.iter().any(|l| l.starts_with("R8 ")), "{name}: {graph:?}");
            } else {
                assert_eq!(graph, Vec::<String>::new(), "{name}: only the R8 cases break the graph");
            }
        }
    }

    #[test]
    fn every_rule_has_a_case_that_breaks_it() {
        let f = cases();
        for rule in RULE_IDS {
            assert!(f["cases"].as_array().expect("cases").iter().any(|c| c["rule"] == rule), "{rule} has no case");
        }
    }

    #[test]
    fn the_catalogue_is_sound() {
        assert_eq!(problems_at(&root()), Vec::<String>::new());
        // The checks really ran: the catalogue has scenes, and each is reached.
        let blocks: Value = serde_json::from_str(&std::fs::read_to_string(root().join(FILES[0])).expect("blocks.json")).expect("json");
        assert!(blocks["landscapes"].as_object().expect("landscapes").len() >= 25);
        assert!(blocks["needs"].as_object().expect("needs").len() >= 30);
    }

    #[test]
    fn a_loop_is_named_once_with_its_path() {
        let lib = json!({ "categories": [{ "id": "rocks", "assets": [{ "id": "a", "name": "A" }, { "id": "b", "name": "B" }] }] });
        let link = |b: &str| json!([{ "block": b, "why": "w", "kind": "base", "params": { "join": "merge" } }]);
        let blocks = json!({ "needs": { "rocks-a": link("rocks-b"), "rocks-b": link("rocks-a") } });
        let p = graph_problems(&blocks, &lib, &json!({}));
        assert_eq!(p, vec!["R8 cycle: A (rocks-a) -> B (rocks-b) -> A (rocks-a) (a block can't be made of itself; remove one of these links)".to_owned()]);
    }

    #[test]
    fn a_link_needs_its_why_and_a_known_kind() {
        let lib = json!({ "categories": [{ "id": "rocks", "assets": [{ "id": "a", "name": "A" }, { "id": "b", "name": "B" }] }] });
        let blocks = json!({ "needs": { "rocks-a": [{ "block": "rocks-b", "why": " ", "kind": "pile" }, { "block": "rocks-b", "why": "twice", "kind": "base" }], "rocks-b": [] } });
        let p = graph_problems(&blocks, &lib, &json!({}));
        assert!(p.iter().any(|l| l.contains("needs a one-line why")), "{p:?}");
        assert!(p.iter().any(|l| l.contains("needs a kind")), "{p:?}");
        assert!(p.iter().any(|l| l.contains("listed twice")), "{p:?}");
        assert!(p.iter().any(|l| l.contains("must list one or more blocks")), "{p:?}");
    }

    #[test]
    fn words_terms_and_joined_names() {
        assert_eq!(words_of("Short grass: 2 m, the sky's edge"), ["short", "grass", "m", "the", "sky", "s", "edge"]);
        assert!(term_hits("grass*", "grasses") && term_hits("grass*", "grass") && !term_hits("grass*", "gras"));
        assert!(term_hits("sun", "sun") && !term_hits("sun", "sunny"));
        assert!(joins_two("Sun and moon discs") && joins_two("Rock + moss") && joins_two("Grass WITH soil") && joins_two("Bread & butter"));
        assert!(!joins_two("Sand dunes") && !joins_two("Withered scrubland") && !joins_two("Islands"));
    }

    #[test]
    fn a_project_without_trees_has_nothing_to_check() {
        assert_eq!(problems_at(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").as_path()), Vec::<String>::new());
    }
}
