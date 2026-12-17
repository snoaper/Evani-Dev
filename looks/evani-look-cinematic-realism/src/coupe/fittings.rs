//! Rear coachwork, brightwork and weathering. Trim is seated on the same
//! parametric surfaces used by the skin, so a change of rake carries through.
use super::*;
use coachwork::{deck, deck_normal, transom};

const BACK: P = [0., 0., 1.];
const RED_LENS: Finish = (Mat::Paint, 0x851504);
const CLARET: Finish = (Mat::Paint, 0x471009);

fn tail_lamps(b: &mut Batch, s: f32) {
    // Pressed mounting cup, rubber isolation ring, ferrule and concentric
    // fluted glass. The hot part of the bulb stays within the red perimeter.
    let at = [s * 0.595, 0.630, 1.9];
    let axis = unit([s * 0.035, 0.018, 1.]);
    turn(
        b,
        OXBLOOD,
        at,
        axis,
        &[
            [0.077, -0.014],
            [0.076, 0.005],
            [0.069, 0.013],
            [0.059, 0.011],
            [0.056, -0.008],
        ],
        56,
    );
    turn(
        b,
        SHUT,
        at,
        axis,
        &[
            [0.062, -0.005],
            [0.062, 0.012],
            [0.057, 0.016],
            [0.050, 0.012],
        ],
        48,
    );
    turn(
        b,
        PEWTER,
        at,
        axis,
        &[
            [0.055, 0.006],
            [0.056, 0.015],
            [0.053, 0.019],
            [0.048, 0.019],
            [0.047, 0.016],
        ],
        56,
    );
    turn(
        b,
        RED_LENS,
        at,
        axis,
        &[
            [0.050, 0.014],
            [0.049, 0.022],
            [0.046, 0.029],
            [0.039, 0.034],
            [0., 0.033],
        ],
        48,
    );
    turn(
        b,
        (Mat::Light, 0xd71f05),
        at,
        axis,
        &[
            [0.044, 0.030],
            [0.042, 0.034],
            [0.038, 0.037],
            [0.035, 0.036],
            [0.032, 0.039],
            [0.025, 0.041],
        ],
        56,
    );
    turn(
        b,
        (Mat::Light, 0xff6419),
        at,
        axis,
        &[[0.026, 0.039], [0.025, 0.043], [0.018, 0.046], [0., 0.046]],
        44,
    );
    turn(
        b,
        (Mat::Light, 0xffbe64),
        at,
        axis,
        &[[0.015, 0.045], [0.013, 0.047], [0., 0.048]],
        32,
    );
    for j in 0..24 {
        let (y, x) = (TAU * j as f32 / 24.).sin_cos();
        let lower = add(at, [x * 0.031, y * 0.031, 0.039]);
        let upper = add(at, [x * 0.040, y * 0.040, 0.035]);
        bar(b, (Mat::Light, 0xff3d07), lower, upper, 0.0013, 6);
    }
    for (x, y, r) in [(0.452, 0.623, 0.033), (0.579, 0.498, 0.027)] {
        let at = transom(s * x, y);
        turn(
            b,
            SHUT,
            at,
            BACK,
            &[
                [r + 0.006, -0.004],
                [r + 0.005, 0.008],
                [r, 0.011],
                [0., 0.007],
            ],
            32,
        );
        turn(
            b,
            STEEL,
            at,
            BACK,
            &[
                [r, 0.007],
                [r, 0.014],
                [r - 0.004, 0.015],
                [r - 0.006, 0.011],
            ],
            32,
        );
        let glass = if x < 0.5 { RED_LENS } else { CLARET };
        turn(
            b,
            glass,
            at,
            BACK,
            &[[r - 0.004, 0.009], [r - 0.007, 0.017], [0., 0.020]],
            32,
        );
        let p = add(at, [-0.005, 0.009, 0.020]);
        bar(b, PEWTER, p, add(p, [0.012, 0., 0.]), 0.0017, 6);
    }
}

