//! A traveller in a cream smock, knotted scarf and gathered sea-green breeches.
use super::*;

const OXBLOOD: Paint = (R::Wood, 0x793f2c);
const FAWN: Paint = (R::Cloth, 0xb67544);
const SEAM: Paint = (R::Wood, 0x452a29);
const CUFF: Paint = (R::Wall, 0xe9b884);
const SKIN: Paint = (R::Skin, 0xf0af82);
const RED: Paint = (R::Roof, 0xc55851);

fn band(a: &mut Layers, p: P, r: f32, h: f32, tone: Paint) {
    a.turn(
        tone,
        p,
        &[
            [0.86, -0.5],
            [1., -0.42],
            [1.017, 0.22],
            [0.98, 0.46],
            [0.81, 0.5],
        ],
        [r, h, r],
    );
}

fn limbs(a: &mut Layers, side: f32, k: f32, lean: f32) {
    let high = side > 0.;
    let hip = [side * 0.095, 0.791, 0.];
    let knee = [
        side * 0.124,
        0.468 + k * if high { 0.236 } else { 0.063 },
        0.058 + side * (0.078 + 0.261 * k),
    ];
    let ankle = [
        side * 0.153,
        0.118 + k * if high { 0.32 } else { 0.221 },
        side * (0.093 + k * 0.447),
    ];
    let shin = |t| mix(ankle, knee, t);
    a.line(
        (R::Glass, 0x2d6865),
        &[
            (hip, 0.122),
            (mix(hip, knee, 0.36), 0.134),
            (mix(hip, knee, 0.69), 0.131),
            (knee, 0.081),
        ],
        24,
    );
    a.line(
        SKIN,
        &[(knee, 0.061), (shin(0.69), 0.065), (ankle, 0.049)],
        20,
    );
    a.line(
        (R::Glass, 0x264f53),
        &[
            (mix(knee, hip, 0.14), 0.095),
            (knee, 0.093),
            (shin(0.97), 0.078),
        ],
        20,
    );
    a.line(
        OXBLOOD,
        &[
            (plus(ankle, [0., -0.072, 0.]), 0.066),
            (shin(0.19), 0.079),
            (shin(0.5), 0.067),
            (shin(0.64), 0.096),
        ],
        22,
    );
    band(a, shin(0.6), 0.097, 0.066, FAWN);
    band(a, shin(0.56), 0.097, 0.018, SEAM);
    band(a, shin(0.14), 0.081, 0.028, FAWN);
    let toe = plus(ankle, [0., -0.066, 0.066]);
    a.block(
        SEAM,
        plus(toe, [0., -0.033, 0.]),
        [0.169, 0.038, 0.28],
        0.017,
    );
    a.block(
        OXBLOOD,
        plus(toe, [0., 0.018, 0.]),
        [0.166, 0.098, 0.267],
        0.046,
    );
    for j in 0..3 {
        let t = j as f32 * 0.03;
        a.line(
            CUFF,
            &[
                (plus(toe, [-0.043, 0.042 + t * 0.42, 0.068 - t]), 0.006),
                (plus(toe, [0., 0.069 + t * 0.49, 0.061 - t]), 0.006),
                (plus(toe, [0.046, 0.042 + t * 0.42, 0.053 - t]), 0.004),
            ],
            7,
        );
    }

    let shoulder = [side * 0.181, 1.135, lean];
    let elbow = [
        side * 0.264,
        0.937 + 0.087 * k,
        lean - side * (0.064 + k * 0.216),
    ];
    let wrist = [
        side * 0.29,
        0.759 + 0.168 * k,
        lean + 0.072 - side * (0.076 + k * 0.31),
    ];
    let hand = plus(wrist, [side * 0.007, -0.054, 0.032]);
    a.line(
        PAPER,
        &[
            (shoulder, 0.077),
            (mix(shoulder, elbow, 0.32), 0.103),
            (mix(shoulder, elbow, 0.84), 0.095),
            (elbow, 0.082),
        ],
        22,
    );
    a.line(
        CUFF,
        &[
            (mix(shoulder, elbow, 0.88), 0.102),
            (elbow, 0.102),
            (mix(elbow, wrist, 0.13), 0.078),
        ],
        18,
    );
    a.line(
        SKIN,
        &[
            (elbow, 0.063),
            (mix(elbow, wrist, 0.42), 0.061),
            (wrist, 0.042),
            (hand, 0.051),
            (plus(hand, [0., -0.028, 0.011]), 0.022),
        ],
        20,
    );
    a.line(
        OXBLOOD,
        &[
            (mix(elbow, wrist, 0.61), 0.06),
            (mix(elbow, wrist, 0.73), 0.064),
            (wrist, 0.051),
        ],
        20,
    );
    a.line(
        SKIN,
        &[
            (wrist, 0.028),
            (plus(hand, [-side * 0.036, 0.017, 0.029]), 0.022),
            (plus(hand, [-side * 0.026, 0., 0.044]), 0.011),
        ],
        10,
    );
}

