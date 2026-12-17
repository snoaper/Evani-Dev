//! A data-driven composition layer on Evani's existing procedural assets.
//! The Commons catalogue and authoring tools live outside the game.
pub mod bridge;
pub mod building;
#[cfg(feature = "sculpt")]
pub mod contour;
#[cfg(feature = "expanse")]
pub mod expanse;
#[cfg(feature = "uplands")]
pub mod relief;
pub mod seeded;
pub mod style;
#[cfg(feature = "uplands")]
pub mod uplands;
#[cfg(feature = "uplands")]
pub mod channel;

use bridge::{Bridge, Crossing};
use building::House;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct River {
    pub center: f32,
    pub width: f32,
    /// Offset in X per metre along the river, tapered out near the jump course.
    pub drift: f32,
}

impl River {
    pub fn banks(self, z: f32) -> [f32; 2] {
        let blend = (1.0 - z.abs() / 16.0).clamp(0.0, 1.0);
        let x = -7.0 + (self.center + 7.0 + z * self.drift) * blend;
        let half = 5.0 + (self.width * 0.5 - 5.0) * blend;
        [x - half, x + half]
    }
    /// Inverse and forward mapping keep planting, path anchors, the sheet,
    /// water and collision on one shared, piecewise-linear bank transform.
    pub fn warp(self, x: f32, z: f32) -> f32 {
        let [lo, hi] = self.banks(z);
        remap(x, [-12.0, -2.0], [lo, hi])
    }
    pub fn unwarp(self, x: f32, z: f32) -> f32 {
        remap(x, self.banks(z), [-12.0, -2.0])
    }
}

