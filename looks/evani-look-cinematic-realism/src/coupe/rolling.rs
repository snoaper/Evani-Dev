//! Cross-laced centre-lock wheels. All axial positions are relative to the hub.
use super::*;

const X: P = [1., 0., 0.];
const ORIGIN: P = [0.; 3];
const TREAD: Finish = (Mat::Dark, 0x39342e);
const WALL: Finish = (Mat::Dark, 0x282521);
const BEAD: Finish = (Mat::Dark, 0x3c3934);
const ALLOY: Finish = (Mat::Metal, 0x908d84);
const HUB: Finish = (Mat::Metal, 0x514d43);

fn radial(x: f32, r: f32, a: f32) -> P {
    [x, r * a.sin(), -r * a.cos()]
}

fn tyre(b: &mut Batch, r: f32, w: f32) {
    // Tall bias-ply sidewall flares at the shoulder before the contact band.
    let half = [
        [0.193, 0.612 * w],
        [0.197, 0.773 * w],
        [0.208, 0.814 * w],
        [0.214, 0.879 * w],
        [0.232, 0.947 * w],
        [0.259, 0.992 * w],
        [r - 0.058, w],
        [r - 0.042, 0.985 * w],
        [r - 0.022, 0.956 * w],
        [r - 0.014, 0.910 * w],
        [r - 0.008, 0.806 * w],
        [r - 0.006, 0.614 * w],
        [r - 0.006, 0.27 * w],
        [r - 0.006, 0.],
    ];
    let mut profile = half
        .iter()
        .rev()
        .skip(1)
        .map(|[a, x]| [*a, -*x])
        .collect::<Vec<_>>();
    profile.reverse();
    profile.extend(half.iter().rev().copied());
    turn(b, WALL, ORIGIN, X, &profile, 96);
    turn(
        b,
        TREAD,
        ORIGIN,
        X,
        &[
            [r - 0.006, -0.009],
            [r - 0.001, -0.007],
            [r, -0.004],
            [r, 0.004],
            [r - 0.001, 0.007],
            [r - 0.006, 0.009],
        ],
        96,
    );
    // Stagger the vulcanised blocks. Each strip has a raised crown, a
    // longitudinal rain channel, rounded shoulders and raked transverse cuts.
    let pitch = TAU / 56.;
    for s in [-1., 1.] {
        for j in 0..56 {
            for (lane, (l, h)) in [(0.081, 0.333), (0.354, 0.612), (0.635, 0.945)]
                .into_iter()
                .enumerate()
            {
                let phase = pitch * (j as f32 + if s > 0. { 0.47 } else { 0. });
                patch(b, TREAD, [5, 6], s < 0., |u, v| {
                    let q = mix(l, h, v);
                    let angle = phase + pitch * (0.915 * u - 0.47 * q + 0.18 * lane as f32);
                    let bevel = (1. - (u.min(1. - u) * 5.).min((v.min(1. - v)) * 6.)).max(0.);
                    let height =
                        r - 0.0015 * q * q - 0.019 * smooth((q - 0.768) / 0.202) - 0.007 * bevel;
                    radial(s * w * q, height, angle)
                });
            }
        }
        // Raised mould rings follow the inflated profile on both faces.
        for (height, offset, dr) in [
            (0.228, 0.938, 0.0025),
            (0.242, 0.973, 0.0015),
            (r - 0.047, 0.995, 0.002),
        ] {
            let axis = [s, 0., 0.];
            turn(
                b,
                BEAD,
                ORIGIN,
                axis,
                &[
                    [height + dr, w * offset - 0.003],
                    [height + dr * 0.6, w * offset + 0.001],
                    [height - dr * 0.6, w * offset + 0.001],
                    [height - dr, w * offset - 0.003],
                ],
                80,
            );
        }
    }
    // Discrete embossed ribs on the sidewall outside the wheel lip.
    for j in 0..96 {
        if j % 24 < 9 {
            continue;
        }
        let a = TAU * j as f32 / 96.;
        let lo = 0.251;
        let hi = (r - 0.055).max(0.262);
        patch(b, BEAD, [2, 4], true, |u, v| {
            let x = (0.984 + 0.022 * (PI * v).sin() + 0.004 * (u * PI).sin()) * w;
            radial(x, mix(lo, hi, v), a + u * 0.009 + 0.015 * v)
        });
    }
}

