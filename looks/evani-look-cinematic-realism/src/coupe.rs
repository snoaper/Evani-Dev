//! Coachbuilt rear-engine berlinetta. Distances are in metres, nose at -Z.
//! Keep rolling assemblies separate so steering, suspension and spin operate
//! on one axle-centred mesh without disturbing the stationary coachwork.
use crate::atelier::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

mod coachwork;
mod cockpit;
mod fittings;
mod nose;
mod rolling;
mod surfaces;
#[cfg(test)]
mod tests;

use surfaces::*;

const VERMILION: Finish = (Mat::Paint, 0x931c12);
const OXBLOOD: Finish = (Mat::Paint, 0x5c150b);
const SHUT: Finish = (Mat::Dark, 0x26130f);
const BLACK: Finish = (Mat::Dark, 0x111114);
const SHADOW: Finish = (Mat::Dark, 0x09090b);
const RUBBER: Finish = (Mat::Dark, 0x252326);
const CHROME: Finish = (Mat::Metal, 0xbbb9b0);
const PEWTER: Finish = (Mat::Metal, 0x716f68);
const STEEL: Finish = (Mat::Metal, 0x413d39);
const GLAZING: Finish = (Mat::Glass, 0x42484a);
const FZ: f32 = -1.194;
const RZ: f32 = 1.180;
const FR: f32 = 0.320;
const RR: f32 = 0.342;

/// Right front, left front, right rear, left rear, each on level ground.
pub fn hubs() -> [P; 4] {
    [
        [0.781, FR, FZ],
        [-0.781, FR, FZ],
        [0.842, RR, RZ],
        [-0.842, RR, RZ],
    ]
}

/// The wheel's exterior face is on +X. Yaw the left assembly by PI.
pub fn wheel(b: &mut Batch, front: bool) {
    rolling::assemble(b, front);
}

pub fn body(b: &mut Batch, seed: u32) {
    let mut wear = Rng(seed);
    coachwork::skin(b);
    rolling::suspension(b);
    cockpit::greenhouse(b);
    cockpit::interior(b);
    fittings::trim(b, &mut wear);
}
