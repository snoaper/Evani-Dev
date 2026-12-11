//! The voxel palette rules (docs/VOXEL_STYLE.md P1 to P5), the one copy:
//! `cargo xtask check` reads a game's `voxel-blocks.json` through it
//! (tools/evani-guide/src/voxel.rs, which reads the bands from
//! `catalog/voxel-standard.json`), and the library's voxel blocks are held
//! to [`Bands::STANDARD`] by their tests. The maths matches the game the
//! standard came from (Satoshi's Deep, `blocks::tests::the_ramps_keep_the_palette_rules`):
//! hue, saturation and value of the sRGB colours, and "warmer" as the drop in
//! hue distance to yellow (60 degrees).

/// The four steps of a ramp, darkest first (P1).
pub const STEP_NAMES: [&str; 4] = ["shade", "base", "lit", "highlight"];

/// A band `[low, high]` (either side open: an infinity) and whether a miss
/// fails the work (a rule held in code) or only warns (measured, proposed).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    pub low: f64,
    pub high: f64,
    pub fails: bool,
}

impl Band {
    /// Whether `x` is inside (with a hair of slack for rounding).
    pub fn holds(&self, x: f64) -> bool {
        x >= self.low - 1e-9 && x <= self.high + 1e-9
    }

    /// The band in words: "0.045 to 0.26", "at most 128".
    pub fn text(&self) -> String {
        match (self.low.is_finite(), self.high.is_finite()) {
            (true, true) => format!("{} to {}", num(self.low), num(self.high)),
            (false, true) => format!("at most {}", num(self.high)),
            (true, false) => format!("at least {}", num(self.low)),
            (false, false) => "any".to_string(),
        }
    }
}

/// The palette bands (the standard's `palette` entries).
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
    pub strong_fails: bool,
    pub lit_min: Band,
}

const OPEN: f64 = f64::INFINITY;

impl Bands {
    /// The bands of `catalog/voxel-standard.json` as built into the engine
    /// (evani-guide's `the_built_in_bands_are_the_catalogs` holds them equal).
    pub const STANDARD: Bands = Bands {
        steps: 4,
        lit_step: 2,
        materials: Band { low: -OPEN, high: 128.0, fails: false },
        rise: Band { low: 0.045, high: 0.26, fails: true },
        glow_rise: Band { low: 0.0, high: 0.26, fails: true },
        hue_shift: Band { low: 8.0, high: 60.0, fails: false },
        colder_step_max: 1.0,
        saturation_max: Band { low: -OPEN, high: 0.7, fails: false },
        value_max: Band { low: -OPEN, high: 0.9, fails: false },
        strong_saturation: 0.5,
        strong_value: 0.8,
        strong_fails: false,
        lit_min: Band { low: 0.4, high: OPEN, fails: true },
    };
}

/// One finding: whether it fails, what is wrong, how to fix it.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub fails: bool,
    pub what: String,
    pub fix: String,
}

impl Finding {
    pub fn new(fails: bool, what: impl Into<String>, fix: impl Into<String>) -> Self {
        Self { fails, what: what.into(), fix: fix.into() }
    }
}

/// Hue (degrees), saturation and value of an sRGB colour (0..1 a channel).
pub fn hsv(c: [f64; 3]) -> [f64; 3] {
    let (max, min) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    let d = max - min;
    let h = if d <= 1e-9 {
        0.0
    } else if max == c[0] {
        60.0 * ((c[1] - c[2]) / d).rem_euclid(6.0)
    } else if max == c[1] {
        60.0 * ((c[2] - c[0]) / d + 2.0)
    } else {
        60.0 * ((c[0] - c[1]) / d + 4.0)
    };
    [h, if max <= 1e-9 { 0.0 } else { d / max }, max]
}

/// How much warmer hue `b` is than hue `a`: the drop in distance to yellow
/// (60 degrees). Negative: colder.
pub fn warmer(a: f64, b: f64) -> f64 {
    let dist = |h: f64| {
        let d = (h - 60.0).rem_euclid(360.0);
        d.min(360.0 - d)
    };
    dist(a) - dist(b)
}

/// `#rrggbb` to sRGB 0..1.
pub fn hex(s: &str) -> Option<[f64; 3]> {
    let h = s.strip_prefix('#')?;
    if h.len() != 6 || !h.is_ascii() {
        return None;
    }
    let ch = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok().map(|x| f64::from(x) / 255.0);
    Some([ch(0)?, ch(2)?, ch(4)?])
}

/// `0xRRGGBB` to sRGB 0..1.
pub fn rgb(c: u32) -> [f64; 3] {
    [(c >> 16) & 255, (c >> 8) & 255, c & 255].map(|x| f64::from(x) / 255.0)
}

/// A number as the messages show it: at most three decimals, no trailing zeros.
pub fn num(x: f64) -> String {
    let s = format!("{x:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".to_string() } else { s.to_string() }
}

/// The world's material count against P1.
pub fn material_count(n: usize, b: &Bands, shown: &str) -> Option<Finding> {
    (!b.materials.holds(n as f64)).then(|| {
        Finding::new(b.materials.fails, format!("{shown}: {n} materials (band {})", b.materials.text()), "Merge materials that read alike; a world keeps a small palette (docs/VOXEL_STYLE.md P1).")
    })
}

