//! Short shore sections follow the same warped channel as the ground cuts.
use crate::{CROSSING_POOL_END, POOL_X, POOL_Z, local_height, pool_start};
use evani_world_engram::Definition;

pub fn bank_walls(w: &Definition) -> Vec<([f32; 3], [f32; 3])> {
    let mut walls = Vec::new();
    let inlet = pool_start(w);
    let far = CROSSING_POOL_END;
    let [x0, x1] = POOL_X;
    let [z0, z1] = POOL_Z;
    // Keep the entire spillway open on the west side of the river.
    for [a, b, x, z] in [
        [-2., -36., -2., 2.9],
        [-12., -36., -12., z0],
        [-12., z1, -12., 2.9],
        [x0, z0, x1, z0],
        [x0, z1, x1, z1],
        [x0, z0, x0, z1],
        [-12., 2.9, -2., 2.9],
        [-12., inlet, -2., inlet],
        [-12., inlet, -12., far],
        [-2., inlet, -2., far],
        [-12., far, -2., far],
    ] {
        let count = ((x - a).hypot(z - b) / 0.31).ceil() as u32;
        let at = |i: u32| {
            let t = i as f32 / count as f32;
            let u = a + (x - a) * t;
            let v = b + (z - b) * t;
            [w.river.warp(u, v), local_height(w, u, v) * w.relief, v]
        };
        for i in 0..count {
            let [u, h, v] = at(i);
            let [r, k, s] = at(i + 1);
            let top = (h + k) * 0.5 - 0.017;
            walls.push((
                [(u + r) * 0.5, (top - 1.1) * 0.5, (v + s) * 0.5],
                [(r - u).abs() + 0.12, top + 1.1, (s - v).abs() + 0.12],
            ));
        }
    }
    walls
}
