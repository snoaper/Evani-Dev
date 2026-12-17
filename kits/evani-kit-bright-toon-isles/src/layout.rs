//! Shared world coordinates and walkable surfaces for the Islets.
use evani_core::camera::CameraPose;
use evani_kit_kart_racer::track::{SceneryJson, Track, TrackJson};

pub const HILL_CENTER: [f32; 2] = [8.3, -18.2];
pub const HILL_RADII: [f32; 2] = [15.0, 23.0];
pub const CROSSING_Z: f32 = 19.0;
/// Northern bank of the pool. Used by terrain, ground cover and collision.
pub const CROSSING_POOL_END: f32 = 28.7;
pub const POOL_X: [f32; 2] = [-20.25, -12.0];
pub const POOL_Z: [f32; 2] = [-10.45, -1.60];
pub const KART_START: [f32; 3] = [25.0, 0.08, -18.7];
pub const COINS: [[f32; 3]; 3] = [
    [-3.23, 1.53, CROSSING_Z],
    [-2.30, 1.53, CROSSING_Z],
    [-1.34, 1.53, CROSSING_Z],
];
pub const SPAWN: [f32; 3] = [5.9, overlook_height(5.9, -16.3), -16.3];

#[derive(Clone, Copy)]
pub struct Ledge {
    pub west: f32,
    pub east: f32,
    pub height: f32,
    pub half_depth: f32,
}

pub const LEDGES: [Ledge; 2] = [
    Ledge {
        west: -13.1,
        east: -7.24,
        height: 0.62,
        half_depth: 1.54,
    },
    Ledge {
        west: -3.88,
        east: 1.14,
        height: 0.62,
        half_depth: 1.54,
    },
];

const fn mound(x: f32, z: f32, center: [f32; 2], radii: [f32; 2], lift: f32) -> f32 {
    let u = (x - center[0]) / radii[0];
    let v = (z - center[1]) / radii[1];
    let dome = 1.0 - u * u - v * v;
    if dome > 0.0 { lift * dome * dome } else { 0.0 }
}

const fn ease(t: f32) -> f32 {
    if t < 0.0 {
        0.0
    } else if t > 1.0 {
        1.0
    } else {
        t * t * (3.0 - 2.0 * t)
    }
}

/// Shared by the mesh, trail sampler, instance roots and walking controller.
/// The track verge, bridge landings, plaza and jumping course stay level.
pub const fn overlook_height(x: f32, z: f32) -> f32 {
    let edge = ease((x + 2.0) / 3.3) * ease((17.0 - x) / 6.7);
    let overlook = mound(x, z, HILL_CENTER, HILL_RADII, 6.43);
    let shoulder = mound(x, z, [1.22, -7.2], [6.8, 7.6], 1.63)
        + mound(x, z, [0.74, -15.0], [3.39, 5.25], 0.97);
    let orchard = mound(x, z, [6.7, 4.0], [10.8, 12.8], 4.9)
        + mound(x, z, [0.1, 10.6], [7.7, 7.8], 2.65)
        + mound(x, z, [10.9, 15.5], [8.4, 7.4], 6.98)
        + mound(x, z, [9.39, 12.41], [6.02, 6.53], 2.42);
    let terrace = mound(x, z, [-5.7, 8.0], [10.4, 10.37], 1.32)
        + mound(x, z, [-10.86, 12.14], [5.3, 5.6], 1.09);
    let uphill = mound(x, z, [-16.5, 27.85], [12.1, 12.0], 1.04)
        + mound(x, z, [-8.7, 35.2], [15.0, 10.0], 2.03)
        + mound(x, z, [-40.7, 40.3], [10.1, 13.0], 2.98)
        + mound(x, z, [2.44, 42.8], [13.7, 13.4], 3.7);
    let far = mound(x, z, [-50.7, 54.9], [20.0, 18.0], 2.06)
        + mound(x, z, [-20.8, 56.8], [23.4, 17.6], 1.25)
        + mound(x, z, [7.1, 62.4], [19.1, 15.3], 4.9)
        + mound(x, z, [-7.6, 81.1], [21.0, 16.1], 3.8)
        + mound(x, z, [-40.2, 76.1], [22.9, 19.5], 0.94);
    let course = 1.0 - ease((x - 1.6) / 5.7) * ease((z - 19.0) / 5.0) * ease((40.0 - z) / 4.3);
    let west =
        mound(x, z, [-20.5, 12.4], [9.1, 9.7], 2.65) + mound(x, z, [-14.6, 5.46], [7.8, 5.8], 1.6);
    let approach =
        mound(x, z, [0.58, -1.58], [4.92, 7.88], 1.16) + mound(x, z, [2.4, -5.5], [4.8, 6.7], 0.51);
    let ridge = mound(x, z, [-5.7, 44.1], [12.1, 9.4], 2.34)
        + mound(x, z, [-40.3, 30.2], [11.3, 14.4], 2.13)
        + mound(x, z, [-14.28, 30.0], [12.3, 11.1], 0.88);
    let beyond = mound(x, z, [-9.35, 66.1], [12.3, 19.5], 1.03)
        + mound(x, z, [-23.4, 46.6], [18.0, 19.5], 0.67);
    edge * (overlook + shoulder + orchard + approach)
        + terrace * ease((z - 2.9) / 2.28)
        + west * ease((z - 1.6) / 2.35)
        + uphill * ease((z - 21.7) / 3.5) * course
        + far
        + beyond
        + ridge
}

