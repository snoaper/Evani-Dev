//! The official material palette: 48 surfaces in 12 families, one palette
//! for every art style (DECISIONS.md, 2026-12-07: "one 48-material palette
//! for every style; the wider catalogue stays as data"). It was authored in
//! the Gothic Hand-Drawn style (`WK16`, its home style), so Gothic keeps the
//! authored blocks byte for byte; every other style converts them with its
//! own material treatment from the style table
//! (`kits/evani-kit-material-view/data/styles.json`, `render`: desaturate,
//! value, posterize, dither), the same treatment the material library draws
//! a catalogue material with in that style. Only the colour slots change:
//! the recipe, variant, extras, numbers (every control) and seed are the
//! palette's own in every style. The same catalogue records drive authored
//! surfaces and the Commons material swatch.

use crate::block::{dequantise, quantise};
use crate::catalog::{Catalog, RECIPES_JSON, Row};
use crate::Block;
use serde_json::{Value, json};

/// The palette's home style (the one it was authored in).
pub const STYLE: &str = "WK16";
pub const SLUG: &str = "gothic";
pub const DATA: &str = include_str!("../../../catalog/materials/wk16.json");
/// The style table every style's material treatment comes from.
pub const STYLES_JSON: &str = include_str!("../../../kits/evani-kit-material-view/data/styles.json");

/// A style's colour treatment of a material (styles.json `render`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grade {
    /// Grey the colours (0 = none, 1 = grey).
    pub desaturate: f32,
    /// Brightness multiplier.
    pub value: f32,
    /// Colour levels per channel (0 = off).
    pub posterize: u32,
}

impl Default for Grade {
    fn default() -> Self {
        Self { desaturate: 0.0, value: 1.0, posterize: 0 }
    }
}

fn to_linear(c: u8) -> f32 {
    let s = f32::from(c) / 255.0;
    if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
}

fn to_srgb(l: f32) -> u8 {
    let l = if l.is_finite() { l.clamp(0.0, 1.0) } else { 0.0 };
    let s = if l <= 0.003_130_8 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0 + 0.5).floor().clamp(0.0, 255.0) as u8
}

fn luma(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

impl Grade {
    /// A linear colour in this treatment.
    pub fn apply(&self, c: [f32; 3]) -> [f32; 3] {
        let l = luma(c);
        let keep = 1.0 - self.desaturate.clamp(0.0, 1.0);
        let mut out = c.map(|x| ((l + (x - l) * keep) * self.value).clamp(0.0, 1.0));
        if self.posterize > 1 {
            let n = (self.posterize - 1) as f32;
            out = out.map(|x| to_linear(((f32::from(to_srgb(x)) / 255.0 * n).round() / n * 255.0).round() as u8));
        }
        out
    }

    /// The colour this treatment was applied to (posterize can't be undone;
    /// a colour the treatment clipped comes back clipped).
    pub fn invert(&self, c: [f32; 3]) -> [f32; 3] {
        let v = if self.value > 1e-3 { self.value } else { 1.0 };
        let c = c.map(|x| x / v);
        let l = luma(c);
        let keep = (1.0 - self.desaturate.clamp(0.0, 1.0)).max(1e-3);
        c.map(|x| (l + (x - l) / keep).clamp(0.0, 1.0))
    }
}

/// One art style as the palette sees it.
#[derive(Clone, Debug)]
pub struct StyleLook {
    /// `WK01`..`WK24`.
    pub id: String,
    /// The style's full name ("Cinematic Realism").
    pub name: String,
    /// Its short name ("Realism").
    pub short: String,
    /// The id Evani.commons' style list uses (`gothic`, `pixelhd`;
    /// Cinematic Realism is `photoreal` there).
    pub tab_id: String,
    pub grade: Grade,
    /// The style's whole `render` treatment, for a swatch that draws its
    /// light too (bands, outline, dither, cubes).
    pub render: Value,
}

fn squash(s: &str) -> String {
    s.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect()
}

/// The 24 styles, in the style bar's order (read once).
pub fn styles() -> Result<&'static [StyleLook], String> {
    static TABLE: std::sync::OnceLock<Result<Vec<StyleLook>, String>> = std::sync::OnceLock::new();
    TABLE.get_or_init(read_styles).as_deref().map_err(Clone::clone)
}

