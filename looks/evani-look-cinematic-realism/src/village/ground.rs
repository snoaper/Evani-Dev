use super::*;

// Anchored courses share the same slowly wandering seam. Small individual
// chips and subsidence break straight grid lines without opening large cracks.
fn bed(b: &mut Batch, r: &mut Rng, area: [f32; 4], y: f32, scale: f32) {
    let [l, f, h, t] = area;
    b.block(
        Rock,
        MORTAR,
        [(l + h) * 0.5, y - 0.064, (f + t) * 0.5],
        [h - l, 0.083, t - f],
        0.,
    );
    let mut z = f;
    while z < t - 0.08 {
        let next = if t - z < 0.32 * scale {
            t
        } else {
            (z + r.range(0.173, 0.252) * scale).min(t)
        };
        let mut x = l;
        while x < h - 0.09 {
            let k = if x.abs() < 7. && z > -14. && z < 4. {
                1.
            } else {
                1.42
            };
            let right = if h - x < 0.49 * scale {
                h
            } else {
                (x + r.range(0.236, 0.415) * scale * k).min(h)
            };
            // The centre of the cart rut has settled, leaving high cobbles
            // poking through the shallow edges of the rainwater.
            let rut = (((x + right) * 0.5 - 1.29) / 0.67).powi(2)
                + (((z + next) * 0.5 + 4.66) / 0.58).powi(2);
            let base = y + r.range(-0.013, -0.005) - 0.011 * (1. - rut).max(0.);
            let mut p = |u: f32, v: f32| {
                let wave = if u <= l + 0.03 || u >= h - 0.03 {
                    0.
                } else {
                    0.036 * (v * 1.14 + u * 0.44).sin()
                };
                let bend = if v <= f + 0.03 || v >= t - 0.03 {
                    0.
                } else {
                    0.051 * (u * 1.12 - v * 0.72).sin() + 0.013 * (u * 3.1 + v).sin()
                };
                [
                    u + wave + r.range(-0.009, 0.009),
                    base + r.range(-0.004, 0.003),
                    v + bend + r.range(-0.007, 0.007),
                ]
            };
            let slab = [
                p(x + 0.005, z + 0.005),
                p(x + 0.005, next - 0.005),
                p(right - 0.005, next - 0.005),
                p(right - 0.005, z + 0.005),
            ];
            let col = r.pick(PAVING);
            hewn(b, r, col, slab, 0.035, 0.021 * scale.sqrt());
            x = right;
        }
        z = next;
    }
}

fn puddle(b: &mut Batch, r: &mut Rng, c: P, rx: f32, rz: f32) {
    let phase = r.range(0., TAU);
    let mut points = [[0.; 3]; 73];
    for (i, p) in points[..72].iter_mut().enumerate() {
        let a = i as f32 * TAU / 72.;
        let wobble =
            1. + 0.14 * (3. * a + phase).cos() + 0.103 * (a * 5.2).sin() + r.range(-0.105, 0.105);
        *p = add(
            c,
            [
                wobble * rx * a.cos() + 0.12 * rz * a.sin(),
                0.,
                wobble * rz * a.sin(),
            ],
        );
    }
    points[72] = points[0];
    for pair in points.windows(2) {
        b.tri(Water, 0x676056, c, pair[1], pair[0]);
    }
}

fn stairs(b: &mut Batch, r: &mut Rng) {
    for step in 0..7 {
        let y = (step + 1) as f32 * 0.16;
        let z = -13.55 - step as f32 * 0.4;
        b.block(
            Rock,
            MORTAR,
            [2.81, y * 0.5 - 0.021, z - 0.217],
            [4.70, y, 0.39],
            0.,
        );
        let mut x = 0.46;
        while x < 5.12 {
            let k = if 5.16 - x < 1.17 {
                5.16
            } else {
                x + r.range(0.55, 0.95)
            };
            let col = r.pick(STONE);
            hewn(
                b,
                r,
                col,
                [
                    [x + 0.004, y - 0.012, z - 0.413],
                    [x + 0.004, y - 0.012, z],
                    [k - 0.004, y - 0.012, z],
                    [k - 0.004, y - 0.012, z - 0.413],
                ],
                0.168,
                0.021,
            );
            x = k;
        }
    }
    bed(b, r, [0.46, -25.5, 5.16, -16.35], 1.12, 1.24);
    for side in [0.39, 5.23] {
        let end = if side < 1. { -20.4 } else { -24. };
        let front = -25.5;
        let w = if side < 1. { 5.90 } else { 0.34 };
        let x = if side < 1. {
            side - w * 0.5
        } else {
            side + w * 0.5
        };
        b.block(
            Rock,
            MORTAR,
            [x, 0.547, (front + end) * 0.5],
            [w, 1.19, end - front],
            0.,
        );
    }
    b.block(Rock, MORTAR, [5.33, 0.59, -15.675], [0.34, 1.23, 4.25], 0.);
    for i in 0..7 {
        let z = -13.55 - 0.61 * i as f32;
        hewn(
            b,
            r,
            PALE[1],
            [
                [5.11, 1.20, z - 0.604],
                [5.11, 1.2, z],
                [5.56, 1.2, z],
                [5.56, 1.20, z - 0.604],
            ],
            0.13,
            0.027,
        );
    }
}

pub(super) fn court(b: &mut Batch, r: &mut Rng) {
    for (area, size) in [
        ([-22., -32., 22., -14.], 2.42),
        ([-22., -14., -8., 3.], 2.0),
        ([-8., -14., 8., 3.], 1.0),
        ([8., -14., 22., 3.], 2.25),
        ([-22., 3., 22., 10.], 2.18),
    ] {
        bed(b, r, area, 0., size);
    }
    stairs(b, r);
    for (x, z, rx, rz) in [
        (1.29, -4.66, 0.61, 0.51),
        (2.069, -4.49, 0.13, 0.104),
        (0.79, -4.07, 0.2, 0.11),
        (0.96, -6.14, 0.28, 0.39),
        (0.58, -7.41, 0.7, 0.21),
        (-2.51, -6.26, 0.40, 0.25),
        (1.73, -9.41, 0.46, 0.54),
        (1.54, -12.56, 0.54, 0.24),
        (-9.27, -1.69, 0.75, 0.41),
        (-6.77, -4.68, 0.66, 0.23),
        (-3.9, 0.46, 0.55, 0.34),
        (4.1, 0.83, 0.94, 0.33),
    ] {
        puddle(b, r, [x, 0.0013, z], rx, rz);
    }
    for _ in 0..320 {
        let [x, z] = [r.range(-8., 8.), r.range(-12., 1.)];
        if x.abs() < 2. && r.unit() > 0.22 {
            continue;
        }
        let a = [x, 0.006, z];
        let d = r.range(0.015, 0.05);
        let v = [d * (x * 5.).sin(), 0.002, d * (x * 5.).cos()];
        let u = mul(cross(UP, v), 0.43);
        let col = r.pick(&[0x8c8271, 0x998e7e, 0x80786c]);
        b.quad(Rock, col, sub(a, v), sub(a, u), add(a, v), add(a, u));
    }
}