fn rim(b: &mut Batch, w: f32) {
    let edge = w * 0.819;
    // Deep turned flange and flared spoke bed.
    for s in [-1., 1.] {
        turn(
            b,
            ALLOY,
            ORIGIN,
            [s, 0., 0.],
            &[
                [0.201, 0.],
                [0.201, edge - 0.021],
                [0.209, edge - 0.008],
                [0.209, edge],
                [0.205, edge + 0.004],
                [0.195, edge + 0.004],
                [0.190, edge],
                [0.186, edge - 0.019],
                [0.181, edge - 0.032],
                [0.172, edge - 0.038],
                [0.171, edge - 0.049],
                [0.176, edge - 0.057],
                [0.176, 0.],
            ],
            80,
        );
        turn(
            b,
            CHROME,
            ORIGIN,
            [s, 0., 0.],
            &[
                [0.206, edge + 0.003],
                [0.204, edge + 0.006],
                [0.198, edge + 0.006],
                [0.194, edge + 0.003],
            ],
            80,
        );
    }
    // The vented rotor is part of the rotating assembly.
    turn(
        b,
        STEEL,
        ORIGIN,
        X,
        &[
            [0., -0.047],
            [0.143, -0.047],
            [0.146, -0.045],
            [0.146, -0.023],
            [0.143, -0.020],
            [0., -0.020],
        ],
        64,
    );
    turn(
        b,
        HUB,
        ORIGIN,
        X,
        &[
            [0.141, -0.020],
            [0.140, -0.018],
            [0.069, -0.018],
            [0.064, -0.020],
        ],
        64,
    );
    for j in 0..24 {
        let a = TAU * j as f32 / 24.;
        for r in [0.102, 0.125] {
            let at = radial(-0.017, r, a + r * 3.4);
            turn(b, BLACK, at, X, &[[0.0037, 0.], [0., 0.]], 8);
        }
    }
    let bed = edge - 0.043;
    turn(
        b,
        HUB,
        ORIGIN,
        X,
        &[
            [0.042, -0.082],
            [0.049, -0.041],
            [0.053, -0.033],
            [0.053, 0.011],
            [0.061, 0.017],
            [0.059, 0.023],
            [0.045, 0.028],
            [0.042, bed - 0.005],
            [0.054, bed + 0.012],
            [0.052, bed + 0.019],
            [0.040, bed + 0.024],
            [0., bed + 0.024],
        ],
        48,
    );
    for j in 0..60 {
        let a = TAU * j as f32 / 60.;
        let hand = if j % 2 == 0 { 1. } else { -1. };
        let course = if j % 4 < 2 { 1. } else { 0. };
        let inner = radial(mix(0.018, bed + 0.015, course), 0.053, a + 0.96 * hand);
        let outer = radial(bed - 0.004 * course, 0.176, a);
        let nipple = lerp(outer, inner, 0.088);
        bar(
            b,
            if course > 0. { ALLOY } else { PEWTER },
            inner,
            nipple,
            0.0022,
            7,
        );
        bar(b, CHROME, nipple, outer, 0.0037, 8);
    }
    let face = bed + 0.018;
    turn(
        b,
        CHROME,
        ORIGIN,
        X,
        &[
            [0.043, face],
            [0.045, face + 0.009],
            [0.042, face + 0.032],
            [0.031, face + 0.038],
            [0.023, face + 0.039],
            [0.020, face + 0.036],
            [0., face + 0.036],
        ],
        48,
    );
    // Curved three-eared centre lock, cast into one boss.
    for k in 0..3 {
        let angle = k as f32 * TAU / 3.;
        let wing = |u: f32, v: f32| {
            let r = mix(0.034, 0.087, u);
            let a = angle + u * 0.39 + v * 0.22 * (1. - 0.51 * u);
            let x = face + 0.019 + 0.007 * u + 0.006 * (1. - v * v);
            radial(x, r, a)
        };
        patch(b, CHROME, [14, 10], false, |u, v| wing(u, v * 2. - 1.));
        patch(b, PEWTER, [14, 10], true, |u, v| {
            add(wing(u, v * 2. - 1.), [-0.012, 0., 0.])
        });
        for s in [-1., 1.] {
            patch(b, ALLOY, [14, 2], s < 0., |u, v| {
                add(wing(u, s), [-v * 0.012, 0., 0.])
            });
        }
        patch(b, ALLOY, [10, 2], true, |u, v| {
            add(wing(1., u * 2. - 1.), [-v * 0.012, 0., 0.])
        });
    }
    let valve = radial(edge - 0.004, 0.184, 0.43);
    bar(
        b,
        BLACK,
        valve,
        add(valve, [0.009, -0.010, 0.018]),
        0.004,
        8,
    );
}

