//! The voxel palette check (docs/VOXEL_STYLE.md, rules P1 to P5): a game's
//! block table (`voxel-blocks.json` in the app folder, or
//! `data/voxel-blocks.json` in its kit) against the bands in
//! `catalog/voxel-standard.json`.
//!
//! A game without a block table is not checked. A rule whose `basis` starts
//! with `code` fails the check (ERROR); `measured` and `proposed` warn until a
//! second project confirms them. The maths matches the game the standard
//! came from (Satoshi's Deep, `blocks::tests::the_ramps_keep_the_palette_rules`):
//! hue, saturation and value of the sRGB colours, and "warmer" as the drop in
//! hue distance to yellow (60 degrees).
//!
//! ```json
//! { "format": "evani-voxel-blocks/1",
//!   "blocks": [ { "id": "grass", "ramp": ["#344c22", "#4c662b", "#6b8033", "#989e42"] },
//!               { "id": "lava", "ramp": ["#993117", "#d95411", "#ff7708", "#ffb219"], "glow": 1.0 },
//!               { "id": "bedrock", "ramp": ["#27222b", "#352d38", "#463b47", "#594b57"], "dark": true } ] }
//! ```

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::check::Severity;

/// The block table's format line.
pub const FORMAT: &str = "evani-voxel-blocks/1";
/// The block table's file name.
pub const FILE: &str = "voxel-blocks.json";
/// The standard, from the engine root.
pub const STANDARD: &str = "catalog/voxel-standard.json";

const STEP_NAMES: [&str; 4] = ["shade", "base", "lit", "highlight"];

/// One finding: how bad, what is wrong, how to fix it.
#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    pub severity: Severity,
    pub what: String,
    pub fix: String,
}

impl Problem {
    fn new(severity: Severity, what: impl Into<String>, fix: impl Into<String>) -> Self {
        Self { severity, what: what.into(), fix: fix.into() }
    }
}

/// The game's block table: the app folder's first, then the kit's `data/`.
pub fn find(app_dir: &Path, kit_dir: &Path) -> Option<PathBuf> {
    [app_dir.join(FILE), kit_dir.join("data").join(FILE)].into_iter().find(|p| p.is_file())
}

/// A band `[low, high]` (either side open) and how a miss counts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    pub low: f64,
    pub high: f64,
    pub severity: Severity,
}

impl Band {
    fn holds(&self, x: f64) -> bool {
        x >= self.low - 1e-9 && x <= self.high + 1e-9
    }

    fn text(&self) -> String {
        match (self.low.is_finite(), self.high.is_finite()) {
            (true, true) => format!("{} to {}", num(self.low), num(self.high)),
            (false, true) => format!("at most {}", num(self.high)),
            (true, false) => format!("at least {}", num(self.low)),
            (false, false) => "any".to_string(),
        }
    }
}

/// The palette bands of `catalog/voxel-standard.json`.
#[derive(Debug, Clone, PartialEq)]
pub struct Bands {
    pub steps: usize,
    pub lit_step: usize,
    pub materials: Band,
    pub rise: Band,
    pub glow_rise: Band,
    pub hue_shift: Band,
    pub colder_step_max: f64,
    pub saturation_max: Band,
    pub value_max: Band,
    pub strong_saturation: f64,
    pub strong_value: f64,
    pub strong: Severity,
    pub lit_min: Band,
}

/// ERROR for a rule held in code, WARN for a measured or proposed one.
fn severity(basis: &str) -> Severity {
    if basis.starts_with("code") { Severity::Error } else { Severity::Warn }
}

fn entry<'a>(v: &'a Value, key: &str) -> Result<&'a Value, String> {
    let e = &v["palette"][key];
    if e.is_object() { Ok(e) } else { Err(format!("{STANDARD}: `palette.{key}` is missing")) }
}

fn basis(e: &Value) -> Severity {
    severity(e["basis"].as_str().unwrap_or("proposed"))
}

