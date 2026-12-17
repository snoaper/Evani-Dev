//! The glasshouse is four pierced skins sharing the roof and sill curves.
//! Rubber reveals, polished edges and the glazing occupy separate depths.
use super::*;
use coachwork::deck;

const HIDE: Finish = (Mat::Cloth, 0x382a26);
const LEATHER: Finish = (Mat::Cloth, 0x231814);
const HARNESS: Finish = (Mat::Cloth, 0x81422d);
const DASH: Finish = (Mat::Dark, 0x2a2523);
const ALLOY: Finish = (Mat::Metal, 0x787167);

fn roof(u: f32, t: f32) -> P {
    let half = if t < 0. { 0.527 } else { 0.541 };
    [
        u * (0.605 - 0.017 * t * t),
        1.335 - 0.033 * u * u - 0.047 * u.powi(10) - 0.042 * t * t - 0.033 * t.powi(8),
        t * (half - 0.035 * u * u - 0.041 * u.powi(8)) - 0.068,
    ]
}

fn cowl(u: f32, d: f32) -> P {
    let mut p = deck(u * 0.682, coachwork::cowl_z(u, d));
    p[1] -= 0.017;
    p
}

fn end(u: f32, v: f32, d: f32) -> P {
    let h = (v * PI).sin();
    // Rolled edges draw the metal down into the belt on either side of the pane.
    let mut p = lerp(cowl(u, d), roof(u, d), v);
    p[0] += 0.026 * u * h;
    p[1] += h * (0.018 - 0.008 * u * u);
    p[2] += h * d * (0.046 - 0.013 * u * u);
    p
}

fn side(s: f32, t: f32, v: f32) -> P {
    let q = t * 0.5 + 0.5;
    let low = lerp(cowl(s, -1.), cowl(s, 1.), q);
    let mut belt = deck(low[0] + s * 0.028 * (1. - t * t), low[2]);
    belt[1] -= 0.017;
    // Coons interpolation between the four shared boundary curves.
    let corner = lerp(end(s, v, -1.), end(s, v, 1.), q);
    let top = lerp(roof(s, -1.), roof(s, 1.), q);
    add(corner, lerp(sub(belt, low), sub(roof(s, t), top), v))
}

#[derive(Clone, Copy)]
enum Window {
    End(f32),
    Door(f32),
}