fn exhausts(b: &mut Batch) {
    // Raised, oval-ended silencer nestles between the trailing arms. Only
    // the rolled seams and the necks of the outlets clear the lower apron.
    let scale = (Mat::Dark, 0x211d19);
    let burnished = (Mat::Metal, 0x5d554b);
    let oxidised = (Mat::Metal, 0x342e28);
    let drum = [0., 0.342, 1.505];
    turn(
        b,
        scale,
        drum,
        [1., 0., 0.],
        &[
            [0., -0.384],
            [0.051, -0.372],
            [0.076, -0.349],
            [0.085, -0.306],
            [0.085, 0.306],
            [0.076, 0.349],
            [0.051, 0.372],
            [0., 0.384],
        ],
        48,
    );
    for s in [-1., 1.] {
        let at = [s * 0.061, 0.286, 2.008];
        let axis = unit([0., -0.086, 1.]);
        turn(
            b,
            scale,
            at,
            axis,
            &[
                [0.036, -0.486],
                [0.037, -0.325],
                [0.043, -0.252],
                [0.048, -0.154],
                [0.049, -0.098],
            ],
            44,
        );
        turn(
            b,
            oxidised,
            at,
            axis,
            &[
                [0.047, -0.194],
                [0.050, -0.163],
                [0.051, -0.122],
                [0.052, -0.022],
                [0.052, -0.008],
            ],
            56,
        );
        // Keep only the folded edge polished. The bore is an open, soot-lined
        // tube, with a second smaller-diameter baffle 19 cm behind the rim.
        turn(
            b,
            burnished,
            at,
            axis,
            &[
                [0.052, -0.014],
                [0.053, -0.008],
                [0.053, -0.003],
                [0.052, 0.],
                [0.049, 0.001],
                [0.047, -0.001],
                [0.046, -0.005],
            ],
            56,
        );
        turn(
            b,
            (Mat::Dark, 0x090806),
            at,
            axis,
            &[
                [0.046, -0.004],
                [0.045, -0.044],
                [0.044, -0.091],
                [0.041, -0.174],
                [0.035, -0.190],
                [0.030, -0.209],
            ],
            56,
        );
        turn(
            b,
            (Mat::Dark, 0x050405),
            at,
            axis,
            &[[0.036, -0.204], [0., -0.213]],
            48,
        );
        turn(
            b,
            STEEL,
            at,
            axis,
            &[
                [0.05, -0.162],
                [0.053, -0.159],
                [0.053, -0.143],
                [0.05, -0.140],
            ],
            40,
        );
        turn(
            b,
            oxidised,
            add(drum, [s * 0.291, 0., 0.]),
            [1., 0., 0.],
            &[
                [0.084, -0.014],
                [0.088, -0.010],
                [0.088, 0.010],
                [0.084, 0.014],
            ],
            36,
        );
        bar(
            b,
            scale,
            [s * 0.291, 0.276, 1.552],
            [s * 0.416, 0.405, 1.746],
            0.014,
            10,
        );
        bar(
            b,
            scale,
            [s * 0.082, 0.303, 1.854],
            [s * 0.166, 0.379, 1.868],
            0.010,
            10,
        );
    }

    // Stamped valance: the lower return curves underneath and rises over the
    // outlet pair. Run its fasteners and shadow line along the folded metal.
    let apron = |u: f32, v: f32| {
        let x = (u - 0.5) * (1.096 + 0.032 * v);
        let edge = 0.327
            + 0.044 * (1. - smooth((x.abs() - 0.093) / 0.061))
            + 0.031 * smooth((x.abs() - 0.456) / 0.092);
        let y = mix(edge, 0.437 - 0.007 * (PI * u).sin(), v);
        let mut p = transom(x, y.max(0.354));
        p[1] = y;
        p[2] += 0.003 + 0.013 * (v * PI).sin() - 0.039 * smooth((0.357 - y) / 0.038);
        p
    };
    patch(b, (Mat::Paint, 0x522416), [110, 18], false, apron);
    line(b, SHUT, 110, 0.005, |t| apron(t, 0.022));
    line(b, oxidised, 110, 0.003, |t| apron(t, 0.941));
    for i in [3., 17., 31., 45., 65., 79., 93., 107.] {
        let p = apron(i / 110., 0.765);
        bar(b, oxidised, p, add(p, [0., 0., 0.005]), 0.0065, 6);
    }
}