fn scarf(a: &mut Layers, lean: f32, k: f32) {
    let collar = [0., 1.227, lean];
    a.turn(
        RED,
        collar,
        &[
            [0.113, -0.077],
            [0.224, -0.062],
            [0.265, -0.026],
            [0.232, 0.022],
            [0.196, 0.063],
            [0.123, 0.092],
            [0.07, 0.088],
        ],
        [1., 1., 0.804],
    );
    for i in 0..3 {
        let t = i as f32;
        a.line(
            if i == 1 { RED } else { (R::Roof, 0xa84344) },
            &[
                (plus(collar, [-0.204, 0.044 - t * 0.027, 0.043]), 0.033),
                (plus(collar, [-0.177, 0.027 - t * 0.025, -0.115]), 0.041),
                (plus(collar, [0.029, 0.006 - t * 0.017, -0.173]), 0.044),
                (plus(collar, [0.202, 0.08 - t * 0.033, -0.019]), 0.038),
            ],
            17,
        );
    }
    for tail in [0., 1.] {
        // A rolling selvage, raised creases and cut corners at the free
        // ends. Both tails share the knot but have separate wind loads.
        let fabric = |t: f32, v: f32| {
            let u = v * 2. - 1.;
            let twist = 0.49 * (5.68 * t + tail).sin() - 0.21;
            let width = (0.062 + 0.146 * (1. - (1. - t).powi(3)))
                * (1. - tail * 0.63)
                * (1. - 0.16 * t * t);
            let creases = 0.034 * (v * 12.7 + t * 2.9).sin() * (t * 2.47).sin();
            let stretch = t + 0.051 * t.powi(6) * (1.12 - (u - 0.19).abs());
            let lateral = width * u * twist.sin() + creases;
            [
                0.064 + (0.39 - tail * 0.1) * stretch + 0.048 * (8.1 * t).sin() + lateral,
                1.231
                    + (-0.38 + 0.346 * tail + 0.21 * k) * t
                    + 0.073 * (7.91 * t).sin()
                    + u * width * twist.cos(),
                lean - 0.153 - (0.422 - 0.09 * tail) * stretch
                    + 0.053 * (8.9 * t).cos()
                    + lateral * 0.73,
            ]
        };
        a.surface(
            if tail == 0. { (R::Roof, 0xe77764) } else { RED },
            54,
            22,
            false,
            true,
            fabric,
        );
        for edge in [0., 1.] {
            let hem: Vec<_> = (0..=22)
                .map(|j| (fabric(j as f32 / 22., edge), 0.008))
                .collect();
            a.line(
                if edge == 0. {
                    RED
                } else {
                    (R::Cloth, 0xf5a27e)
                },
                &hem,
                7,
            );
        }
    }
}

