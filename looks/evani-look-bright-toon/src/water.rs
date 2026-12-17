//! Deterministic flow curves that can be drawn with a ribbon, instances,
//! or a project's particle emitter. Distances are in metres.

/// A point along a fountain jet. `turn` is the jet heading in revolutions;
/// `phase` advances from the nozzle (0) to the landing point (1).
pub fn fountain(origin: [f32; 3], radius: f32, rise: f32, turn: f32, phase: f32) -> [f32; 3] {
    let t = phase.clamp(0.0, 1.0);
    let (sin, cos) = (turn * core::f32::consts::TAU).sin_cos();
    [
        origin[0] + sin * t * radius,
        origin[1] + rise * 4.0 * t * (1.0 - t),
        origin[2] + cos * t * radius,
    ]
}

/// The centre of a falling thread, from a wide lip to a narrower plunge.
/// `side` gives its fraction across the width, measured from the centre.
pub fn waterfall(
    lip: [f32; 3],
    width: f32,
    drop: f32,
    sheet_run: f32,
    side: f32,
    phase: f32,
) -> [f32; 3] {
    let t = phase.clamp(0.0, 1.0);
    [
        lip[0] + sheet_run * (1.0 - (1.0 - t).powi(3)),
        lip[1] - drop * t * t,
        lip[2] + side * width * (1.0 - t * 0.26),
    ]
}

/// Point on a continuous fall facing a caller-supplied horizontal direction.
/// The two sides of the sheet spread at the landing. A small
/// corrugation across the width breaks the rim into glinting strands.
pub fn curtain(
    lip: [f32; 3],
    direction: [f32; 2],
    width: f32,
    drop: f32,
    reach: f32,
    side: f32,
    phase: f32,
) -> [f32; 3] {
    let t = phase.clamp(0.0, 1.0);
    let length = direction[0].hypot(direction[1]);
    let [dx, dz] = if length > 0.0001 {
        [direction[0] / length, direction[1] / length]
    } else {
        [1.0, 0.0]
    };
    let offset = side * width * (1.0 - 0.07 * t + 0.25 * t * t * t);
    let spill = reach * (1.0 - (1.0 - t).powi(3)) * (1.0 - 0.27 * side * side)
        + 0.035 * (side * 51.7 + 0.34 * t).sin();
    [
        lip[0] + dx * spill - dz * offset,
        lip[1] - drop * t * t,
        lip[2] + dz * spill + dx * offset,
    ]
}

/// An emitter's repeating phase at a fixed simulation time. Give each
/// thread, drop, or glint a different offset.
pub fn phase(time_s: f32, cycles_per_second: f32, offset: f32) -> f32 {
    (time_s * cycles_per_second + offset).rem_euclid(1.0)
}

/// A droplet rising from a plunge pool, then falling away from the impact.
pub fn splash(impact: [f32; 3], radius: f32, rise: f32, turn: f32, age: f32) -> [f32; 3] {
    fountain(impact, radius, rise, turn, age)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waterfall_lands_in_the_requested_direction_and_keeps_its_width() {
        let at = |side, time| curtain([3.0, 4.0, -1.0], [3.0, -4.0], 2.0, 5.0, 2.5, side, time);
        let p = at(0.0, 1.0);
        assert!((p[0] - 4.50).abs() < 0.035 && (p[2] + 3.0).abs() < 0.035);
        assert!((p[1] + 1.0).abs() < 0.001);
        let a = at(-0.5, 0.0);
        let b = at(0.5, 0.0);
        assert!(((b[0] - a[0]).hypot(b[2] - a[2]) - 2.0).abs() < 0.005);
    }
}
