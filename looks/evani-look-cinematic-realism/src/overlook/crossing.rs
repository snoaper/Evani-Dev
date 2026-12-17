//! Walkable three-span bridge. The deck height and abutments are the same
//! values used by the road grading and physical parapet barriers.
use super::*;
use evani_world_engram::uplands::{BRIDGE, DECK, WATER};

const STONES: [u32; 9] = [
    0x5b5248, 0x645c4c, 0x726858, 0x817361, 0x8c7d68, 0x998b73, 0x9c8872, 0xa6977f, 0xae9b81,
];
const WEAR: [u32; 5] = [0x636137, 0x52532c, 0x6d692e, 0x817f43, 0x464725];

fn arch(b: &mut Batch, r: &mut Rng, centre: f32) {
    let z = -BRIDGE;
    let rise = WATER + 0.19;
    let radius = 1.38;
    let point = |u: f32, offset: f32, v: f32| {
        [
            centre - (radius + offset) * u.cos(),
            rise + (1.01 + offset) * u.sin(),
            z + v,
        ]
    };
    for n in 0..23 {
        let a = PI * n as f32 / 23.;
        let c = PI * (n + 1) as f32 / 23.;
        // The rough backing is continuous. Each face stone is a separate
        // tapered voussoir projecting slightly beyond it, with a keystone.
        let shade = r.pick(&STONES[0..4]);
        b.quad(
            Mat::Rock,
            shade,
            point(a, 0., -0.82),
            point(a, 0., 0.82),
            point(c, 0., 0.82),
            point(c, 0., -0.82),
        );
        for sign in [-1., 1.] {
            let (lo, hi) = if sign > 0. { (a, c) } else { (c, a) };
            let u = point(lo, 0., sign * 0.77);
            let v = point(hi, 0., sign * 0.77);
            b.quad(
                Mat::Rock,
                shade,
                u,
                v,
                [v[0], DECK - 0.12, v[2]],
                [u[0], DECK - 0.12, u[2]],
            );
            let width = if n == 11 { 0.29 } else { 0.212 };
            let colour = if n == 11 {
                STONES[8]
            } else {
                r.pick(&STONES[2..8])
            };
            let aa = lo + sign * 0.003;
            let ca = hi - sign * 0.003;
            let depth = sign * r.range(0.823, 0.87);
            let f = [
                point(aa, -0.024, depth),
                point(ca, -0.024, depth),
                point(ca, width, depth),
                point(aa, width, depth),
            ];
            b.quad(Mat::Rock, colour, f[0], f[1], f[2], f[3]);
            for i in 0..4 {
                let u = f[i];
                let v = f[(i + 1) % 4];
                b.quad(
                    Mat::Rock,
                    STONES[2],
                    v,
                    u,
                    [u[0], u[1], z + 0.765 * sign],
                    [v[0], v[1], z + 0.765 * sign],
                );
            }
        }
    }
}

pub(super) fn build(b: &mut Batch, r: &mut Rng) {
    let z = -BRIDGE;
    for x in [4.8, 8., 11.2] {
        arch(b, r, x);
    }
    for (i, x) in [3.2, 6.4, 9.6, 12.8].into_iter().enumerate() {
        let w = if i == 0 || i == 3 { 0.68 } else { 0.416 };
        let u = if i == 0 {
            x - 0.14
        } else if i == 3 {
            x + 0.14
        } else {
            x
        };
        b.block(
            Mat::Rock,
            STONES[0],
            [u, WATER + 0.63, z],
            [w - 0.028, 2.38, 1.52],
            0.012,
        );
        for j in 0..8 {
            let y = DECK - 0.264 - (j as f32) * 0.265;
            b.block(
                Mat::Rock,
                r.pick(&STONES[1..7]),
                [u, y, z],
                [w, 0.26, r.range(1.59, 1.65)],
                0.022,
            );
        }
        // Cutwaters with stepped caps and a scoured lower course.
        for sign in [-1., 1.] {
            for j in 0..5 {
                let radius = 0.316 - 0.028 * j as f32;
                let start = [u, WATER - 0.18 + 0.238 * j as f32, z + 0.744 * sign];
                stem(
                    b.mesh(Mat::Rock, r.pick(&STONES[0..6])),
                    start,
                    add(start, [0., 0.234, 0.]),
                    radius,
                    radius - 0.018,
                    13,
                );
            }
        }
    }
    // Grounded abutments, a single backing course and individual worn pavers.
    for x in [2.4, 13.6] {
        b.block(
            Mat::Rock,
            STONES[1],
            [x, DECK - 0.84, z],
            [1.31, 1.42, 1.59],
            0.036,
        );
    }
    b.block(
        Mat::Rock,
        STONES[2],
        [8., DECK - 0.138, z],
        [12., 0.135, 1.67],
        0.023,
    );
    for j in 0..4 {
        let v = z + (j as f32 - 1.5) * 0.298;
        let mut x = 2.;
        while x < 13.96 {
            let end = (x + r.range(0.36, 0.79)).min(14.);
            b.block(
                Mat::Rock,
                r.pick(&STONES[3..]),
                [(x + end) * 0.5, DECK - 0.044 + r.range(-0.005, 0.004), v],
                [end - x - 0.007, 0.087, 0.292],
                0.013,
            );
            x = end;
        }
    }
    for sign in [-1., 1.] {
        let v = z + sign * 0.723;
        for i in 0..8 {
            let x = 2. + i as f32 * 1.5;
            for k in 0..3 {
                let count = if k == 1 { 4 } else { 3 };
                for j in 0..count {
                    let width = 1.22 / count as f32;
                    b.block(
                        Mat::Rock,
                        r.pick(&STONES[1..7]),
                        [
                            x + 0.14 + width * (j as f32 + 0.5),
                            DECK + 0.082 + 0.178 * k as f32,
                            v,
                        ],
                        [width - 0.008, 0.177, 0.217],
                        0.014,
                    );
                }
            }
            b.block(
                Mat::Rock,
                r.pick(&STONES[4..]),
                [x + 0.75, DECK + 0.564, v],
                [1.225, 0.097, 0.263],
                0.018,
            );
        }
        for i in 0..=8 {
            let x = 2. + i as f32 * 1.5;
            b.block(
                Mat::Rock,
                r.pick(&STONES[3..7]),
                [x, DECK + 0.342, v],
                [0.281, 0.791, 0.29],
                0.018,
            );
            b.block(
                Mat::Rock,
                r.pick(&STONES[5..]),
                [x, DECK + 0.767, v],
                [0.325, 0.085, 0.334],
                0.023,
            );
        }
        // Small sprigs planted between the external joints, no walking obstruction.
        for _ in 0..45 {
            let at = [
                r.range(2., 14.),
                DECK + r.range(-0.09, 0.21),
                v + sign * 0.117,
            ];
            let angle = r.range(0., TAU);
            for j in 0..6 {
                let a = angle + j as f32 * 2.4;
                let length = r.range(0.038, 0.111);
                let top = add(
                    at,
                    [
                        length * a.sin(),
                        length * (a.cos() - 0.25),
                        sign * length * 0.85,
                    ],
                );
                let mid = lerp(at, top, 0.49);
                let spread = [0.011 * a.cos(), 0.01, sign * 0.002];
                b.quad(
                    Mat::Leaf,
                    r.pick(&WEAR),
                    at,
                    add(mid, spread),
                    top,
                    sub(mid, spread),
                );
            }
        }
    }
}