fn band_of(b: &Value, sev: Severity, key: &str) -> Result<Band, String> {
    let arr = b.as_array().filter(|a| a.len() == 2).ok_or_else(|| format!("{STANDARD}: `palette.{key}` band must be [low, high]"))?;
    let side = |x: &Value, open: f64| if x.is_null() { Ok(open) } else { x.as_f64().ok_or_else(|| format!("{STANDARD}: `palette.{key}` band holds a non-number")) };
    Ok(Band { low: side(&arr[0], f64::NEG_INFINITY)?, high: side(&arr[1], f64::INFINITY)?, severity: sev })
}

fn number(e: &Value, field: &str, key: &str) -> Result<f64, String> {
    e[field].as_f64().ok_or_else(|| format!("{STANDARD}: `palette.{key}.{field}` must be a number"))
}

impl Bands {
    /// Read the bands from the standard's JSON.
    pub fn from_standard(v: &Value) -> Result<Self, String> {
        let p1 = entry(v, "P1_ramp_steps")?;
        let steps = number(p1, "value", "P1_ramp_steps")? as usize;
        let lit_step = p1["lit_step"].as_u64().map_or(2, |n| n as usize);
        if steps != STEP_NAMES.len() || lit_step >= steps {
            return Err(format!("{STANDARD}: ramps have {} steps here (got {steps}, lit step {lit_step})", STEP_NAMES.len()));
        }
        let m = entry(v, "P1_world_materials_max")?;
        let p2 = entry(v, "P2_value_rise_per_step")?;
        let p3 = entry(v, "P3_hue_shift_over_ramp_deg")?;
        let s4 = entry(v, "P4_body_saturation_max")?;
        let v4 = entry(v, "P4_body_value_max")?;
        let p5 = entry(v, "P5_bright_and_strong")?;
        let l5 = entry(v, "P5_lit_value_min")?;
        let up = |e: &Value, key: &str| -> Result<Band, String> { Ok(Band { low: f64::NEG_INFINITY, high: number(e, "value", key)?, severity: basis(e) }) };
        Ok(Self {
            steps,
            lit_step,
            materials: band_of(&m["band"], basis(m), "P1_world_materials_max")?,
            rise: band_of(&p2["band"], basis(p2), "P2_value_rise_per_step")?,
            glow_rise: band_of(&p2["glowing_kinds"]["band"], basis(p2), "P2_value_rise_per_step.glowing_kinds")?,
            hue_shift: band_of(&p3["band"], basis(p3), "P3_hue_shift_over_ramp_deg")?,
            colder_step_max: number(p3, "colder_step_max_deg", "P3_hue_shift_over_ramp_deg")?,
            saturation_max: up(s4, "P4_body_saturation_max")?,
            value_max: up(v4, "P4_body_value_max")?,
            strong_saturation: number(p5, "saturation_over", "P5_bright_and_strong")?,
            strong_value: number(p5, "value_over", "P5_bright_and_strong")?,
            strong: basis(p5),
            lit_min: Band { low: number(l5, "value", "P5_lit_value_min")?, high: f64::INFINITY, severity: basis(l5) },
        })
    }
}

// The colour maths is evani-voxel's (one copy with the library's voxel blocks).
pub use evani_voxel::palette::{hex, hsv, warmer};
use evani_voxel::palette::num;

/// Every palette problem of a block table (already parsed) against `b`.
/// `shown` names the file in messages.
pub fn problems(table: &Value, b: &Bands, shown: &str) -> Vec<Problem> {
    let mut out = Vec::new();
    if table["format"].as_str() != Some(FORMAT) {
        out.push(Problem::new(Severity::Error, format!("{shown}: `format` is not \"{FORMAT}\""), format!("Start {shown} with \"format\": \"{FORMAT}\" (docs/VOXEL_STYLE.md \"The block table\").")));
        return out;
    }
    let Some(blocks) = table["blocks"].as_array() else {
        out.push(Problem::new(Severity::Error, format!("{shown}: no `blocks` list"), "Give the table a `blocks` list of { id, ramp } (docs/VOXEL_STYLE.md \"The block table\")."));
        return out;
    };
    if !b.materials.holds(blocks.len() as f64) {
        out.push(Problem::new(b.materials.severity, format!("{shown}: {} materials (band {})", blocks.len(), b.materials.text()), "Merge materials that read alike; a world keeps a small palette (docs/VOXEL_STYLE.md P1)."));
    }
    let mut seen = std::collections::BTreeSet::new();
    for (i, blk) in blocks.iter().enumerate() {
        let id = blk["id"].as_str().map_or_else(|| format!("#{i}"), str::to_string);
        if !seen.insert(id.clone()) {
            out.push(Problem::new(Severity::Error, format!("{shown}: block \"{id}\" is listed twice"), "Give every block its own id."));
        }
        out.extend(ramp_problems(blk, &id, b));
    }
    out
}