fn filler(b: &mut Batch) {
    let at = deck(0.333, 1.328);
    let n = deck_normal(at[0], at[2]);
    let (a, c) = frame(n);
    let p = |x: f32, y: f32, h: f32| add(at, add(mul(n, h), add(mul(a, x), mul(c, y))));
    turn(
        b,
        SHUT,
        at,
        n,
        &[[0.106, -0.019], [0.105, 0.006], [0.097, 0.015], [0., 0.014]],
        60,
    );
    turn(
        b,
        STEEL,
        at,
        n,
        &[[0.096, 0.006], [0.096, 0.024], [0.085, 0.030], [0., 0.026]],
        56,
    );
    turn(
        b,
        CHROME,
        at,
        n,
        &[
            [0.092, 0.018],
            [0.094, 0.031],
            [0.092, 0.037],
            [0.087, 0.042],
            [0.078, 0.044],
            [0.075, 0.041],
        ],
        64,
    );
    turn(
        b,
        (Mat::Metal, 0x898e95),
        at,
        n,
        &[[0.079, 0.038], [0.076, 0.044], [0.061, 0.049], [0., 0.052]],
        56,
    );
    bar(
        b,
        PEWTER,
        p(-0.027, 0.092, 0.030),
        p(0.027, 0.092, 0.030),
        0.012,
        12,
    );
    b.beam(
        Mat::Metal,
        CHROME.1,
        p(0., -0.103, 0.030),
        p(0., -0.058, 0.049),
        0.038,
        0.011,
    );
    for j in 0..8 {
        let (s, c) = (TAU * (j as f32 + 0.5) / 8.).sin_cos();
        let a = p(0.083 * c, 0.083 * s, 0.040);
        bar(b, PEWTER, a, add(a, mul(n, 0.004)), 0.0032, 8);
    }
}

fn seams(b: &mut Batch) {
    // Double-curvature luggage lid and a fine folded edge on its lower lip.
    let lid = |t: f32| {
        let (s, c) = (TAU * t).sin_cos();
        let ease = |x: f32| x / (x * x + 0.022).powf(0.36);
        let z = 1.437 + 0.306 * ease(s);
        let x = (0.461 - 0.064 * (z - 1.11)) * ease(c);
        deck(x, z)
    };
    line(b, SHUT, 144, 0.0024, lid);
    for s in [-1., 1.] {
        tail_lamps(b, s);
        line(b, SHUT, 48, 0.0039, |t| {
            deck(s * mix(0.584, 0.543, t), mix(0.976, 1.832, t))
        });
        line(b, OXBLOOD, 48, 0.0043, |t| {
            deck(s * mix(0.593, 0.551, t), mix(0.976, 1.832, t))
        });
        line(b, SHUT, 24, 0.0034, |t| {
            transom(s * (0.515 + 0.018 * (PI * t).sin()), mix(0.417, 0.704, t))
        });
        let at = deck(s * 0.358, 1.722);
        let n = deck_normal(at[0], at[2]);
        turn(
            b,
            STEEL,
            at,
            n,
            &[[0.020, -0.004], [0.021, 0.005], [0.018, 0.009], [0., 0.009]],
            18,
        );
        let p = add(at, mul(n, 0.014));
        bar(
            b,
            PEWTER,
            add(p, [-0.014, 0., 0.]),
            add(p, [0.014, 0., 0.]),
            0.004,
            8,
        );
        let hook = transom(s * 0.522, 0.446);
        bar(b, STEEL, hook, add(hook, [0., 0., 0.038]), 0.024, 14);
        line(b, STEEL, 26, 0.006, |t| {
            add(
                hook,
                [
                    0.021 * (TAU * t).cos(),
                    0.046 * (TAU * t).sin() - 0.033,
                    0.039,
                ],
            )
        });
    }
    // A slim, unlettered pressed recess, oxidised frame and four rivets.
    for y in [0.476, 0.628] {
        line(b, SHUT, 30, 0.0035, |t| transom(mix(-0.205, 0.205, t), y));
    }
    for s in [-1., 1.] {
        line(b, SHUT, 12, 0.0035, |t| {
            transom(s * 0.205, mix(0.476, 0.628, t))
        });
        for y in [0.483, 0.622] {
            let at = transom(s * 0.189, y);
            bar(b, PEWTER, at, add(at, [0., 0., 0.004]), 0.004, 8);
        }
    }
    line(b, SHUT, 96, 0.0051, |t| {
        transom(mix(-0.615, 0.615, t), 0.449 - 0.012 * (t * PI).sin())
    });
    line(b, (Mat::Dark, 0x493326), 96, 0.0056, |t| {
        transom(mix(-0.609, 0.609, t), 0.439 - 0.012 * (t * PI).sin())
    });
    line(b, SHUT, 80, 0.0034, |t| {
        transom(mix(-0.593, 0.593, t), 0.708 + 0.006 * (PI * t).sin())
    });
    let at = deck(0., 1.593);
    turn(
        b,
        STEEL,
        at,
        deck_normal(0., 1.593),
        &[[0.022, -0.004], [0.021, 0.010], [0., 0.012]],
        22,
    );
    bar(
        b,
        CHROME,
        add(at, [-0.024, 0.014, 0.]),
        add(at, [0.024, 0.014, 0.]),
        0.004,
        8,
    );
}