/// The style table's entry for a style name ([`style_id`]).
pub fn style(name: &str) -> Option<&'static StyleLook> {
    let id = style_id(name)?;
    styles().ok()?.iter().find(|s| s.id == id)
}

fn read_styles() -> Result<Vec<StyleLook>, String> {
    let data: Value = serde_json::from_str(STYLES_JSON).map_err(|e| e.to_string())?;
    let list = array(&data, "styles")?;
    let mut out = Vec::with_capacity(list.len());
    for s in list {
        let id = string(s, "id")?.to_owned();
        let render = s.get("render").cloned().unwrap_or(Value::Null);
        let num = |k: &str, or: f32| render.get(k).and_then(Value::as_f64).map_or(or, |x| x as f32);
        let mono = render.get("dither").and_then(Value::as_bool).unwrap_or(false);
        let grade = Grade {
            desaturate: if mono { 1.0 } else { num("desaturate", 0.0).clamp(0.0, 1.0) },
            value: num("value", 1.0).clamp(0.0, 2.0),
            posterize: render.get("posterize").and_then(Value::as_u64).unwrap_or(0).min(64) as u32,
        };
        let short = string(s, "short")?.to_owned();
        let tab_id = if id == "WK24" { "photoreal".to_owned() } else { squash(&short) };
        out.push(StyleLook { name: string(s, "name")?.to_owned(), short, tab_id, grade, render, id });
    }
    if out.len() != 24 {
        return Err(format!("the style table has {} styles, not 24", out.len()));
    }
    Ok(out)
}

/// The style a name means: a `WK` id, a full or short name, or the tab's id
/// (case, spaces and punctuation ignored; `photoreal` and `realism` are
/// Cinematic Realism).
pub fn style_id(name: &str) -> Option<String> {
    let want = squash(name);
    if want.is_empty() {
        return None;
    }
    styles().ok()?.iter()
        .find(|s| [squash(&s.id), squash(&s.name), squash(&s.short), s.tab_id.clone()].contains(&want))
        .map(|s| s.id.clone())
}

#[derive(Clone, Debug)]
pub struct Control {
    pub id: String,
    pub label: String,
    pub byte: usize,
    pub min: f32,
    pub max: f32,
}

#[derive(Clone, Debug)]
pub struct Material {
    pub id: String,
    pub name: String,
    pub family: String,
    pub recipe: String,
    pub source: Option<String>,
    /// The block in the style it was resolved in (the authored Gothic block
    /// in the palette itself).
    pub block: Block,
    pub scale: f32,
    pub blend: bool,
    pub controls: Vec<Control>,
    /// How many colour slots (bytes 4.. in threes) the recipe has.
    pub colour_slots: usize,
    /// The style this block is in (`WK01`..`WK24`).
    pub style: String,
}

impl Material {
    /// The same material in style `look`: the home style keeps the authored
    /// block; any other converts the natural colours (the home treatment
    /// undone) with the style's treatment. Everything else stays.
    pub fn in_style(&self, look: &StyleLook) -> Material {
        let mut m = self.clone();
        m.style = look.id.clone();
        if look.id == STYLE {
            return m;
        }
        let home = styles().ok().and_then(|s| s.iter().find(|s| s.id == STYLE)).map_or_else(Grade::default, |s| s.grade);
        for slot in 0..self.colour_slots.min(3) {
            let at = 4 + 3 * slot;
            let authored = [0, 1, 2].map(|k| to_linear(self.block.0[at + k]));
            let natural = home.invert(authored);
            let styled = look.grade.apply(natural);
            for (byte, c) in m.block.0[at..at + 3].iter_mut().zip(styled) {
                *byte = to_srgb(c);
            }
        }
        m
    }

    pub fn value(&self, control: &Control) -> f32 {
        dequantise(self.block.0[control.byte], control.min, control.max)
    }