fn ramp_problems(blk: &Value, id: &str, b: &Bands) -> Vec<Problem> {
    let mut out = Vec::new();
    let colours: Option<Vec<[f64; 3]>> = blk["ramp"].as_array().map(|r| r.iter().filter_map(|c| c.as_str().and_then(hex)).collect());
    let n = blk["ramp"].as_array().map_or(0, Vec::len);
    let Some(rgb) = colours.filter(|c| c.len() == b.steps && n == b.steps) else {
        out.push(Problem::new(
            Severity::Error,
            format!("\"{id}\" ramp is not {} `#rrggbb` colours", b.steps),
            format!("Give \"{id}\" a ramp of {} colours, darkest first: {} (docs/VOXEL_STYLE.md P1).", b.steps, STEP_NAMES.join(", ")),
        ));
        return out;
    };
    let glow = blk["glow"].as_f64().is_some_and(|g| g > 0.0);
    let dark = blk["dark"].as_bool().unwrap_or(false);
    let r: Vec<[f64; 3]> = rgb.into_iter().map(hsv).collect();
    let rise = if glow { b.glow_rise } else { b.rise };
    for s in 0..b.steps - 1 {
        let (a, z) = (STEP_NAMES[s], STEP_NAMES[s + 1]);
        let dv = r[s + 1][2] - r[s][2];
        if !rise.holds(dv) {
            out.push(Problem::new(
                rise.severity,
                format!("\"{id}\" {a} to {z} rises {} in value (band {})", num(dv), rise.text()),
                format!("Space the steps evenly: move \"{id}\"'s {z} step {} or its {a} step the other way; measure from the reference (docs/VOXEL_STYLE.md P2).", if dv > rise.high { "down" } else { "up" }),
            ));
        }
        let w = warmer(r[s][0], r[s + 1][0]);
        if w < -b.colder_step_max {
            out.push(Problem::new(
                b.hue_shift.severity,
                format!("\"{id}\" gets colder from {a} to {z} (hue {} to {}, {} degrees away from yellow)", num(r[s][0]), num(r[s + 1][0]), num(-w)),
                format!("Turn \"{id}\"'s lighter steps towards yellow-orange and its darker steps towards violet (docs/VOXEL_STYLE.md P3)."),
            ));
        }
    }
    let shift = warmer(r[0][0], r[b.steps - 1][0]);
    if !b.hue_shift.holds(shift) {
        out.push(Problem::new(
            b.hue_shift.severity,
            format!("\"{id}\" hue shifts {} degrees towards yellow over the ramp (band {})", num(shift), b.hue_shift.text()),
            format!("Shift \"{id}\"'s hue {} across its four steps: lighter is warmer (docs/VOXEL_STYLE.md P3).", if shift < b.hue_shift.low { "more" } else { "less" }),
        ));
    }
    if !glow {
        for (s, c) in r.iter().enumerate() {
            let step = STEP_NAMES[s];
            if !b.saturation_max.holds(c[1]) {
                out.push(Problem::new(b.saturation_max.severity, format!("\"{id}\" {step} saturation {} (band {})", num(c[1]), b.saturation_max.text()), format!("Mute \"{id}\"'s {step} step: only glowing blocks are strongly coloured (docs/VOXEL_STYLE.md P4).")));
            }
            if !b.value_max.holds(c[2]) {
                out.push(Problem::new(b.value_max.severity, format!("\"{id}\" {step} value {} (band {})", num(c[2]), b.value_max.text()), format!("Darken \"{id}\"'s {step} step: only glowing blocks come near white (docs/VOXEL_STYLE.md P4).")));
            }
            if c[1] > b.strong_saturation && c[2] > b.strong_value {
                out.push(Problem::new(
                    b.strong,
                    format!("\"{id}\" {step} is both bright (value {}) and strongly coloured (saturation {})", num(c[2]), num(c[1])),
                    format!("Lower the saturation or the value of \"{id}\"'s {step} step, or mark the block as glowing if it gives light (docs/VOXEL_STYLE.md P5)."),
                ));
            }
        }
        let lit = r[b.lit_step][2];
        if !dark && !b.lit_min.holds(lit) {
            out.push(Problem::new(
                b.lit_min.severity,
                format!("\"{id}\" lit step value {} (band {})", num(lit), b.lit_min.text()),
                format!("Lighten \"{id}\"'s ramp, or add \"dark\": true if it is deliberately dark like bedrock or coal (docs/VOXEL_STYLE.md P5)."),
            ));
        }
    }
    out
}