/// Small flakes of exposed primer and dried spray, concentrated at the
/// impacted edges. Each flake follows the local tangent of the steel.
fn flake(b: &mut Batch, rng: &mut Rng, finish: Finish, p: P, n: P, size: [f32; 2]) {
    let (a, c) = frame(n);
    let centre = add(p, mul(n, 0.0013));
    let mut rim = [[0.; 3]; 7];
    for (i, q) in rim.iter_mut().enumerate() {
        let (y, x) = (TAU * i as f32 / 7.).sin_cos();
        let k = rng.range(0.57, 1.2);
        *q = add(
            centre,
            add(mul(a, size[0] * x * k), mul(c, size[1] * y * k)),
        );
    }
    for i in 0..7 {
        b.tri(finish.0, finish.1, centre, rim[i], rim[(i + 1) % 7]);
    }
}

fn wear(b: &mut Batch, rng: &mut Rng) {
    let primer = [
        (Mat::Dark, 0x724a37),
        (Mat::Dark, 0x483128),
        (Mat::Dark, 0x92816d),
        (Mat::Dark, 0x956c50),
    ];
    let clay = [
        (Mat::Dark, 0x483128),
        (Mat::Dark, 0x604532),
        (Mat::Dark, 0x846349),
        (Mat::Dark, 0x49392d),
    ];
    for i in 0..88 {
        let x = rng.range(-0.773, 0.773);
        let z = if i < 43 {
            rng.range(1.746, 1.87)
        } else {
            rng.range(1.168, 1.848)
        };
        for j in 0..=i % 5 {
            let xx = x + rng.range(-0.028, 0.028);
            let zz = z + rng.range(-0.012, 0.012);
            if xx.abs() > 0.721 && zz > 1.82 || (xx - 0.333).hypot(zz - 1.328) < 0.112 {
                continue;
            }
            let width = rng.range(0.002, if j == 0 { 0.016 } else { 0.007 });
            let h = rng.range(0.001, 0.008);
            flake(
                b,
                rng,
                primer[(i + j) % 4],
                deck(xx, zz),
                deck_normal(xx, zz),
                [width, h],
            );
        }
    }
    // Mud kicked out behind the tyres dries in small fans on the returns.
    // Differentiate the wing itself so each splinter follows the rolled steel.
    for s in [-1., 1.] {
        for j in 0..154 {
            let rear = j % 3 == 0;
            let z = if rear {
                rng.range(1.621, 1.763)
            } else {
                rng.range(-0.723, 0.632)
            };
            let base = if rear { 0.383 } else { 0.260 };
            let y = base + 0.259 * rng.unit().powi(2);
            for k in 0..(2 + j % 3) {
                let q = z + rng.range(-0.014, 0.024);
                let h = y + rng.range(-0.014, 0.016) + 0.26 * (q - z);
                let side = |h, q| coachwork::side(s, h, q);
                let up = sub(side(h + 0.002, q), side(h - 0.002, q));
                let along = sub(side(h, q + 0.002), side(h, q - 0.002));
                let normal = mul(unit(cross(up, along)), s);
                let r = rng.range(0.0013, if k == 0 { 0.0085 } else { 0.0040 });
                flake(b, rng, clay[(j + k) % 4], side(h, q), normal, [r, r * 0.68]);
            }
        }
        // Short rubbed-through patches on the raised deck edges, with a much
        // smaller amount of exposed metal than dark red oxide.
        for j in 0..23 {
            let z = rng.range(1.191, 1.688);
            let x = s * rng.range(0.682, 0.801);
            for k in 0..4 {
                let xx = x + rng.range(-0.009, 0.009);
                let zz = z + k as f32 * 0.005;
                flake(
                    b,
                    rng,
                    primer[if j % 7 == 0 { 2 } else { j % 2 }],
                    deck(xx, zz),
                    deck_normal(xx, zz),
                    [0.0023, 0.0039],
                );
            }
        }
    }
    for i in 0..560 {
        let x = rng.range(-0.606, 0.606);
        let t = rng.unit().powi(3);
        let y = if i % 6 == 0 {
            rng.range(0.632, 0.713)
        } else {
            0.374 + t * 0.201
        };
        if (x.abs() - 0.595).hypot(y - 0.63) < 0.080 || (x.abs() - 0.452).hypot(y - 0.623) < 0.038 {
            continue;
        }
        let width = rng.range(0.0015, 0.012) * (1. - 0.5 * t);
        let height = rng.range(0.001, 0.009);
        flake(b, rng, clay[i % 4], transom(x, y), BACK, [width, height]);
    }
}

pub(super) fn trim(b: &mut Batch, rng: &mut Rng) {
    seams(b);
    filler(b);
    exhausts(b);
    wear(b, rng);
    super::nose::hardware(b);
}
