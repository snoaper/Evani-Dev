//! Authored route, camera poses and surface contracts. Heights are metres.
use evani_core::camera::CameraPose;
use evani_kit_kart_racer::track::{SceneryJson, Track, TrackJson};
use serde::Deserialize;

pub type P = [f32; 3];
pub const HILL: P = [0., 16., 0.];
pub const BEND: P = [60., 5., -14.];
pub const MILL: P = [0., 0., 66.];
pub const YARD: P = [55., 0., 73.];
pub const EDGE: f32 = 1.22;
pub const LANDING: f32 = 0.26;
pub const CAR_WIDTH: f32 = 1.98;
pub const ROAD: f32 = 3.45;
pub const PANEL: [P; 4] = [HILL, BEND, MILL, YARD];

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Light {
    pub exposure: f32,
    pub haze: f32,
    pub sun: f32,
    pub warmth: f32,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldSpec {
    pub schema_version: u8,
    pub name: String,
    pub style: String,
    pub seed: u32,
    pub lighting: Light,
    pub road: Vec<[f32; 2]>,
    pub cameras: [[P; 2]; 4],
    pub fov: [f32; 4],
}
impl WorldSpec {
    pub fn parse(src: &str) -> Result<Self, String> {
        let w: Self = serde_json::from_str(src).map_err(|e| e.to_string())?;
        if w.schema_version != 1 || w.style != "WK24" || w.name.trim().is_empty() {
            return Err("Expected Valdora schema 1 with WK24".into());
        }
        let lit = w.lighting;
        if [lit.exposure, lit.haze, lit.sun, lit.warmth]
            .iter()
            .any(|v| !(0.1..=4.0).contains(v))
        {
            return Err("Use 0.1 to 4.0 for light controls".into());
        }
        if w.road.len() < 6
            || w.road.len() > 96
            || w.road[0] != [0., 0.]
            || w.road
                .iter()
                .flatten()
                .any(|v| !(-320.0..=320.0).contains(v))
        {
            return Err(
                "Supply a bounded spline of 6 to 96 controls starting at the garage".into(),
            );
        }
        for (i, [a, b]) in w.cameras.iter().enumerate() {
            if !(20.0..=90.0).contains(&w.fov[i])
                || (a[0] - b[0]).hypot(a[2] - b[2]) < 0.125
                || a.iter().chain(b).any(|v| !(-500.0..=500.0).contains(v))
            {
                return Err(format!("Invalid comparison lens or axis at {i}"));
            }
        }
        Ok(w)
    }
    pub fn stream(&self, area: &str) -> u32 {
        area.bytes().fold(self.seed ^ 0x811c9dc5, |s, c| {
            (s ^ u32::from(c)).wrapping_mul(16777619)
        })
    }
    pub fn track(&self) -> Result<Track, String> {
        Track::build(TrackJson {
            name: self.name.clone(),
            half_width: ROAD,
            sample_spacing: 0.5,
            points: self
                .road
                .iter()
                .map(|[x, z]| [BEND[0] + x, BEND[1], BEND[2] + z])
                .collect(),
            start_offset: 0.0,
            item_rows: vec![],
            item_boxes_per_row: 0,
            scenery: SceneryJson {
                seed: u64::from(self.seed),
                trees: 0,
                tree_min_distance: 0.,
                ground_size: 180.0,
                mountains: vec![],
            },
        })
    }
    pub fn camera(&self, which: usize, offset: f32) -> CameraPose {
        let i = which.min(3);
        let [mut eye, mut target] = self.cameras[i];
        eye[0] += offset;
        eye[1] += offset.abs() * 0.22;
        target[0] += offset * 0.27;
        CameraPose {
            eye: add(PANEL[i], eye),
            target: add(PANEL[i], target),
            fov_y_deg: self.fov[i],
            ..CameraPose::default()
        }
    }
}
pub fn add(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] + b[i])
}
pub fn ease(t: f32) -> f32 {
    let q = t.clamp(0., 1.);
    q * q * (3. - 2. * q)
}