    /// Only controls that the recipe consumes can be applied. Unknown
    /// names and invalid values are errors so saved tunes can't silently
    /// render at different values than the ones shown to the author.
    pub fn tuned(&self, values: &[(&str, f32)]) -> Result<Block, String> {
        let mut block = self.block;
        for &(name, value) in values {
            let control = self.controls.iter().find(|c| c.id == name)
                .ok_or_else(|| format!("{} has no {name} control", self.id))?;
            if !value.is_finite() || !(control.min..=control.max).contains(&value) {
                return Err(format!("{} {name} outside {}..{}", self.id, control.min, control.max));
            }
            block.0[control.byte] = quantise(value, control.min, control.max);
        }
        Ok(block)
    }
}

#[derive(Debug)]
pub struct Palette {
    pub materials: Vec<Material>,
}

fn array<'a>(node: &'a Value, key: &str) -> Result<&'a [Value], String> {
    node[key].as_array().map(Vec::as_slice).ok_or_else(|| format!("WK16 needs an array for {key}"))
}

fn string<'a>(node: &'a Value, key: &str) -> Result<&'a str, String> {
    node[key].as_str().ok_or_else(|| format!("WK16 needs a string for {key}"))
}

fn label(id: &str) -> String {
    match id {
        "rough" => "Roughness".into(),
        "metal" => "Metallic reflection".into(),
        other => other.replace('_', " "),
    }
}

impl Palette {
    pub fn bundled() -> Result<Self, String> {
        Self::parse(DATA)
    }