/// Uses the same ledge dimensions and hillside equation as the game mesh.
pub fn floor(x: f32, z: f32) -> Option<f32> {
    if let Some(ledge) = LEDGES.iter().find(|ledge| {
        (ledge.west..=ledge.east).contains(&x) && (z - CROSSING_Z).abs() <= ledge.half_depth
    }) {
        return Some(ledge.height);
    }
    if (POOL_X[0]..POOL_X[1]).contains(&x) && (POOL_Z[0]..=POOL_Z[1]).contains(&z) {
        return None;
    }
    if !(-12.0..=-2.0).contains(&x) || (2.9..=16.95).contains(&z) || z >= CROSSING_POOL_END {
        return Some(overlook_height(x, z));
    }
    if z.abs() < 1.60 {
        return Some(bridge_height(x));
    }
    None
}

pub fn bridge_height(x: f32) -> f32 {
    let t = (x + 6.56) / 3.38;
    0.13 + 0.81 * (1.0 - t * t).max(0.0)
}

pub struct Layout {
    pub track: Track,
}

impl Layout {
    pub fn new() -> Result<Self, String> {
        Track::build(TrackJson {
            name: "Sunbend".into(),
            half_width: 2.76,
            sample_spacing: 0.55,
            points: vec![
                KART_START,
                [25.12, 0.08, -14.1],
                [24.02, 0.08, -8.7],
                [21.2, 0.08, -3.6],
                [17.6, 0.08, 1.9],
                [16.4, 0.08, 8.3],
                [20.1, 0.08, 13.97],
                [29.0, 0.08, 14.4],
                [37.8, 0.08, 7.7],
                [39.1, 0.08, -3.0],
                [34.94, 0.08, -15.0],
                [28.85, 0.08, -20.08],
            ],
            start_offset: 1.0,
            item_rows: Vec::new(),
            item_boxes_per_row: 0,
            scenery: SceneryJson {
                seed: 3,
                trees: 0,
                tree_min_distance: 0.0,
                ground_size: 80.0,
                mountains: Vec::new(),
            },
        })
        .map(|track| Self { track })
    }
}

pub(crate) fn reference_view(index: usize, prior: bool) -> Option<CameraPose> {
    let (eye, target, fov_y_deg) = match index {
        0 => ([6.13, 8.8, -23.10], [-4.07, 1.78, 9.3], 40.0),
        // These are also available at normal game scale via the number keys.
        // The original poses are retained for matched regression captures.
        1 if !prior => ([23.84, 1.79, -23.97], [26.65, 0.55, -9.6], 43.0),
        2 if !prior => ([-5.7, 1.08, 26.95], [-5.62, 1.02, 19.0], 40.0),
        3 if !prior => ([14.10, 2.52, 22.56], [12.42, 1.32, 32.46], 46.0),
        1 => ([25.90, 1.79, -23.22], [24.43, 0.82, -9.60], 43.0),
        2 => ([-5.75, 2.01, 27.1], [-5.62, 1.40, 18.94], 44.0),
        3 => ([14.10, 1.87, 22.56], [12.42, 1.54, 32.46], 46.0),
        _ => return None,
    };
    Some(CameraPose {
        eye,
        target,
        fov_y_deg,
        ..CameraPose::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landing_gap_and_overlook_share_gameplay_positions() {
        let [x, h, z] = SPAWN;
        assert_eq!(floor(x, z), Some(h));
        assert!(h > 2.0);
        assert_eq!(floor(-7.3, CROSSING_Z), Some(LEDGES[0].height));
        assert_eq!(floor(-5.4, CROSSING_Z), None);
        assert_eq!(floor(-3.7, CROSSING_Z), Some(LEDGES[1].height));
        assert!(floor(-7.0, 0.0).is_some());
        assert_eq!(floor(-15.0, -5.5), None);
    }
}