impl Window {
    fn surface(self, u: f32, v: f32) -> P {
        match self {
            Self::End(d) => end(u, v, d),
            Self::Door(s) => side(s, u, v),
        }
    }
    fn outside(self) -> P {
        match self {
            Self::End(d) => unit([0., 0.82, d]),
            Self::Door(s) => unit([s, 0.28, 0.]),
        }
    }
    fn reversed(self) -> bool {
        match self {
            Self::End(d) => d < 0.,
            Self::Door(s) => s > 0.,
        }
    }
    fn limits(self, v: f32) -> [f32; 2] {
        let r = (1. - v.min(1. - v) / 0.18).max(0.);
        let corner = 1. - (1. - r * r).max(0.).sqrt();
        match self {
            Self::End(d) => {
                let w = if d > 0. { 0.873 + v * 0.033 } else { 0.907 };
                [-w + 0.094 * corner, w - 0.094 * corner]
            }
            Self::Door(_) => [-0.888 + 0.077 * corner, 0.717 - 0.139 * v - 0.077 * corner],
        }
    }
    fn height(self, v: f32) -> f32 {
        match self {
            Self::End(_) => mix(0.127, 0.885, v),
            Self::Door(_) => mix(0.125, 0.923, v),
        }
    }
    fn pane(self, u: f32, v: f32) -> P {
        let [a, b] = self.limits(v);
        self.surface(mix(a, b, u), self.height(v))
    }
    fn construct(self, b: &mut Batch) {
        let rev = self.reversed();
        let outward = self.outside();
        let inside = mul(outward, -0.014);
        let lo = self.height(0.);
        let hi = self.height(1.);
        for (start, stop) in [(0., lo), (hi, 1.)] {
            patch(b, VERMILION, [88, 10], rev, |u, v| {
                self.surface(u * 2. - 1., mix(start, stop, v))
            });
        }
        for left in [true, false] {
            patch(b, VERMILION, [18, 40], rev, |u, v| {
                let [a, r] = self.limits(v);
                self.surface(
                    if left { mix(-1., a, u) } else { mix(r, 1., u) },
                    self.height(v),
                )
            });
        }
        if let Self::End(_) = self {
            patch(b, GLAZING, [60, 40], rev, |u, v| {
                add(self.pane(u, v), inside)
            });
        } else {
            // The door window is wound down, leaving the forward vent light.
            patch(b, GLAZING, [14, 40], rev, |u, v| {
                add(self.pane(u * 0.156, v), inside)
            });
            line(b, BLACK, 40, 0.010, |v| add(self.pane(0.156, v), inside));
            line(b, CHROME, 40, 0.004, |v| {
                add(self.pane(0.156, v), mul(inside, 0.40))
            });
        }
        let mut edge = Vec::new();
        for k in 0..60 {
            edge.push(self.pane(k as f32 / 60., 0.));
        }
        for k in 0..40 {
            edge.push(self.pane(1., k as f32 / 40.));
        }
        for k in 0..60 {
            edge.push(self.pane(1. - k as f32 / 60., 1.));
        }
        for k in 0..40 {
            edge.push(self.pane(0., 1. - k as f32 / 40.));
        }
        edge.push(edge[0]);
        for pair in edge.windows(2) {
            let [p, q] = if rev {
                [pair[1], pair[0]]
            } else {
                [pair[0], pair[1]]
            };
            b.quad(Mat::Dark, BLACK.1, p, q, add(q, inside), add(p, inside));
        }
        let seal = edge
            .iter()
            .map(|&p| add(p, mul(inside, 0.46)))
            .collect::<Vec<_>>();
        let trim = edge
            .iter()
            .map(|&p| add(p, mul(outward, 0.004)))
            .collect::<Vec<_>>();
        cord(b, BLACK, &seal, 0.012, 10);
        cord(b, CHROME, &trim, 0.0044, 10);
    }
}

pub(super) fn greenhouse(b: &mut Batch) {
    patch(b, VERMILION, [84, 64], true, |u, v| {
        roof(2. * u - 1., 2. * v - 1.)
    });
    patch(b, DASH, [32, 28], false, |u, v| {
        add(roof(2. * u - 1., 2. * v - 1.), [0., -0.014, 0.])
    });
    for s in [-1., 1.] {
        Window::End(s).construct(b);
        Window::Door(s).construct(b);
        // Rolled seams on the roof and the rain channels on the A and C pillars.
        line(b, OXBLOOD, 54, 0.010, |t| roof(s, t * 2. - 1.));
        line(b, CHROME, 54, 0.0035, |t| {
            add(roof(s, t * 2. - 1.), [s * 0.008, 0.005, 0.])
        });
        for d in [-1., 1.] {
            line(b, VERMILION, 44, 0.011, |v| end(s, v, d));
            line(b, PEWTER, 44, 0.0038, |v| {
                add(end(s, v, d), [0.009 * s, 0., 0.004 * d])
            });
        }
    }
    // A pinched roof flange returns over each screen. The inner lip is
    // dark rubber and the narrow bead on its crown is polished enamel.
    for d in [-1., 1.] {
        line(b, OXBLOOD, 80, 0.0042, |u| end(1.978 * u - 0.989, 0.962, d));
        line(b, VERMILION, 80, 0.0053, |u| {
            end(1.978 * u - 0.989, 0.978, d)
        });
        for s in [-1., 1.] {
            line(b, SHUT, 36, 0.0026, |v| {
                end(0.949 * s, mix(0.088, 0.965, v), d)
            });
            line(b, VERMILION, 36, 0.0042, |v| {
                end(0.958 * s, mix(0.088, 0.965, v), d)
            });
        }
    }
    // Parked twin wipers, pivot nuts and angled arms follow the front glass.
    let screen = Window::End(-1.);
    for start in [0.225, 0.641] {
        let pivot = screen.pane(start, 0.009);
        bar(b, PEWTER, pivot, add(pivot, [0., 0.016, -0.015]), 0.011, 12);
        line(b, STEEL, 10, 0.005, |t| {
            add(
                screen.pane(start + 0.119 * t, 0.014 + 0.086 * t),
                [0., 0.010, -0.009],
            )
        });
        line(b, BLACK, 32, 0.007, |t| {
            add(
                screen.pane(start + 0.279 * t - 0.019, 0.078 + 0.05 * t),
                [0., -0.002, 0.001],
            )
        });
    }
}