/// Height near the viewpoint and on the connecting path. The valley
/// interpreter receives the identical sampler as the walking controller.
pub fn upland(x: f32, z: f32) -> f32 {
    let d = -z;
    let down = ease((d + 0.9) / 40.);
    let hills = (x * 0.215 + z * 0.087).sin() * 1.34 + (z * 0.35 - x * 0.084).sin() * 0.72;
    let north = ease((z - 3.) / 30.);
    let west = ease((-x - 7.) / 29.);
    let east = ease((x - 10.) / 26.);
    let shore = -14.4 + 1.8 * (z * 0.129).sin();
    let summit = -down * 12.7 + hills * (0.47 + down * 0.61) - ease(-z / 9.) * 0.93;
    let south = summit * (1. - west) + shore * west;
    let ground = south * (1. - north) - 16. * north;
    let shelf = -11. - 5. * north;
    let blend =
        (1. - ease((d - 12.) / 10.)) * (1. - ease((x.abs() - 10.) / 8.)) * (1. - ease(z / 8.));
    let lip = -0.058 * d + 0.0007 * d * d + ease(x.abs() / 6.) * 0.30 - 0.98 * ease((d - 6.) / 6.)
        + 0.038 * ((x * 1.526 - z * 0.711).sin() + 0.35 * (z * 2.35).sin());
    let y = ground * (1. - east) + shelf * east;
    let original = y + (lip - y) * blend;
    // An eastbound walk drops eleven metres to the lakeside. Distribute
    // it along the whole saddle and round out the cut on both verges.
    // The branch centre is shared with the public orchard tread function.
    let edge = (z + 4. + 0.16 * (x * 0.5).sin()).abs();
    let apron =
        (1. - ease((edge - 1.42) / 6.7)) * ease((x - 2.) / 5.) * (1. - ease((x - 34.) / 2.));
    let road = -0.16 - 10.84 * ease((x - 2.) / 34.)
        + 0.18 * (x * 0.45).sin() * ease((x - 3.) / 5.) * (1. - ease((x - 27.) / 7.))
        + 0.042 * edge.min(1.6).powi(2);
    original + (road - original) * apron
}

/// Height on the saddle and the circuit. The paved surface sits just
/// above the roadbed and the grass strip ends at the square's paving.
pub fn land(x: f32, z: f32) -> f32 {
    if x <= 36. && z < 33. {
        return HILL[1] + upland(x, z);
    }
    let saddle = 5. * (1. - ease((z - 3.) / 30.));
    let course = 5. * (1. - ease((z - 29.) / 10.));
    let y = saddle + (course - saddle) * ease((x - 36.) / 16.);
    // Keep the circuit level under its asphalt. Roll the entire countryside,
    // tapering into the mill rock, deck and the surveyed market pad.
    let roadbed = if x >= 42. && z <= 27.5 { 5. } else { y };
    let town = ease((x - 26.) / 5.5)
        * ease((83. - x) / 5.5)
        * ease((z - 35.) / 5.25)
        * ease((89. - z) / 5.5);
    let island = ease((z - 33.) / 10.) * ease((x.abs() - 11.) / 13.);
    let hills = (0.91 * (0.223 * x + 0.052 * z).sin()
        + 0.63 * (z * 0.176 - x * 0.056).sin()
        + 0.26 * (x * 0.336 + z * 0.362).cos()
        + 0.082 * (x * 1.221 - z * 0.456).sin())
        * island;
    (roadbed + hills) * (1. - town) - 0.08 * town
}
pub fn floor(x: f32, z: f32) -> Option<f32> {
    if x < 37. && z <= -12. {
        return None;
    }
    if (37.0..55.6).contains(&x) && z < -17.3 {
        return None;
    }
    if z > 42.0 && x.abs() < 23.5 {
        let d = z - MILL[2];
        if d.abs() <= 1.55 && x.abs() >= EDGE && x.abs() <= 10.25 {
            return Some(if x > 0. { LANDING } else { 0. });
        }
        if x.abs() < 9.36 && z <= 81. {
            if d < 1.55 || (d < 2.8 && x.abs() < 8.18) || (d < 13.55 && x.abs() < 7.35) {
                return None;
            }
            return Some(
                LANDING
                    * ease((x - 4.5) / 2.85)
                    * (1.
                        - ease((d - 13.) / 2.)
                            * (1. - ((x - 9.076_364) / 0.283_636).clamp(0., 1.))),
            );
        }
        if x > 0. {
            let rise = if z <= 81. {
                LANDING * (1. - ease((x - 10.25) / 6.))
            } else {
                0.
            };
            return Some(land(x, z) + rise);
        }
    }
    let u = x - YARD[0];
    let v = z - YARD[2];
    if (-22.0..=22.0).contains(&u) && (-32.0..=10.0).contains(&v) {
        if (0.46..5.16).contains(&u) && (-25.5..=-13.55).contains(&v) {
            return Some((((-v - 13.55) / 0.40).floor() + 1.).min(7.) * 0.16);
        }
        if (-5.15..-3.61).contains(&u) && (-11.54..-8.05).contains(&v) {
            return Some(0.135);
        }
        return Some(0.);
    }
    Some(land(x, z))
}