/// Every palette finding of one ramp (`rgb`: its sRGB colours, darkest
/// first; `glow`: the block gives light; `dark`: deliberately dark).
pub fn ramp_findings(id: &str, rgb: &[[f64; 3]], glow: bool, dark: bool, b: &Bands) -> Vec<Finding> {
    let mut out = Vec::new();
    if rgb.len() != b.steps {
        out.push(Finding::new(
            true,
            format!("\"{id}\" ramp is not {} `#rrggbb` colours", b.steps),
            format!("Give \"{id}\" a ramp of {} colours, darkest first: {} (docs/VOXEL_STYLE.md P1).", b.steps, STEP_NAMES.join(", ")),
        ));
        return out;
    }
    let r: Vec<[f64; 3]> = rgb.iter().copied().map(hsv).collect();
    let rise = if glow { b.glow_rise } else { b.rise };
    for s in 0..b.steps - 1 {
        let (a, z) = (STEP_NAMES[s], STEP_NAMES[s + 1]);
        let dv = r[s + 1][2] - r[s][2];
        if !rise.holds(dv) {
            out.push(Finding::new(
                rise.fails,
                format!("\"{id}\" {a} to {z} rises {} in value (band {})", num(dv), rise.text()),
                format!("Space the steps evenly: move \"{id}\"'s {z} step {} or its {a} step the other way; measure from the reference (docs/VOXEL_STYLE.md P2).", if dv > rise.high { "down" } else { "up" }),
            ));
        }
        let w = warmer(r[s][0], r[s + 1][0]);
        if w < -b.colder_step_max {
            out.push(Finding::new(
                b.hue_shift.fails,
                format!("\"{id}\" gets colder from {a} to {z} (hue {} to {}, {} degrees away from yellow)", num(r[s][0]), num(r[s + 1][0]), num(-w)),
                format!("Turn \"{id}\"'s lighter steps towards yellow-orange and its darker steps towards violet (docs/VOXEL_STYLE.md P3)."),
            ));
        }
    }
    let shift = warmer(r[0][0], r[b.steps - 1][0]);
    if !b.hue_shift.holds(shift) {
        out.push(Finding::new(
            b.hue_shift.fails,
            format!("\"{id}\" hue shifts {} degrees towards yellow over the ramp (band {})", num(shift), b.hue_shift.text()),
            format!("Shift \"{id}\"'s hue {} across its four steps: lighter is warmer (docs/VOXEL_STYLE.md P3).", if shift < b.hue_shift.low { "more" } else { "less" }),
        ));
    }
    if !glow {
        for (s, c) in r.iter().enumerate() {
            let step = STEP_NAMES[s];
            if !b.saturation_max.holds(c[1]) {
                out.push(Finding::new(b.saturation_max.fails, format!("\"{id}\" {step} saturation {} (band {})", num(c[1]), b.saturation_max.text()), format!("Mute \"{id}\"'s {step} step: only glowing blocks are strongly coloured (docs/VOXEL_STYLE.md P4).")));
            }
            if !b.value_max.holds(c[2]) {
                out.push(Finding::new(b.value_max.fails, format!("\"{id}\" {step} value {} (band {})", num(c[2]), b.value_max.text()), format!("Darken \"{id}\"'s {step} step: only glowing blocks come near white (docs/VOXEL_STYLE.md P4).")));
            }
            if c[1] > b.strong_saturation && c[2] > b.strong_value {
                out.push(Finding::new(
                    b.strong_fails,
                    format!("\"{id}\" {step} is both bright (value {}) and strongly coloured (saturation {})", num(c[2]), num(c[1])),
                    format!("Lower the saturation or the value of \"{id}\"'s {step} step, or mark the block as glowing if it gives light (docs/VOXEL_STYLE.md P5)."),
                ));
            }
        }
        let lit = r[b.lit_step][2];
        if !dark && !b.lit_min.holds(lit) {
            out.push(Finding::new(
                b.lit_min.fails,
                format!("\"{id}\" lit step value {} (band {})", num(lit), b.lit_min.text()),
                format!("Lighten \"{id}\"'s ramp, or add \"dark\": true if it is deliberately dark like bedrock or coal (docs/VOXEL_STYLE.md P5)."),
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hue_and_warmth_match_the_proving_game() {
        assert_eq!(hsv([1.0, 0.0, 0.0]), [0.0, 1.0, 1.0]);
        assert!((warmer(277.0, 334.0) - 57.0).abs() < 1e-9, "mauve stone warms towards red");
        assert!((warmer(16.0, 23.0) - 7.0).abs() < 1e-9);
        assert!(warmer(60.0, 200.0) < 0.0, "towards blue is colder");
        assert_eq!(hex("#ff8000"), Some([1.0, 128.0 / 255.0, 0.0]));
        assert_eq!(hex("ff8000"), None);
        assert_eq!(rgb(0xff8000), [1.0, 128.0 / 255.0, 0.0]);
        assert_eq!(num(0.2900), "0.29");
        assert_eq!(Band { low: -OPEN, high: 128.0, fails: false }.text(), "at most 128");
    }

    #[test]
    fn stone_passes_and_a_lime_ramp_fails() {
        let b = Bands::STANDARD;
        let stone = [0x6f5f73, 0x877486, 0x9c8794, 0xb59fa7].map(rgb);
        assert!(ramp_findings("stone", &stone, false, false, &b).is_empty());
        let lime = [0x4a8a10, 0x66b014, 0x86d81a, 0xa8ff30].map(rgb);
        let f = ramp_findings("lime", &lime, false, false, &b);
        assert!(f.iter().any(|x| x.what.contains("saturation")), "{f:#?}");
        assert!(f.iter().any(|x| x.what.contains("bright")), "{f:#?}");
        assert!(material_count(129, &b, "w").is_some_and(|x| !x.fails));
        assert!(material_count(128, &b, "w").is_none());
    }
}
