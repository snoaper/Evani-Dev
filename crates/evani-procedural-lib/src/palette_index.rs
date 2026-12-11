// evani-block mod: feature = "palette-index"
//! The Materials list of every art style, as data for Evani.commons
//! (`catalog/materials/palette_styles.json`; DECISIONS.md, 2026-12-07, "one
//! 48-material palette for every style; the wider catalogue stays as data").
//!
//! A style's list is:
//! * the 48-material palette in that style's look (each a **Surface**: a
//!   recipe block, no geometry);
//! * every catalogue material a building-block tree uses (the trees are the
//!   same in every style), so a tree never loses its part;
//! * the Commons-built materials with a folded version in that style.
//!
//! Each entry has exactly one label, set from the data: **Dressed material**
//! when the library builds it as geometry (a catalogue-material item with a
//! heap, `MATERIAL_ITEMS`), else **Surface**. The tab adds the materials it
//! has a column for in that style. The rest of the ~1,050-row catalogue
//! stays in `materials.json` as data: games, recipes and `material:<id>`
//! links resolve it as before; it is just not listed.
//!
//! Regenerate (every catalogue-material item compiled in, so the dressed list
//! is whole):
//!
//! ```text
//! cargo run -p evani-procedural-lib --example palette_index --features palette-index,<every material-* feature> -- write
//! ```
//!
//! The test below fails when the committed file is stale.

use evani_material_recipes::catalog::{Catalog, MATERIALS_JSON, RECIPES_JSON};
use evani_material_recipes::wk16::{self, Palette};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// Where the index lives (from the repository root).
pub const PATH: &str = "catalog/materials/palette_styles.json";
/// The committed index.
pub const COMMITTED: &str = include_str!("../../../catalog/materials/palette_styles.json");
const BLOCKS_JSON: &str = include_str!("../../../catalog/procedural/blocks.json");

/// The two labels a listed material carries.
pub const SURFACE: &str = "surface";
pub const DRESSED: &str = "dressed";

/// `Soil, dark loam` -> `soil-dark-loam` (the catalogue-material item's key
/// tail, as `cargo xtask commons` spells it).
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