pub const OBSTACLES: [[f32; 4]; 26] = [
    [4.24, -4.58, 4.76, -4.06],
    [6.18, -3.15, 6.76, -2.57],
    [-11.2, -4.16, -10.57, -3.54],
    [2.26, -13.40, 2.50, -13.16],
    [2.26, -16.70, 2.50, -16.46],
    [-1.33, -6.61, 0.23, -5.09],
    [-1.64, -5.45, -1.08, -4.90],
    [-3.61, -4.56, -3.04, -3.97],
    [-9., -13.80, -5.06, -8.07],
    [-3.67, -13.80, -0.48, -8.58],
    [-5.06, -13.80, -3.67, -11.54],
    [-3.17, -8.68, -2.14, -7.86],
    [2.83, -7.97, 5.63, -6.16],
    [2.62, -10.97, 5.61, -8.1],
    [3.35, -6.16, 4.87, -5.27],
    [5.50, -17.8, 11.50, -4.92],
    [-5.55, -20.4, 0.46, -12.39],
    [5.16, -24., 11.5, -17.8],
    [-6., -30., 10., -25.5],
    [-15., -12.88, -9., -5.7],
    [-22., -10.65, -16., -4.18],
    [-13., 3., -7., 8.85],
    [-6., 4., 0.9, 9.5],
    [3.8, 3.8, 10.4, 9.72],
    [12.4, -8.25, 18.3, -1.62],
    [-13., -23., -6., -16.2],
];
pub fn blocked(x: f32, z: f32) -> bool {
    if (x + 5.25).hypot(z + 7.65) < 1.02
        || [
            (1.81, -2.94, 0.88, 0.35),
            (2.31, -2.92, 0.58, 0.29),
            (1.52, -2.56, 0.53, 0.41),
        ]
        .iter()
        .any(|&(a, b, u, v)| ((x - a) / (u + 0.12)).hypot((z - b) / (v + 0.12)) < 1.)
    {
        return true;
    }
    for p in [
        [-3.15, -2.5],
        [-2.24, -3.74],
        [-1.58, -5.16],
        [-1.08, -6.62],
    ]
    .windows(2)
    {
        let [a, b] = p[0];
        let [dx, dz] = [p[1][0] - a, p[1][1] - b];
        let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
        if (x - a - t * dx).hypot(z - b - t * dz) < 0.48 {
            return true;
        }
    }
    let u = x - YARD[0];
    let v = z - YARD[2];
    OBSTACLES
        .iter()
        .any(|[a, b, c, d]| u > a - 0.19 && u < c + 0.19 && v > b - 0.19 && v < d + 0.19)
        || (v < -16.3 && v > -25.6 && u > -5.55 && u < 0.46)
        || (v < -13.55 && v > -25.6 && u > 5.16 && u < 5.53)
        || (z < 42.1 && x.abs() < 10.5 && z > 38.75)
}