    pub fn parse(data: &str) -> Result<Self, String> {
        let data: Value = serde_json::from_str(data).map_err(|e| e.to_string())?;
        if data["version"] != 1 || data["style"] != STYLE || data["slug"] != SLUG {
            return Err("Invalid WK16 palette identity".into());
        }
        let mut materials = Vec::new();
        let mut ids = std::collections::BTreeSet::new();
        let mut family_ids = std::collections::BTreeSet::new();
        let families = array(&data, "families")?;
        if families.len() != 12 {
            return Err("WK16 needs twelve material families".into());
        }
        // The families encode with the same variants, ranges and byte
        // layout as the rest of the material catalogue.
        let catalog = Catalog::parse(RECIPES_JSON, r#"{"version":1,"rows":[]}"#).map_err(|e| e.to_string())?;
        for family in families {
            let family_id = string(family, "id")?;
            let recipe_id = string(family, "recipe")?;
            let entries = array(family, "materials")?;
            if !family_ids.insert(family_id) || entries.len() != 4 {
                return Err(format!("WK16 family {family_id} must have four entries and a unique id"));
            }
            for entry in entries {
                let id = format!("wk16.{}", string(entry, "id")?);
                if !ids.insert(id.clone()) {
                    return Err(format!("Duplicate WK16 material {id}"));
                }
                let name = string(entry, "name")?;
                let variant = string(entry, "variant")?;
                let raw = entry["block"].as_str();
                let params = if raw.is_some() {
                    json!({"variant": variant})
                } else {
                    json!({
                        "variant": variant,
                        "colours": array(entry, "colours")?,
                        "extras": array(entry, "extras")?,
                        "numbers": entry["numbers"],
                    })
                };
                let row = Row {
                    id: id.clone(), name: name.into(), category: family_id.into(), subcategory: STYLE.into(),
                    recipe: recipe_id.into(), params: params.as_object().cloned().ok_or("WK16 params must be an object")?,
                    conditions: vec![], cond_defaults: Default::default(), batch: 1, status: "ready".into(),
                    search_words: String::new(), look_note: String::new(), exists_today: String::new(),
                };
                let recipe = catalog.recipe_for(&row).map_err(|e| e.to_string())?;
                let mut block = catalog.encode(&row).map_err(|e| e.to_string())?;
                if let Some(raw) = raw {
                    let exact = Block::from_hex(raw).map_err(|e| e.to_string())?;
                    if exact.0[0] != block.0[0] || exact.0[1] != block.0[1] {
                        return Err(format!("{id} source block doesn't match its recipe and variant"));
                    }
                    block = exact;
                }
                let blend = recipe_id == "glass";
                let scale = entry["scale"].as_f64().unwrap_or(2.0) as f32;
                if !scale.is_finite() || scale <= 0. {
                    return Err(format!("{id} needs a positive scale"));
                }
                let specs = entry["controls"].as_array().map_or(array(family, "controls")?, Vec::as_slice);
                let mut controls = Vec::new();
                for spec in specs {
                    let name = spec.as_str().or_else(|| spec[0].as_str()).ok_or("WK16 needs a named control")?;
                    let (i, n) = recipe.numbers.iter().enumerate().find(|(_, n)| n.name == name)
                        .ok_or_else(|| format!("Unknown {recipe_id} control {name}"))?;
                    if controls.iter().any(|c: &Control| c.byte == 13 + i) {
                        return Err(format!("Duplicate control {name} in {id}"));
                    }
                    controls.push(Control {
                        id: name.into(), label: spec[1].as_str().map_or_else(|| label(name), str::to_owned),
                        byte: 13 + i, min: n.min, max: n.max,
                    });
                }
                if entry["seed_control"].as_bool().unwrap_or(true) {
                    controls.push(Control { id: "seed".into(), label: "Pattern seed".into(), byte: 23, min: 0., max: 255. });
                }
                let source = entry["source"].as_str().map(str::to_owned);
                materials.push(Material {
                    id, name: name.into(), family: family_id.into(), recipe: recipe_id.into(), block, scale, blend, controls, source,
                    colour_slots: recipe.colours.len(), style: STYLE.into(),
                });
            }
        }
        Ok(Self { materials })
    }

    /// Material `id` (`wk16.<name>`) in art style `style` (any name
    /// [`style_id`] knows); `None` for an unknown style or material.
    pub fn resolve(&self, style: &str, id: &str) -> Option<Material> {
        let look = style_of(style)?;
        self.materials.iter().find(|m| m.id == id).map(|m| m.in_style(look))
    }

    /// The whole palette in art style `style`, in palette order.
    pub fn for_style(&self, style: &str) -> Option<Vec<Material>> {
        let look = style_of(style)?;
        Some(self.materials.iter().map(|m| m.in_style(look)).collect())
    }
}

/// The home style's old name (`gothic`) is still the palette's slug.
fn style_of(name: &str) -> Option<&'static StyleLook> {
    if name == SLUG { style(STYLE) } else { style(name) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn wk16_has_48_distinct_live_recipe_blocks_and_every_control_can_change_its_field() {
        let palette = Palette::bundled().unwrap();
        assert_eq!(palette.materials.len(), 48);
        let mut blocks = BTreeSet::new();
        for m in &palette.materials {
            let b = m.block;
            assert!(blocks.insert(b.0), "{} duplicates a block", m.id);
            assert!(crate::shader::stage_recipe(b.0[0]).is_some(), "{} has no shader", m.id);
            assert_eq!(palette.resolve("WK16", &m.id).unwrap().block, b);
            assert_eq!(palette.resolve("gothic", &m.id).unwrap().block, b);
            assert_eq!(palette.resolve("Gothic Hand-Drawn", &m.id).unwrap().block, b);
            assert!(palette.resolve("WK15", &m.id).is_some(), "every style has the palette");
            assert!(palette.resolve("WK99", &m.id).is_none());
            assert!(m.tuned(&[("missing", 0.)]).is_err());
            for c in &m.controls {
                assert!(m.tuned(&[(&c.id, f32::NAN)]).is_err());
                assert_eq!(m.tuned(&[(&c.id, m.value(c))]).unwrap(), b);
                let lo = m.tuned(&[(&c.id, c.min)]).unwrap();
                let hi = m.tuned(&[(&c.id, c.max)]).unwrap();
                let differences: Vec<_> = (0..32).filter(|&i| lo.0[i] != hi.0[i]).collect();
                assert_eq!(differences, [c.byte], "{} {}", m.id, c.id);
            }
        }
    }

    /// The owner, 2026-12-07: "I wanted the 48 to apply to every style."
    /// Every style resolves the same 48, each a distinct, valid recipe block
    /// in that style's own look, and every control still moves only its own
    /// field.
    #[test]
    fn every_style_resolves_all_48_to_distinct_valid_blocks_with_working_controls() {
        let palette = Palette::bundled().unwrap();
        let catalog = Catalog::parse(RECIPES_JSON, r#"{"version":1,"rows":[]}"#).unwrap();
        let all = styles().unwrap();
        assert_eq!(all.len(), 24);
        let mut looks = BTreeSet::new();
        for look in all {
            let set = palette.for_style(&look.id).unwrap();
            assert_eq!(set.len(), 48, "{}", look.id);
            let mut blocks = BTreeSet::new();
            let mut ids = BTreeSet::new();
            for (m, home) in set.iter().zip(&palette.materials) {
                let b = m.block.0;
                assert_eq!(m.id, home.id);
                assert_eq!(m.style, look.id);
                assert!(ids.insert(m.id.clone()));
                assert!(blocks.insert(b), "{} {} duplicates a block", look.id, m.id);
                // A valid recipe block: a compiled shader, the same recipe,
                // a variant the recipe has, the same numbers and seed.
                assert!(crate::shader::stage_recipe(b[0]).is_some(), "{} {}", look.id, m.id);
                let recipe = catalog.recipes.iter().find(|r| r.code == b[0]).unwrap();
                assert_eq!(recipe.id, m.recipe);
                assert!(usize::from(b[1]) < recipe.variants.len());
                assert_eq!(b[..4], home.block.0[..4], "{} {}: recipe, variant and extras", look.id, m.id);
                assert_eq!(b[13..], home.block.0[13..], "{} {}: numbers and seed", look.id, m.id);
                assert_eq!(palette.resolve(&look.tab_id, &m.id).unwrap().block, m.block, "{}", look.tab_id);
                for c in &m.controls {
                    let lo = m.tuned(&[(&c.id, c.min)]).unwrap();
                    let hi = m.tuned(&[(&c.id, c.max)]).unwrap();
                    let differences: Vec<_> = (0..32).filter(|&i| lo.0[i] != hi.0[i]).collect();
                    assert_eq!(differences, [c.byte], "{} {} {}", look.id, m.id, c.id);
                }
            }
            looks.insert(set.iter().flat_map(|m| m.block.0).collect::<Vec<_>>());
        }
        // Styles whose treatment changes colour give their own blocks.
        // Styles with the same colour treatment (Retro 3D and Comic both
        // posterize to six levels) share blocks and differ in their light.
        let grades: BTreeSet<_> = all.iter().map(|s| (s.grade.desaturate.to_bits(), s.grade.value.to_bits(), s.grade.posterize)).collect();
        assert_eq!(looks.len(), grades.len(), "one look per colour treatment (Gothic's is the authored one)");
        assert!(looks.len() >= 10);
    }

    #[test]
    fn the_home_style_is_the_authored_palette_and_its_treatment_round_trips() {
        let palette = Palette::bundled().unwrap();
        let home = style(STYLE).unwrap();
        assert_eq!(home.name, "Gothic Hand-Drawn");
        assert_eq!(style("photoreal").unwrap().id, "WK24");
        assert_eq!(style("Cinematic Realism").unwrap().id, "WK24");
        assert_eq!(style("pixelhd").unwrap().id, "WK10");
        assert_eq!(style("gothic").unwrap().id, STYLE);
        for m in &palette.materials {
            for slot in 0..m.colour_slots {
                let at = 4 + 3 * slot;
                let authored = [0, 1, 2].map(|k| to_linear(m.block.0[at + k]));
                let natural = home.grade.invert(authored);
                if natural.iter().any(|&x| x >= 1.0) {
                    continue; // clipped: the authored colour is kept by the home style anyway
                }
                let back = home.grade.apply(natural).map(to_srgb);
                for k in 0..3 {
                    let d = i16::from(back[k]) - i16::from(m.block.0[at + k]);
                    assert!(d.abs() <= 1, "{} slot {slot}: {back:?}", m.id);
                }
            }
        }
        // Realism undoes the Gothic darkening: its colours are lighter.
        let real = palette.for_style("WK24").unwrap();
        let lum = |b: &Block| (4..7).map(|i| u32::from(b.0[i])).sum::<u32>();
        let lighter = real.iter().zip(&palette.materials).filter(|(r, g)| lum(&r.block) > lum(&g.block)).count();
        assert!(lighter >= 40, "{lighter} of 48 lighter in Cinematic Realism");
        // The monochrome dither style keeps only grey.
        for m in palette.for_style("WK21").unwrap() {
            let c = &m.block.0[4..7];
            assert!(c.iter().max().unwrap() - c.iter().min().unwrap() <= 1, "{} {c:?}", m.id);
        }
    }
}