fn bucket(b: &mut Batch, x: f32) {
    // Moulded shell, with its wings pulled forward around the driver's ribs.
    let shape = |u: f32, v: f32| {
        [
            x + u * (0.238 - 0.040 * v + 0.009 * (v * PI).sin()),
            0.368 + 0.644 * v - 0.04 * v * u.powi(4),
            0.076 + 0.172 * v + 0.047 * (v * PI).sin() - 0.157 * u.powi(4),
        ]
    };
    patch(b, LEATHER, [30, 30], true, |u, v| shape(2. * u - 1., v));
    patch(b, DASH, [30, 30], false, |u, v| {
        add(shape(2. * u - 1., v), [0., 0., 0.041])
    });
    line(b, HIDE, 36, 0.022, |u| {
        add(shape(u * 2. - 1., 1.), [0., 0., 0.021])
    });
    for s in [-1., 1.] {
        line(b, HIDE, 28, 0.029, |v| add(shape(s, v), [0., 0., 0.015]));
        line(b, HIDE, 22, 0.043, |u| {
            [
                x + s * 0.212,
                0.413 + 0.018 * (PI * u).sin(),
                mix(-0.385, 0.075, u),
            ]
        });
        // Harness runs over the seat and anchors behind the cross-tube.
        let route = [
            [x + s * 0.142, 0.410, -0.001],
            [x + s * 0.082, 0.964, 0.134],
            [x + s * 0.084, 1.039, 0.239],
            [x + s * 0.095, 1.029, 0.287],
            [x + s * 0.109, 0.800, 0.584],
        ];
        for pair in route.windows(2) {
            b.beam(HARNESS.0, HARNESS.1, pair[0], pair[1], 0.042, 0.008);
        }
        b.block(
            Mat::Metal,
            PEWTER.1,
            [x + s * 0.091, 0.664, 0.072],
            [0.051, 0.053, 0.015],
            0.005,
        );
    }
    b.block(
        Mat::Cloth,
        HIDE.1,
        [x, 0.372, -0.151],
        [0.427, 0.117, 0.505],
        0.048,
    );
    for j in -2..=2 {
        let u = j as f32 * 0.248;
        line(b, HIDE, 24, 0.025, |v| {
            add(shape(u, v * 0.784 + 0.061), [0., 0., -0.005])
        });
        line(b, LEATHER, 12, 0.004, |t| {
            [x + u * 0.258, 0.431, mix(-0.367, 0.036, t)]
        });
    }
    b.block(
        Mat::Cloth,
        LEATHER.1,
        [x, 1.045, 0.277],
        [0.205, 0.147, 0.092],
        0.045,
    );
    // Piped leather seam follows the curved headrest, with a harness loop
    // and a stamped buckle on each shoulder of the seat shell.
    for s in [-1., 1.] {
        line(b, HIDE, 20, 0.0035, |t| {
            [
                x + s * (0.092 - 0.037 * t.powi(3)),
                1.002 + 0.101 * t,
                0.307,
            ]
        });
        let at = [x + s * 0.095, 1.016, 0.307];
        b.block(Mat::Metal, STEEL.1, at, [0.052, 0.028, 0.014], 0.006);
        b.block(
            Mat::Cloth,
            HARNESS.1,
            add(at, [0., 0., 0.008]),
            [0.035, 0.022, 0.008],
            0.003,
        );
    }
}