/// The palette check for one game's block table file, with the standard
/// read from the engine `root`.
pub fn file_problems(root: &Path, file: &Path, shown: &str) -> Vec<Problem> {
    let read = |p: &Path| std::fs::read_to_string(p).map_err(|e| e.to_string()).and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string()));
    let bands = match read(&root.join(STANDARD)).and_then(|v| Bands::from_standard(&v)) {
        Ok(b) => b,
        Err(e) => return vec![Problem::new(Severity::Error, format!("the voxel standard can't be read: {e}"), format!("Restore {STANDARD} from the engine (it holds the palette bands)."))],
    };
    match read(file) {
        Ok(t) => problems(&t, &bands, shown),
        Err(e) => vec![Problem::new(Severity::Error, format!("{shown} can't be read: {e}"), format!("Fix {shown}: a JSON object with \"format\": \"{FORMAT}\" and a `blocks` list."))],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn standard() -> Value {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        serde_json::from_str(&std::fs::read_to_string(root.join(STANDARD)).unwrap()).unwrap()
    }

    fn bands() -> Bands {
        Bands::from_standard(&standard()).unwrap()
    }

    fn table(blocks: Value) -> Value {
        json!({ "format": FORMAT, "blocks": blocks })
    }

    /// The 15 ramps of Satoshi's Deep (its catalogue/blocks.json), which its
    /// own palette test holds to these rules: all pass here too.
    #[test]
    fn the_proving_games_ramps_pass() {
        let t = table(json!([
            { "id": "bedrock", "ramp": ["#27222b", "#352d38", "#463b47", "#594b57"], "dark": true },
            { "id": "stone", "ramp": ["#6f5f73", "#877486", "#9c8794", "#b59fa7"] },
            { "id": "dirt", "ramp": ["#4f3128", "#633f30", "#78503a", "#916949"] },
            { "id": "grass", "ramp": ["#344c22", "#4c662b", "#6b8033", "#989e42"] },
            { "id": "cobble", "ramp": ["#806a73", "#947e83", "#a89192", "#c2aaa5"] },
            { "id": "brick", "ramp": ["#947162", "#ad8e79", "#c7ad93", "#deccad"] },
            { "id": "plank", "ramp": ["#70402b", "#8a5434", "#a36c41", "#bd8a53"] },
            { "id": "roof", "ramp": ["#4c2e26", "#613b2f", "#784a36", "#996140"] },
            { "id": "sand", "ramp": ["#9e866f", "#b8a281", "#ccba91", "#e0d5a6"] },
            { "id": "gold-ore", "ramp": ["#8c490e", "#bf7213", "#e69b1c", "#ffcf40"], "glow": 0.9 },
            { "id": "coal-ore", "ramp": ["#1a181f", "#26242b", "#35313b", "#4a444f"], "dark": true },
            { "id": "lava", "ramp": ["#993117", "#d95411", "#ff7708", "#ffb219"], "glow": 1.0 },
            { "id": "gravel", "ramp": ["#61595e", "#756c70", "#8a7f80", "#a19591"] },
            { "id": "deep-stone", "ramp": ["#4b394c", "#5e485a", "#705664", "#876970"] },
            { "id": "timber", "ramp": ["#4d271c", "#633622", "#7d4829", "#996134"] }
        ]));
        let p = problems(&t, &bands(), "voxel-blocks.json");
        assert!(p.is_empty(), "{p:#?}");
    }

    /// The Voxel art style's own catalogue area (WK08, reset to the Satoshi's
    /// Deep standard): all 60 ramps pass with no warning, its block sizes are
    /// the standard's, and the standard names it.
    #[test]
    fn the_voxel_styles_own_palette_passes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let file = root.join("catalog/materials/voxel_palette.json");
        let p = file_problems(&root, &file, "voxel_palette.json");
        assert!(p.is_empty(), "{p:#?}");
        let t: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(t["style"], "WK08");
        assert_eq!(t["blocks"].as_array().map(Vec::len), Some(60));
        let s = standard();
        let edges: Vec<f64> = s["sizes"]["value"].as_array().unwrap().iter().map(|s| s["edge_m"].as_f64().unwrap()).collect();
        let sizes: Vec<f64> = t["block_sizes_m"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        assert_eq!(sizes, edges);
        let vs = &s["voxel_style"];
        assert_eq!(vs["palette"], "catalog/materials/voxel_palette.json");
        for area in ["town", "caves", "depths"] {
            assert_eq!(vs["light_presets"][area]["saturation"].as_f64(), Some(1.0), "P9: {area}");
        }
        assert_eq!((vs["tone"]["identity_below_linear"].as_f64(), vs["tone"]["screen_space_shading"].as_bool()), (Some(0.76), Some(false)), "P6, L8");
    }

    #[test]
    fn the_bands_come_from_the_catalog_with_their_severity() {
        let b = bands();
        assert_eq!((b.steps, b.lit_step), (4, 2));
        assert_eq!((b.rise.low, b.rise.high, b.rise.severity), (0.045, 0.26, Severity::Error), "P2 is held in code");
        assert_eq!(b.hue_shift.severity, Severity::Warn, "P3 is measured");
        assert_eq!((b.materials.high, b.materials.severity), (128.0, Severity::Warn), "P1 world size is proposed");
        assert_eq!((b.lit_min.low, b.lit_min.severity), (0.40, Severity::Error));
    }

    #[test]
    fn a_lime_grass_and_a_grey_stone_fail_with_a_fix() {
        let t = table(json!([
            // The old lime grass: saturated, bright, a flat hue.
            { "id": "lime", "ramp": ["#4a8a10", "#66b014", "#86d81a", "#a8ff30"] },
            // Neutral grey: no hue shift at all, and the top step jumps.
            { "id": "grey", "ramp": ["#505050", "#606060", "#707070", "#c0c0c0"] }
        ]));
        let p = problems(&t, &bands(), "voxel-blocks.json");
        let has = |id: &str, word: &str| p.iter().any(|x| x.what.contains(&format!("\"{id}\"")) && x.what.contains(word));
        assert!(has("lime", "saturation"), "{p:#?}");
        assert!(has("lime", "bright"), "{p:#?}");
        assert!(has("grey", "hue shifts 0"), "{p:#?}");
        assert!(p.iter().any(|x| x.what.contains("\"grey\" lit to highlight rises") && x.severity == Severity::Error), "{p:#?}");
        assert!(p.iter().all(|x| x.fix.contains("docs/VOXEL_STYLE.md")), "every fix names the guide");
    }

    #[test]
    fn a_colder_step_a_dark_lit_step_and_a_bad_table_are_named() {
        let t = table(json!([
            // Lighter but colder: towards blue.
            { "id": "cold", "ramp": ["#6b5a3c", "#76684f", "#7e7a6c", "#8a8f98"] },
            // Dark without saying so.
            { "id": "murk", "ramp": ["#1d1a22", "#2a2530", "#38303d", "#4a404f"] },
            { "id": "short", "ramp": ["#000000", "#111111"] },
            { "id": "short", "ramp": ["#000000", "#111111", "#222222", "nope"] }
        ]));
        let p = problems(&t, &bands(), "voxel-blocks.json");
        assert!(p.iter().any(|x| x.what.contains("\"cold\" gets colder")), "{p:#?}");
        assert!(p.iter().any(|x| x.what.contains("\"murk\" lit step value") && x.severity == Severity::Error), "{p:#?}");
        assert_eq!(p.iter().filter(|x| x.what.contains("\"short\" ramp is not 4")).count(), 2, "{p:#?}");
        assert!(p.iter().any(|x| x.what.contains("listed twice")), "{p:#?}");
        let bad = problems(&json!({ "format": "other/1", "blocks": [] }), &bands(), "voxel-blocks.json");
        assert!(bad.len() == 1 && bad[0].what.contains("format"), "{bad:#?}");
    }

    #[test]
    fn too_many_materials_only_warn() {
        let one = json!({ "id": "x", "ramp": ["#6f5f73", "#877486", "#9c8794", "#b59fa7"] });
        let many: Vec<Value> = (0..129).map(|i| { let mut b = one.clone(); b["id"] = json!(format!("b{i}")); b }).collect();
        let p = problems(&table(Value::Array(many)), &bands(), "voxel-blocks.json");
        assert_eq!(p.len(), 1, "{p:#?}");
        assert_eq!(p[0].severity, Severity::Warn);
        assert!(p[0].what.contains("129 materials"));
    }

    #[test]
    fn the_table_is_found_in_the_app_then_the_kit_and_read_from_disk() {
        let dir = std::env::temp_dir().join(format!("evani-voxel-find-{}", std::process::id()));
        let (app, kit) = (dir.join("app"), dir.join("kit"));
        std::fs::create_dir_all(kit.join("data")).unwrap();
        std::fs::create_dir_all(&app).unwrap();
        assert_eq!(find(&app, &kit), None, "no table, no check");
        std::fs::write(kit.join("data").join(FILE), r##"{"format":"evani-voxel-blocks/1","blocks":[{"id":"g","ramp":["#344c22","#4c662b","#6b8033","#989e42"]}]}"##).unwrap();
        let found = find(&app, &kit).unwrap();
        assert!(found.ends_with(Path::new("data").join(FILE)));
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(file_problems(&root, &found, "kit/data/voxel-blocks.json").is_empty());
        std::fs::write(app.join(FILE), "{ not json").unwrap();
        assert_eq!(find(&app, &kit).unwrap(), app.join(FILE), "the app's table wins");
        let p = file_problems(&root, &app.join(FILE), "app/voxel-blocks.json");
        assert!(p.len() == 1 && p[0].what.contains("can't be read"), "{p:#?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The engine's built-in bands (the library's voxel blocks are held to
    /// them) are the catalogue's.
    #[test]
    fn the_built_in_bands_are_the_catalogs() {
        let b = bands();
        let s = evani_voxel::palette::Bands::STANDARD;
        let same = |x: &Band, y: &evani_voxel::palette::Band| x.low == y.low && x.high == y.high && (x.severity == Severity::Error) == y.fails;
        assert_eq!((b.steps, b.lit_step, b.colder_step_max, b.strong_saturation, b.strong_value), (s.steps, s.lit_step, s.colder_step_max, s.strong_saturation, s.strong_value));
        assert_eq!(b.strong == Severity::Error, s.strong_fails);
        for (x, y) in [(&b.materials, &s.materials), (&b.rise, &s.rise), (&b.glow_rise, &s.glow_rise), (&b.hue_shift, &s.hue_shift), (&b.saturation_max, &s.saturation_max), (&b.value_max, &s.value_max), (&b.lit_min, &s.lit_min)] {
            assert!(same(x, y), "{x:?} vs {y:?}");
        }
    }

    #[test]
    fn hue_and_warmth_match_the_proving_game() {
        let h = hsv([1.0, 0.0, 0.0]);
        assert_eq!(h, [0.0, 1.0, 1.0]);
        assert!((warmer(277.0, 334.0) - 57.0).abs() < 1e-9, "mauve stone warms towards red");
        assert!((warmer(16.0, 23.0) - 7.0).abs() < 1e-9);
        assert!(warmer(60.0, 200.0) < 0.0, "towards blue is colder");
        assert_eq!(hex("#ff8000"), Some([1.0, 128.0 / 255.0, 0.0]));
        assert_eq!(hex("ff8000"), None);
        assert_eq!(num(0.2900), "0.29");
    }
}