fn remap(x: f32, from: [f32; 2], to: [f32; 2]) -> f32 {
    if from == to || x <= -27.0 || x >= 5.0 {
        return x;
    }
    let (a, b, c, d) = if x < from[0] {
        (-27.0, from[0], -27.0, to[0])
    } else if x > from[1] {
        (from[1], 5.0, to[1], 5.0)
    } else {
        (from[0], from[1], to[0], to[1])
    };
    c + (x - a) * (d - c) / (b - a)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Detail {
    pub landscape: u8,
    pub road: u8,
    pub crossing: u8,
    pub town: u8,
    pub harmonize: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    pub schema_version: u8,
    pub name: String,
    pub style: String,
    pub seed: u32,
    /// Omitted for authored layouts. The generator is versioned independently
    /// of the recipe so a saved roll can rebuild the same paths and hills.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generator: Option<seeded::Generator>,
    pub river: River,
    pub bridge: Bridge,
    /// Optional southern edge of the crossing pool on the isles.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crossing_inlet: Option<f32>,
    pub relief: f32,
    pub density: f32,
    pub buildings: Vec<House>,
    #[serde(default)]
    pub detail: Detail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Changes {
    pub terrain: bool,
    pub bridge: bool,
    pub grove: bool,
    pub town: bool,
    pub vehicle: bool,
    pub crossing: bool,
    pub lighting: bool,
}

impl Definition {
    pub fn parse(json: &str, style: &str) -> Result<Self, String> {
        let mut v: serde_json::Value =
            serde_json::from_str(json).map_err(|e| format!("world JSON: {e}"))?;
        if v["schema_version"] == 0 {
            let map = v.as_object_mut().ok_or("world must be an object")?;
            if map.contains_key("detail") {
                return Err("v0 worlds cannot supply v1 detail settings".into());
            }
            map.insert("schema_version".into(), 1.into());
            map.insert("detail".into(), serde_json::json!({}));
        }
        let world: Self =
            serde_json::from_value(v).map_err(|e| format!("world definition: {e}"))?;
        world.validate(style)?;
        Ok(world)
    }

    pub fn validate(&self, style: &str) -> Result<(), String> {
        if self.generator.is_some() && !matches!(style, "WK01" | "WK04" | "WK08" | "WK14" | "WK22")
        {
            return Err("isles_v1 requires an isles pilot style".into());
        }
        if self.schema_version != 1 {
            return Err("schema_version must be 1".into());
        }
        if self.name.trim().is_empty() || self.name.len() > 100 {
            return Err("name must have 1–100 bytes".into());
        }
        if self.style != style || !evani_procedural::style::is_style(style) {
            return Err(format!("expected the compiled style {style}"));
        }
        for (name, value, min, max) in [
            ("river.center", self.river.center, -9.0, -5.0),
            ("river.width", self.river.width, 6.0, 12.0),
            ("river.drift", self.river.drift, -0.25, 0.25),
            ("relief", self.relief, 0.65, 1.35),
            ("density", self.density, 0.25, 1.6),
        ] {
            if !(min..=max).contains(&value) {
                return Err(format!("{name} must be in {min}..={max}"));
            }
        }
        if [
            self.detail.landscape,
            self.detail.road,
            self.detail.crossing,
            self.detail.town,
        ]
        .iter()
        .any(|&v| v > 3)
        {
            return Err("each detail level must be in 0..=3".into());
        }
        if self
            .crossing_inlet
            .is_some_and(|z| !(7.0..=16.95).contains(&z))
        {
            return Err("crossing_inlet must be in 7.0..=16.95".into());
        }
        self.bridge.validate()?;
        building::validate(&self.buildings)?;
        Ok(())
    }

    pub fn crossing(&self) -> Crossing {
        Crossing::new(self.river, self.bridge)
    }

    /// Independent streams prevent a change to the buildings from rerolling trees.
    pub fn stream(&self, region: &str) -> u32 {
        region.bytes().fold(self.seed ^ 0x811c9dc5, |s, c| {
            (s ^ u32::from(c)).wrapping_mul(16777619)
        })
    }

    pub fn changes(&self, next: &Self) -> Changes {
        let shape = self.generator != next.generator
            || (self.generator.is_some() && self.seed != next.seed);
        let terrain = shape
            || self.river != next.river
            || self.relief != next.relief
            || self.crossing_inlet != next.crossing_inlet;
        let style = self.style != next.style;
        Changes {
            terrain: terrain || style,
            bridge: style
                || self.generator != next.generator
                || self.river != next.river
                || self.bridge != next.bridge,
            grove: style
                || terrain
                || self.seed != next.seed
                || self.density != next.density
                || self.detail.landscape != next.detail.landscape,
            town: style
                || self.seed != next.seed
                || self.buildings != next.buildings
                || self.detail.town != next.detail.town,
            vehicle: style || self.detail.road != next.detail.road,
            crossing: style
                || self.seed != next.seed
                || self.crossing_inlet != next.crossing_inlet
                || self.detail.crossing != next.detail.crossing,
            lighting: style || self.detail.harmonize != next.detail.harmonize,
        }
    }

    /// The browser can supply a validated world before startup. A bad edit
    /// leaves the caller's existing world in place.
    pub fn load(source: &str, style: &str) -> Result<Self, String> {
        #[cfg(all(feature = "browser", target_arch = "wasm32"))]
        if let Some(text) = attribute("data-evani-world") {
            return Self::parse(&text, style);
        }
        Self::parse(source, style)
    }
}

/// Keep invalid launch options visible even when the debug overlay is off.
pub fn launch_error(id: &str, message: &str) {
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    if let Some(status) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id(id))
    {
        let _ = status.set_attribute("role", "alert");
        status.set_text_content(Some(message));
    }
    #[cfg(not(all(feature = "browser", target_arch = "wasm32")))]
    let _ = (id, message);
}

pub fn attribute(name: &str) -> Option<String> {
    #[cfg(all(feature = "browser", target_arch = "wasm32"))]
    return web_sys::window()?
        .document()?
        .document_element()?
        .get_attribute(name);
    #[cfg(not(all(feature = "browser", target_arch = "wasm32")))]
    {
        let _ = name;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SCENE: &str = include_str!("../../../apps/bright-toon-isles/world.json");
    #[test]
    fn migrations_and_dependency_invalidation() {
        let w = Definition::parse(SCENE, "WK01").unwrap();
        let mut next = w.clone();
        next.detail.town = (w.detail.town + 1) % 4;
        assert!(w.changes(&next).town);
        assert!(!w.changes(&next).terrain && !w.changes(&next).grove);
        let mut legacy = serde_json::to_value(&w).unwrap();
        legacy["schema_version"] = 0.into();
        legacy.as_object_mut().unwrap().remove("detail");
        assert_eq!(
            Definition::parse(&legacy.to_string(), "WK01")
                .unwrap()
                .detail,
            Detail::default()
        );
        next.river.width = 123.0;
        assert!(next.validate("WK01").is_err());
        assert!(Definition::parse(SCENE, "WK08").is_err());
    }
    #[test]
    fn ten_seeds_and_a_rerouted_river_have_stable_anchors() {
        let mut w = Definition::parse(SCENE, "WK01").unwrap();
        let mut ids = std::collections::BTreeSet::new();
        for seed in 0..10 {
            w.seed = seed;
            assert!(ids.insert(w.stream("valley")));
            w.river.center = -8.0 + seed as f32 * 0.22;
            w.river.width = 6.5 + seed as f32 * 0.49;
            w.river.drift = -0.2 + 0.04 * seed as f32;
            for x in [-33.0, -22.0, -12.0, -6.0, -2.0, 0.0, 6.0, 24.0] {
                for z in [-22.0, -6.0, 0.0, 7.0, 19.0] {
                    let mapped = w.river.warp(x, z);
                    assert!((w.river.unwarp(mapped, z) - x).abs() < 0.0001);
                    if z.abs() >= 16.0 || x >= 5.0 {
                        assert!((mapped - x).abs() < 0.0001);
                    }
                }
            }
            let plan = w.crossing();
            for point in plan.deck() {
                assert!(point.iter().all(|v| v.is_finite()));
            }
            assert_eq!(w.stream("valley"), w.clone().stream("valley"));
        }
    }
}