fn cage(b: &mut Batch) {
    for s in [-1., 1.] {
        let mut roll = vec![[s * 0.528, 0.310, 0.392], [s * 0.528, 1.070, 0.361]];
        for k in 1..=16 {
            let (y, x) = (FRAC_PI_2 * k as f32 / 16.).sin_cos();
            roll.push([s * (0.386 + 0.142 * x), 1.070 + 0.142 * y, 0.361]);
        }
        roll.push([0., 1.234, 0.361]);
        cord(b, STEEL, &roll, 0.022, 14);
        bar(
            b,
            ALLOY,
            [s * 0.278, 1.205, 0.364],
            [s * 0.391, 0.707, 0.999],
            0.0115,
            16,
        );
        bar(
            b,
            (Mat::Metal, 0x44332b),
            [s * 0.312, 1.204, 0.369 + s * 0.021],
            [-s * 0.093, 0.574, 0.484 + s * 0.021],
            0.016,
            14,
        );
        bar(
            b,
            STEEL,
            [s * 0.479, 1.164, 0.360],
            [s * 0.481, 1.152, -0.482],
            0.018,
            12,
        );
        bar(
            b,
            STEEL,
            [s * 0.481, 1.152, -0.482],
            [s * 0.571, 0.468, -1.018],
            0.018,
            12,
        );
        bar(
            b,
            BLACK,
            [s * 0.595, 0.542, -0.719],
            [s * 0.528, 0.497, 0.392],
            0.025,
            12,
        );
        // A padded inner hoop curves around the seats. Its forward runners
        // close into the transverse windscreen tube rather than ending in air.
        let hoop = |t: f32| {
            bezier(
                [
                    [s * 0.496, 0.850, 0.392],
                    [s * 0.438, 1.193, 0.375],
                    [s * 0.284, 1.179, 0.363],
                    [s * 0.217, 1.221, 0.361],
                ],
                t,
            )
        };
        line(b, BLACK, 28, 0.026, hoop);
        for t in [0.26, 0.69] {
            bar(
                b,
                (Mat::Metal, 0x453e35),
                hoop(t),
                hoop(t + 0.028),
                0.027,
                12,
            );
        }
        for at in [[s * 0.285, 1.177, 0.399], [s * 0.376, 0.774, 0.914]] {
            bar(b, STEEL, at, add(at, [s * 0.005, -0.023, 0.029]), 0.021, 12);
        }
    }
    // A slim tie bar and parcel shelf sit below the rear sight line. The
    // alloy cover on the power unit is recessed between the two headrests.
    bar(
        b,
        (Mat::Metal, 0x554237),
        [-0.519, 0.978, 0.391],
        [0.519, 0.978, 0.391],
        0.011,
        12,
    );
    bar(
        b,
        BLACK,
        [-0.521, 0.948, 0.393],
        [0.521, 0.948, 0.393],
        0.010,
        12,
    );
    bar(
        b,
        DASH,
        [-0.531, 0.858, 0.390],
        [0.531, 0.858, 0.390],
        0.020,
        16,
    );
    bar(
        b,
        DASH,
        [-0.485, 1.153, -0.480],
        [0.485, 1.153, -0.480],
        0.019,
        16,
    );
}

