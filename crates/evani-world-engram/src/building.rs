//! Structure and placement are independent of roof and surface interpretation.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Form {
    Cottage,
    Shop,
    Tower,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct House {
    pub id: String,
    pub form: Form,
    pub at: [f32; 2],
    pub width: f32,
}

impl House {
    /// Structural wall envelope in metres, excluding eaves and doorstep.
    pub const DEPTH: f32 = 3.4;

    pub fn footprint(&self) -> [f32; 2] {
        [self.width, Self::DEPTH]
    }

    pub fn tiers(&self) -> u8 {
        match self.form {
            Form::Tower => 3,
            Form::Shop => 2,
            Form::Cottage => 1,
        }
    }
    pub fn openings(&self) -> [[f32; 2]; 2] {
        let [x, z] = self.at;
        [
            [x - self.width * 0.295, z - 1.74],
            [x + self.width * 0.295, z - 1.74],
        ]
    }
}

pub fn validate(houses: &[House]) -> Result<(), String> {
    if houses.len() > 40 {
        return Err("at most 40 buildings".into());
    }
    for (i, h) in houses.iter().enumerate() {
        let [x, z] = h.at;
        if h.id.is_empty()
            || !h.id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
            || !(2.5..=9.0).contains(&h.width)
            || !(-64.0..=46.0).contains(&x)
            || !(-32.0..=76.0).contains(&z)
        {
            return Err(format!(
                "invalid building {}: check id, footprint and bounds",
                h.id
            ));
        }
        // The current isles generator has a single level settlement pad.
        // Require foundations to stay on the terrace, clear of the race loop,
        // slope, river, crossing and traveller spawn.
        if x - h.width * 0.5 < 3.5
            || x + h.width * 0.5 > 23.0
            || !(26.0..=40.0).contains(&z)
            // The western ridge rises behind the main row. Only the east
            // extension remains level enough for the back gate.
            || (z > 36.5 && x - h.width * 0.5 < 11.0)
            || ((z - 27.56).abs() < 2.1 && (x - 13.42).abs() < h.width * 0.5 + 0.4)
        {
            return Err(format!(
                "{} needs a level isles foundation clear of spawn",
                h.id
            ));
        }
        for prev in &houses[..i] {
            if h.id == prev.id {
                return Err(format!("duplicate building id {}", h.id));
            }
            if (prev.at[1] - z).abs() < House::DEPTH
                && (prev.at[0] - x).abs() < 0.5 * (prev.width + h.width)
            {
                return Err(format!("overlapping buildings {} and {}", prev.id, h.id));
            }
        }
    }
    Ok(())
}