fn head(a: &mut Layers, lean: f32) {
    let p = [0., 1.47, lean + 0.037];
    a.turn(
        SKIN,
        p,
        &[
            [0.016, -0.183],
            [0.077, -0.177],
            [0.164, -0.093],
            [0.188, -0.027],
            [0.19, 0.083],
            [0.135, 0.128],
            [0.01, 0.16],
        ],
        [1., 1., 1.09],
    );
    for s in [-1., 1.] {
        a.line(
            SKIN,
            &[
                (plus(p, [0.176 * s, -0.057, 0.]), 0.031),
                (plus(p, [0.186 * s, 0., 0.]), 0.046),
            ],
            16,
        );
        a.line(
            SEAM,
            &[
                (plus(p, [0.074 * s, -0.044, 0.182]), 0.013),
                (plus(p, [0.077 * s, -0.004, 0.181]), 0.017),
            ],
            14,
        );
    }
    let hair = plus(p, [0., 0.067, -0.04]);
    a.turn(
        OXBLOOD,
        hair,
        &[
            [0.021, -0.171],
            [0.14, -0.137],
            [0.207, -0.079],
            [0.226, 0.025],
            [0.207, 0.097],
            [0.141, 0.161],
            [0.059, 0.174],
            [0.003, 0.176],
        ],
        [1., 1., 1.08],
    );
    for i in 0..17 {
        let k = i as f32 * 2.4;
        let (s, c) = k.sin_cos();
        let tone = [SEAM, OXBLOOD, (R::Wood, 0x984d36), (R::Wood, 0x603333)][i % 4];
        let length = 0.186 + 0.057 * (3.46 * k).cos();
        let tip = plus(
            hair,
            [
                c * length + 0.058,
                -0.069 + 0.071 * s + 0.041 * (k * 3.).sin(),
                s * length - 0.081,
            ],
        );
        a.line(
            tone,
            &[
                (plus(hair, [0.042 * c, 0.148, 0.048 * s]), 0.033),
                (plus(hair, [0.123 * c, 0.132, 0.135 * s]), 0.057),
                (plus(hair, [0.188 * c, 0.063, 0.184 * s]), 0.055),
                (
                    mix(plus(hair, [0.203 * c, 0.01, 0.205 * s]), tip, 0.48),
                    0.043,
                ),
                (tip, 0.002),
            ],
            15,
        );
    }
    for j in 0..3 {
        let t = j as f32 * 0.041;
        a.line(
            OXBLOOD,
            &[
                (plus(hair, [0., 0.132, -0.063]), 0.032),
                (plus(hair, [-0.042 + t, 0.213 - t, -0.135]), 0.023),
                (plus(hair, [0.092, 0.255 - t, -0.202]), 0.003),
            ],
            12,
        );
    }
}

pub(super) fn figure(a: &mut Layers, k: f32) {
    let lean = 0.029 + 0.179 * k;
    for side in [-1., 1.] {
        limbs(a, side, k, lean);
    }
    a.surface(PAPER, 56, 28, true, false, |u, v| {
        let angle = TAU * u;
        let (s, c) = angle.sin_cos();
        let w =
            0.202 + 0.048 * (v * PI * 2. + 1.47).cos() + 0.016 * (angle * 8. + v).sin() * (1. - v);
        [
            w * c,
            0.665 + 0.535 * v + 0.03 * (angle * 4.).sin() * (1. - v).powi(4),
            lean * v - w * 0.757 * s,
        ]
    });
    a.turn(
        OXBLOOD,
        [0., 0.839, lean * 0.28],
        &[
            [0.207, -0.043],
            [0.213, -0.037],
            [0.209, 0.034],
            [0.182, 0.045],
        ],
        [1., 1., 0.82],
    );
    a.line(
        CUFF,
        &[
            ([0., 1.146, lean], 0.089),
            ([0., 1.405, lean + 0.028], 0.092),
        ],
        20,
    );
    a.line(
        OXBLOOD,
        &[
            ([-0.153, 1.137, lean + 0.119], 0.034),
            ([-0.161, 1.205, lean - 0.056], 0.034),
            ([-0.092, 1.137, lean - 0.185], 0.036),
            ([0.081, 0.971, lean * 0.44 - 0.147], 0.035),
            ([0.191, 0.812, -0.159], 0.034),
        ],
        12,
    );
    let bag = [0.178, 0.77, -0.165];
    a.block(OXBLOOD, bag, [0.251, 0.231, 0.146], 0.052);
    a.block(
        FAWN,
        plus(bag, [0., 0.04, -0.067]),
        [0.248, 0.143, 0.062],
        0.028,
    );
    a.block(
        SEAM,
        plus(bag, [0., -0.021, -0.101]),
        [0.049, 0.101, 0.015],
        0.006,
    );
    a.block(
        HONEY,
        plus(bag, [0., -0.035, -0.114]),
        [0.045, 0.035, 0.019],
        0.007,
    );
    head(a, lean);
    scarf(a, lean, k);
}