/// Fixed chassis hardware ends inside the rotating hub bore. The wishbones
/// run inboard of the swept rim so the front wheels can steer independently.
pub(super) fn suspension(b: &mut Batch) {
    for [x, y, z] in hubs() {
        let s = x.signum();
        let knuckle = x - s * 0.095;
        let boss = [knuckle, y, z];
        let upper = [knuckle - s * 0.025, y + 0.094, z];
        let lower = [knuckle, y - 0.109, z];
        bar(b, STEEL, lower, upper, 0.023, 12);
        bar(b, BLACK, boss, [x - s * 0.054, y, z], 0.035, 18);
        for d in [-1., 1.] {
            bar(
                b,
                STEEL,
                [s * 0.407, y - 0.082, z + d * 0.177],
                lower,
                0.014,
                10,
            );
            bar(
                b,
                STEEL,
                [s * 0.428, y + 0.108, z + d * 0.138],
                upper,
                0.011,
                10,
            );
        }
        // Exposed spring and damper just inside the wheelhouse.
        let foot = [s * 0.580, y - 0.083, z + 0.008];
        let top = [s * 0.478, y + 0.279, z + 0.008];
        let axis = unit(sub(top, foot));
        let (a, c) = frame(axis);
        bar(b, STEEL, foot, lerp(foot, top, 0.64), 0.026, 14);
        bar(b, PEWTER, lerp(foot, top, 0.64), top, 0.010, 12);
        for t in [0.153, 0.923] {
            let at = lerp(foot, top, t);
            bar(b, BLACK, at, add(at, mul(axis, 0.009)), 0.053, 18);
        }
        line(b, BLACK, 96, 0.0065, |t| {
            let (sin, cos) = (TAU * t * 6.).sin_cos();
            add(
                lerp(foot, top, mix(0.165, 0.927, t)),
                add(mul(a, 0.043 * cos), mul(c, 0.043 * sin)),
            )
        });
        if z > 0. {
            bar(b, STEEL, [s * 0.227, y, z], boss, 0.021, 12);
            let at = [s * 0.595, y, z];
            turn(
                b,
                RUBBER,
                at,
                [s, 0., 0.],
                &[
                    [0.022, 0.],
                    [0.033, 0.010],
                    [0.026, 0.019],
                    [0.039, 0.030],
                    [0.031, 0.040],
                    [0.045, 0.051],
                    [0.036, 0.064],
                    [0.048, 0.076],
                    [0.046, 0.098],
                    [0.022, 0.109],
                ],
                22,
            );
        } else {
            bar(
                b,
                BLACK,
                [s * 0.399, y - 0.018, z + 0.133],
                [knuckle, y, z + 0.064],
                0.011,
                10,
            );
            bar(b, STEEL, boss, [knuckle, y, z + 0.067], 0.015, 10);
        }
    }
    // Fin-equipped transaxle and the collectors feeding the rear silencer.
    b.block(
        Mat::Metal,
        STEEL.1,
        [0., 0.285, 1.128],
        [0.481, 0.250, 0.532],
        0.064,
    );
    for j in -5..=5 {
        let x = j as f32 * 0.034;
        bar(b, STEEL, [x, 0.160, 0.924], [x, 0.160, 1.334], 0.006, 8);
    }
    for s in [-1., 1.] {
        for j in 0..4 {
            let z = 0.710 + j as f32 * 0.103;
            let x = s * (0.336 + 0.032 * j as f32);
            line(b, STEEL, 24, 0.017, |t| {
                bezier(
                    [
                        [s * 0.33, 0.414, z],
                        [x, 0.156, z + 0.033],
                        [x, 0.198, 1.382],
                        [s * 0.295, 0.245, 1.504],
                    ],
                    t,
                )
            });
        }
    }
}

pub(super) fn assemble(b: &mut Batch, front: bool) {
    let (radius, width) = if front { (FR, 0.109) } else { (RR, 0.139) };
    tyre(b, radius, width);
    rim(b, width);
}