/// Every `material:<id>` block a building-block tree uses, sorted.
pub fn tree_materials() -> Result<BTreeSet<String>, String> {
    fn walk(v: &Value, out: &mut BTreeSet<String>) {
        match v {
            Value::Object(o) => {
                if let Some(b) = o
                    .get("block")
                    .and_then(Value::as_str)
                    .and_then(|b| b.strip_prefix("material:"))
                {
                    out.insert(b.to_owned());
                }
                o.values().for_each(|x| walk(x, out));
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let blocks: Value = serde_json::from_str(BLOCKS_JSON).map_err(|e| e.to_string())?;
    let mut out = BTreeSet::new();
    walk(&blocks["needs"], &mut out);
    walk(&blocks["planned"], &mut out);
    Ok(out)
}

/// A Commons-built material (a catalogue-material item with a heap): its
/// catalogue row and the styles it has a folded version in.
#[derive(Debug, Clone, PartialEq)]
pub struct Dressed {
    /// `material-soil-dark-loam`.
    pub item: String,
    /// `ground.soil.loam`.
    pub id: String,
    pub name: String,
    /// `WK24` (its photoreal heap) and every style whose heap differs.
    pub styles: Vec<String>,
}

/// The catalogue-material items compiled into this build.
pub fn dressed_compiled(catalog: &Catalog) -> Vec<Dressed> {
    let mut out = Vec::new();
    for &item in crate::MATERIAL_ITEMS {
        let Some(tail) = item.strip_prefix("material-") else {
            continue;
        };
        let Some(row) = catalog.rows.iter().find(|r| name_slug(&r.name) == tail) else {
            continue;
        };
        let base = crate::material_heap(item);
        let mut styles = vec![evani_procedural::style::REALISM.to_owned()];
        for s in evani_procedural::style::STYLES {
            if s != evani_procedural::style::REALISM && crate::material_heap_styled(item, s) != base
            {
                styles.push(s.to_owned());
            }
        }
        out.push(Dressed {
            item: item.to_owned(),
            id: row.id.clone(),
            name: row.name.clone(),
            styles,
        });
    }
    out.sort_by(|a, b| a.item.cmp(&b.item));
    out
}

fn dressed_of(index: &Value) -> Vec<Dressed> {
    index["dressed"].as_array().map_or_else(Vec::new, |a| {
        a.iter()
            .map(|d| Dressed {
                item: d["item"].as_str().unwrap_or_default().to_owned(),
                id: d["id"].as_str().unwrap_or_default().to_owned(),
                name: d["name"].as_str().unwrap_or_default().to_owned(),
                styles: d["styles"].as_array().map_or_else(Vec::new, |s| {
                    s.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                }),
            })
            .collect()
    })
}

/// The index, with `dressed` as given (the compiled items merged over the
/// committed file's, so a build with fewer material features keeps the rest).
pub fn build(dressed: &[Dressed]) -> Result<Value, String> {
    let palette = Palette::bundled()?;
    let catalog = Catalog::parse(RECIPES_JSON, MATERIALS_JSON).map_err(|e| e.to_string())?;
    let styles = wk16::styles()?;
    let palette_data: Value = serde_json::from_str(wk16::DATA).map_err(|e| e.to_string())?;
    let families: Vec<Value> = palette_data["families"]
        .as_array()
        .map_or_else(Vec::new, |f| {
            f.iter()
                .map(|f| json!({ "id": f["id"], "name": f["name"] }))
                .collect()
        });
    let per_style: Vec<Vec<wk16::Material>> = styles
        .iter()
        .map(|s| {
            palette
                .for_style(&s.id)
                .ok_or(format!("{} has no palette", s.id))
        })
        .collect::<Result<_, _>>()?;
    let materials: Vec<Value> = palette
        .materials
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let blocks: serde_json::Map<String, Value> =
                styles.iter().zip(&per_style).map(|(s, set)| (s.id.clone(), Value::from(set[i].block.to_hex()))).collect();
            json!({
                "id": m.id, "name": m.name, "family": m.family, "recipe": m.recipe, "kind": SURFACE,
                "scale": m.scale, "blend": m.blend,
                "controls": m.controls.iter().map(|c| json!({ "id": c.id, "label": c.label, "byte": c.byte, "min": c.min, "max": c.max })).collect::<Vec<_>>(),
                "blocks": blocks,
            })
        })
        .collect();
    let dressed_ids: BTreeMap<&str, &Dressed> =
        dressed.iter().map(|d| (d.id.as_str(), d)).collect();
    let trees: Vec<Value> = tree_materials()?
        .iter()
        .map(|id| {
            let row = catalog.row(id);
            json!({
                "block": format!("material:{id}"), "id": id,
                "name": row.map_or(id.as_str(), |r| r.name.as_str()),
                "kind": if dressed_ids.contains_key(id.as_str()) { DRESSED } else { SURFACE },
            })
        })
        .collect();
    let dressed_json: Vec<Value> =
        dressed.iter().map(|d| json!({ "item": d.item, "id": d.id, "name": d.name, "kind": DRESSED, "styles": d.styles })).collect();
    let lists: serde_json::Map<String, Value> = styles
        .iter()
        .map(|s| {
            let list = list_for(&s.id, &trees, dressed);
            let dressed_n = list.iter().filter(|(_, k)| *k == DRESSED).count();
            (s.id.clone(), json!({ "materials": list.len(), "surface": list.len() - dressed_n, "dressed": dressed_n }))
        })
        .collect();
    Ok(json!({
        "version": 1,
        "about": "The Materials list of every art style (DECISIONS.md 2026-12-07: one 48-material palette for every style; the wider catalogue stays as data in materials.json). Written by `cargo run -p evani-procedural-lib --example palette_index --features palette-index,<every material-* feature> -- write`; do not edit by hand. A style lists the palette (in that style's blocks), every material a tree uses, and the Commons-built materials folded in that style; Evani.commons adds the materials it has a column for in that style. Each listed material has one kind: surface (a recipe block) or dressed (built as geometry).",
        "labels": { SURFACE: "Surface", DRESSED: "Dressed material" },
        "home_style": wk16::STYLE,
        "styles": styles.iter().map(|s| json!({
            "id": s.id, "name": s.name, "short": s.short, "tab_id": s.tab_id,
            "grade": { "desaturate": s.grade.desaturate, "value": s.grade.value, "posterize": s.grade.posterize },
            "render": s.render,
        })).collect::<Vec<_>>(),
        "palette": { "source": "catalog/materials/wk16.json", "families": families, "materials": materials },
        "trees": trees,
        "dressed": dressed_json,
        "lists": lists,
    }))
}

/// The engine's part of style `style`'s list: `(catalogue id, kind)`, the
/// palette first, each id once.
fn list_for(style: &str, trees: &[Value], dressed: &[Dressed]) -> Vec<(String, &'static str)> {
    let mut out: Vec<(String, &'static str)> = Vec::new();
    let mut seen = BTreeSet::new();
    if let Ok(p) = Palette::bundled() {
        for m in &p.materials {
            if seen.insert(m.id.clone()) {
                out.push((m.id.clone(), SURFACE));
            }
        }
    }
    let kind_of = |id: &str| {
        if dressed.iter().any(|d| d.id == id) {
            DRESSED
        } else {
            SURFACE
        }
    };
    for t in trees {
        let id = t["id"].as_str().unwrap_or_default();
        if seen.insert(id.to_owned()) {
            out.push((id.to_owned(), kind_of(id)));
        }
    }
    for d in dressed
        .iter()
        .filter(|d| d.styles.iter().any(|s| s == style))
    {
        if seen.insert(d.id.clone()) {
            out.push((d.id.clone(), DRESSED));
        }
    }
    out
}

/// The compiled dressed items merged over the committed file's.
pub fn dressed_merged(catalog: &Catalog) -> Vec<Dressed> {
    let committed: Value = serde_json::from_str(COMMITTED).unwrap_or(Value::Null);
    let mut by_item: BTreeMap<String, Dressed> = dressed_of(&committed)
        .into_iter()
        .map(|d| (d.item.clone(), d))
        .collect();
    for d in dressed_compiled(catalog) {
        by_item.insert(d.item.clone(), d);
    }
    by_item.into_values().collect()
}

/// The index as the file holds it.
pub fn render() -> Result<String, String> {
    let catalog = Catalog::parse(RECIPES_JSON, MATERIALS_JSON).map_err(|e| e.to_string())?;
    let index = build(&dressed_merged(&catalog))?;
    serde_json::to_string_pretty(&index)
        .map(|s| s + "\n")
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index() -> Value {
        serde_json::from_str(COMMITTED).expect("palette_styles.json is JSON")
    }

    #[test]
    fn the_committed_index_is_current() {
        // The text, as the example writes it (parsed floats aren't exact).
        let fresh = render().unwrap();
        assert!(
            COMMITTED.replace("\r\n", "\n") == fresh,
            "{PATH} is stale: regenerate it (see this module's header)"
        );
    }

    #[test]
    fn every_style_lists_the_same_48_in_its_own_blocks() {
        let ix = index();
        let palette = Palette::bundled().unwrap();
        let styles = ix["styles"].as_array().unwrap();
        assert_eq!(styles.len(), 24);
        let mats = ix["palette"]["materials"].as_array().unwrap();
        assert_eq!(mats.len(), 48);
        for s in styles {
            let id = s["id"].as_str().unwrap();
            let mut blocks = BTreeSet::new();
            for (m, p) in mats.iter().zip(&palette.materials) {
                let hex = m["blocks"][id].as_str().unwrap();
                assert!(blocks.insert(hex), "{id} {} duplicates a block", p.id);
                assert_eq!(hex, palette.resolve(id, &p.id).unwrap().block.to_hex());
                // The game side draws the same block in that style.
                let s = crate::wk16::surface(id, &p.id, &[]).unwrap().unwrap();
                assert_eq!(evani_material_recipes::Block(s.block).to_hex(), hex);
            }
        }
        let gothic = &mats[0]["blocks"]["WK16"];
        assert_eq!(
            gothic.as_str().unwrap(),
            palette.materials[0].block.to_hex(),
            "Gothic keeps the authored blocks"
        );
    }

    /// The owner (via the orchestrator, 2026-12-07): Commons-built
    /// materials, and any material a tree uses as a part, stay listed and
    /// keep working ("I don't want to lose this": Soil, dark loam, column
    /// 183, Gothic Hand-Drawn, a part of Flat terrain).
    #[test]
    fn every_tree_material_stays_listed_and_resolves_and_each_listed_material_has_one_label() {
        let ix = index();
        let catalog = Catalog::parse(RECIPES_JSON, MATERIALS_JSON).unwrap();
        let trees = tree_materials().unwrap();
        assert!(trees.len() >= 50, "{} tree materials", trees.len());
        assert!(trees.contains("ground.soil.loam"));
        let listed: Vec<&Value> = ix["trees"].as_array().unwrap().iter().collect();
        for id in &trees {
            let row = catalog
                .row(id)
                .unwrap_or_else(|| panic!("tree material {id} is no longer in the catalogue"));
            if row.status == "ready" {
                catalog
                    .encode(row)
                    .unwrap_or_else(|e| panic!("{id} no longer encodes: {e}"));
            }
            assert!(
                listed.iter().any(|t| t["id"] == id.as_str()),
                "{id} missing from the index"
            );
        }
        let labels = ix["labels"].as_object().unwrap();
        assert_eq!(labels.len(), 2);
        let dressed = dressed_of(&ix);
        for s in ix["styles"].as_array().unwrap() {
            let style = s["id"].as_str().unwrap();
            let list = list_for(style, ix["trees"].as_array().unwrap(), &dressed);
            let mut ids = BTreeSet::new();
            for (id, kind) in &list {
                assert!(ids.insert(id.clone()), "{style}: {id} listed twice");
                assert!(*kind == SURFACE || *kind == DRESSED);
                assert!(labels.contains_key(*kind));
                // One label, from the data: dressed exactly when the library builds it as geometry.
                assert_eq!(
                    *kind == DRESSED,
                    dressed.iter().any(|d| &d.id == id),
                    "{style} {id}"
                );
            }
            for id in &trees {
                assert!(ids.contains(id), "{style} drops tree material {id}");
            }
            assert_eq!(ix["lists"][style]["materials"], list.len());
        }
        // Soil, dark loam: a Commons-built material, listed (dressed) in
        // Gothic Hand-Drawn and still drawn in that style.
        let loam = dressed
            .iter()
            .find(|d| d.id == "ground.soil.loam")
            .expect("dark loam is a dressed material");
        assert_eq!(loam.name, "Soil, dark loam");
        assert!(loam.styles.iter().any(|s| s == "WK16"), "{:?}", loam.styles);
        let gothic = list_for("WK16", ix["trees"].as_array().unwrap(), &dressed);
        assert!(gothic.contains(&("ground.soil.loam".to_owned(), DRESSED)));
        assert!(crate::linked::surface("material:ground.soil.loam", "WK16").is_some());
        assert!(crate::material_heap_styled("material-soil-dark-loam", "WK16").is_some());
    }

    #[test]
    fn the_wider_catalogue_is_kept_as_data_but_not_listed() {
        let ix = index();
        let catalog = Catalog::parse(RECIPES_JSON, MATERIALS_JSON).unwrap();
        assert!(
            catalog.rows.len() > 1000,
            "the catalogue keeps its {} rows",
            catalog.rows.len()
        );
        for s in ix["lists"].as_object().unwrap().values() {
            let n = s["materials"].as_u64().unwrap();
            assert!((48..200).contains(&n), "{n}");
        }
        // A catalogue material no tree uses still resolves as data.
        let row = catalog.row("horse.coat.bay").unwrap();
        catalog.encode(row).unwrap();
    }
}