fn instruments(b: &mut Batch) {
    b.block(
        DASH.0,
        DASH.1,
        [0., 0.739, -0.831],
        [1.258, 0.182, 0.252],
        0.054,
    );
    b.block(
        LEATHER.0,
        LEATHER.1,
        [0., 0.837, -0.836],
        [1.246, 0.058, 0.285],
        0.027,
    );
    for (x, r) in [
        (-0.424, 0.054),
        (-0.294, 0.064),
        (-0.163, 0.047),
        (-0.046, 0.032),
        (0.039, 0.032),
        (0.124, 0.032),
    ] {
        let centre = [x, 0.763, -0.699];
        turn(
            b,
            PEWTER,
            centre,
            [0., 0., 1.],
            &[
                [r, -0.013],
                [r, 0.007],
                [r - 0.006, 0.012],
                [r - 0.007, 0.007],
            ],
            28,
        );
        turn(
            b,
            SHADOW,
            centre,
            [0., 0., 1.],
            &[[r - 0.006, 0.007], [0., 0.007]],
            28,
        );
        bar(
            b,
            CHROME,
            add(centre, [0., 0., 0.009]),
            add(centre, [r * 0.48, r * 0.51, 0.009]),
            0.0017,
            6,
        );
    }
    let steering = [-0.304, 0.799, -0.493];
    let axis = unit([0., 0.412, 1.]);
    let (a, c) = frame(axis);
    let rim = |t: f32| {
        add(
            steering,
            add(
                mul(a, 0.173 * (t * TAU).cos()),
                mul(c, 0.173 * (t * TAU).sin()),
            ),
        )
    };
    bar(b, BLACK, [-0.304, 0.672, -0.784], steering, 0.031, 20);
    turn(
        b,
        STEEL,
        steering,
        axis,
        &[[0.053, -0.023], [0.047, 0.026], [0.041, 0.031], [0., 0.031]],
        28,
    );
    line(b, (Mat::Wood, 0x7d4528), 54, 0.013, rim);
    for t in [-0.25, 0.027, 0.473] {
        b.beam(Mat::Metal, PEWTER.1, steering, rim(t), 0.025, 0.009);
    }
    b.block(
        Mat::Dark,
        RUBBER.1,
        [0., 0.341, -0.111],
        [0.132, 0.218, 1.091],
        0.034,
    );
    bar(
        b,
        CHROME,
        [0., 0.438, -0.218],
        [0., 0.666, -0.153],
        0.009,
        12,
    );
    b.ellipsoid(
        Mat::Wood,
        0x7d4528,
        [0., 0.671, -0.151],
        [0.061, 0.063, 0.061],
        16,
    );
    bar(
        b,
        BLACK,
        [0., 1.235, -0.489],
        [0., 1.084, -0.635],
        0.008,
        10,
    );
    b.block(
        Mat::Dark,
        BLACK.1,
        [0., 1.074, -0.641],
        [0.213, 0.057, 0.024],
        0.011,
    );
    b.block(
        Mat::Metal,
        PEWTER.1,
        [0., 1.074, -0.627],
        [0.201, 0.045, 0.005],
        0.002,
    );
}

pub(super) fn interior(b: &mut Batch) {
    b.block(
        Mat::Dark,
        BLACK.1,
        [0., 0.274, -0.082],
        [1.212, 0.046, 1.674],
        0.016,
    );
    for s in [-1., 1.] {
        bucket(b, s * 0.308);
        b.block(
            Mat::Cloth,
            LEATHER.1,
            [s * 0.612, 0.527, -0.047],
            [0.048, 0.49, 1.407],
            0.022,
        );
        b.block(
            Mat::Dark,
            DASH.1,
            [s * 0.580, 0.631, -0.121],
            [0.043, 0.057, 0.371],
            0.018,
        );
    }
    cage(b);
    instruments(b);
    // Firewall, ribbed engine cover and paired intake trumpets below the rear pane.
    b.block(
        Mat::Dark,
        BLACK.1,
        [0., 0.568, 0.544],
        [1.198, 0.568, 0.078],
        0.025,
    );
    b.block(
        Mat::Dark,
        DASH.1,
        [0., 0.713, 0.794],
        [1.173, 0.163, 0.439],
        0.046,
    );
    for s in [-1., 1.] {
        b.block(
            Mat::Metal,
            STEEL.1,
            [s * 0.254, 0.807, 0.786],
            [0.286, 0.107, 0.408],
            0.034,
        );
        for j in 0..4 {
            let z = 0.624 + j as f32 * 0.102;
            let at = [s * 0.237, 0.854, z];
            turn(
                b,
                PEWTER,
                at,
                [0., 1., 0.],
                &[
                    [0.032, 0.],
                    [0.030, 0.032],
                    [0.041, 0.046],
                    [0.038, 0.050],
                    [0.028, 0.034],
                ],
                22,
            );
            turn(
                b,
                SHADOW,
                at,
                [0., 1., 0.],
                &[[0.029, 0.035], [0., 0.027]],
                22,
            );
        }
        for j in 0..6 {
            let x = s * (0.317 + j as f32 * 0.013);
            bar(b, PEWTER, [x, 0.859, 0.621], [x, 0.859, 0.947], 0.004, 8);
        }
    }
}
