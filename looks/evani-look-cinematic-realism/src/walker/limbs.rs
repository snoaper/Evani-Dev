//! Cut and sewn pieces are built once about their joint pivots. The loose
//! ends of sleeves, trouser knees and boot shafts overlap the next joint.
use super::{motion::*, tailor::*, *};

pub(super) struct Side<T = Parts> {
    pub(super) thigh: T,
    pub(super) calf: T,
    pub(super) foot: T,
    pub(super) arm: T,
    pub(super) forearm: T,
    pub(super) hand: T,
}

impl Side<Batch> {
    pub(super) fn sew(side: f32) -> Self {
        Self {
            thigh: trousers(side),
            calf: gaiter(side),
            foot: shoe(side),
            arm: sleeve(side),
            forearm: cuff(side),
            hand: palm(side),
        }
    }

    pub(super) fn slots(&self) -> usize {
        [
            &self.thigh,
            &self.calf,
            &self.foot,
            &self.arm,
            &self.forearm,
            &self.hand,
        ]
        .into_iter()
        .map(Batch::len)
        .sum()
    }

    pub(super) fn install(self, lib: &mut MeshLibrary) -> Result<Side, String> {
        Ok(Side {
            thigh: self.thigh.install(lib)?,
            calf: self.calf.install(lib)?,
            foot: self.foot.install(lib)?,
            arm: self.arm.install(lib)?,
            forearm: self.forearm.install(lib)?,
            hand: self.hand.install(lib)?,
        })
    }
}

fn trousers(side: f32) -> Batch {
    let mut b = Batch::new();
    let pattern = [
        [-FEMUR - 0.055, 0.009, 0.025, 0.025],
        [-0.482, 0.007, 0.054, 0.049],
        [-0.460, 0.008, 0.066, 0.059],
        [-0.429, 0.005, 0.073, 0.065],
        [-0.413, 0.000, 0.068, 0.061],
        [-0.401, -0.003, 0.075, 0.069],
        [-0.386, -0.004, 0.070, 0.064],
        [-0.373, -0.006, 0.082, 0.071],
        [-0.358, -0.006, 0.078, 0.068],
        [-0.338, -0.003, 0.084, 0.074],
        [-0.307, 0.000, 0.083, 0.073],
        [-0.255, 0.002, 0.091, 0.077],
        [-0.206, 0.007, 0.097, 0.083],
        [-0.142, 0.004, 0.106, 0.088],
        [-0.089, -0.002, 0.110, 0.091],
        [-0.066, -0.004, 0.115, 0.093],
        [-0.044, -0.010, 0.113, 0.091],
        [-0.025, -0.014, 0.116, 0.094],
        [0.012, -0.013, 0.111, 0.090],
        [0.051, -0.017, 0.087, 0.076],
        [0.078, -0.018, 0.041, 0.046],
    ];
    let seam = rumple(
        &mut b,
        WOOL,
        &pattern,
        side,
        &[
            [-0.440, 0.008, 0.010, 0.015, -0.4],
            [-0.409, 0.011, 0.016, -0.023, 0.35],
            [-0.373, 0.008, 0.013, 0.027, -0.06],
            [-0.352, 0.011, 0.014, 0.023, -1.14],
            [-0.299, 0.015, 0.008, 0.048, 0.29],
            [-0.149, 0.013, 0.010, -0.052, -0.55],
            [-0.096, 0.011, 0.012, 0.024, 0.91],
        ],
    );
    piping(&mut b, SEAM, &seam, 0.0027);
    // Stressed seams and a folded patch-pocket lip on the outer thigh.
    let pocket = [
        (
            [-0.069, -0.143, 0.070 * side],
            [-0.069, -0.154, 0.071 * side],
        ),
        (
            [-0.026, -0.126, 0.089 * side],
            [-0.026, -0.137, 0.089 * side],
        ),
        ([0.019, -0.109, 0.091 * side], [0.019, -0.120, 0.091 * side]),
        ([0.065, -0.090, 0.070 * side], [0.065, -0.101, 0.070 * side]),
    ];
    strap(&mut b, (Mat::Cloth, 0x645947), &pocket, SEAM);
    b
}

fn gaiter(side: f32) -> Batch {
    let mut b = Batch::new();
    rumple(
        &mut b,
        WOOL,
        &[
            [-0.191, -0.012, 0.045, 0.044],
            [-0.147, -0.014, 0.066, 0.061],
            [-0.126, -0.016, 0.071, 0.068],
            [-0.106, -0.014, 0.086, 0.078],
            [-0.085, -0.013, 0.076, 0.073],
            [-0.073, -0.006, 0.081, 0.075],
            [-0.061, -0.008, 0.074, 0.068],
            [-0.050, -0.002, 0.077, 0.071],
            [-0.030, 0.001, 0.068, 0.066],
            [0.006, 0.003, 0.067, 0.062],
            [0.035, 0.003, 0.056, 0.055],
            [0.053, 0.001, 0.029, 0.041],
        ],
        side,
        &[
            [-0.097, 0.009, 0.014, 0.013, -0.45],
            [-0.072, 0.009, 0.013, -0.017, 0.1],
            [-0.040, 0.010, 0.008, 0.019, -0.56],
        ],
    );
    let shaft = [
        [-TIBIA - 0.042, -0.009, 0.044, 0.038],
        [-0.446, -0.004, 0.060, 0.052],
        [-0.415, -0.002, 0.064, 0.052],
        [-0.397, -0.002, 0.064, 0.052],
        [-0.383, 0.002, 0.057, 0.048],
        [-0.369, 0.003, 0.064, 0.054],
        [-0.352, -0.003, 0.058, 0.050],
        [-0.341, -0.007, 0.065, 0.053],
        [-0.312, -0.010, 0.062, 0.051],
        [-0.279, -0.013, 0.065, 0.053],
        [-0.241, -0.018, 0.071, 0.061],
        [-0.201, -0.017, 0.076, 0.064],
        [-0.167, -0.018, 0.077, 0.069],
        [-0.141, -0.018, 0.079, 0.070],
        [-0.125, -0.018, 0.077, 0.067],
    ];
    let seam = rumple(
        &mut b,
        LEATHER,
        &shaft,
        side,
        &[
            [-0.405, 0.009, 0.008, 0.012, 0.17],
            [-0.367, 0.008, 0.010, 0.018, -0.57],
            [-0.329, 0.011, 0.010, -0.021, 0.18],
            [-0.302, 0.009, 0.008, -0.017, 0.4],
            [-0.228, 0.015, 0.006, -0.029, 0.11],
        ],
    );
    stitching(&mut b, &seam, WEAR);
    piping(&mut b, WELT, &seam, 0.0026);
    // Crumpled rolled boot lip and its reinforced outside seam.
    let top: Vec<_> = (0..=48)
        .map(|i| {
            let a = TAU * i as f32 / 48.;
            [
                -0.016 + 0.091 * a.cos(),
                -0.120 + 0.009 * (a * 2. + side).cos(),
                0.082 * a.sin(),
            ]
        })
        .collect();
    piping(&mut b, SADDLE, &top, 0.007);
    stitching(&mut b, &top, WEAR);
    // The tongue of the fastening passes through a pair of brass keepers.
    // The strap sits proud of the boot and narrows toward its punched end.
    let tab: Vec<_> = (0..=14)
        .map(|i| {
            let t = i as f32 / 14.;
            let a = 1.15 + t * 1.35;
            let x = -0.016 + 0.088 * a.cos();
            let z = 0.079 * a.sin() * side;
            let y = -0.155 - 0.035 * t;
            let r = 0.012 - 0.005 * t.powi(7);
            ([x, y + r, z], [x, y - r, z])
        })
        .collect();
    strap(&mut b, LEATHER, &tab, WEAR);
    for &(a, c) in &[tab[3], tab[7]] {
        piping(&mut b, BRASS, &[a, c], 0.0026);
    }
    // Turned top of the boot, a doubled ankle strap and two brass pins.
    gather(
        &mut b,
        SADDLE,
        &[
            [-0.176, -0.019, 0.077, 0.068],
            [-0.169, -0.018, 0.084, 0.075],
            [-0.132, -0.016, 0.088, 0.079],
            [-0.120, -0.015, 0.089, 0.080],
            [-0.113, -0.014, 0.082, 0.072],
        ],
        0.8 * side,
        0.026,
    );
    for (y, x, d, w) in [
        (-0.174, -0.017, 0.081, 0.072),
        (-0.391, -0.002, 0.066, 0.055),
    ] {
        fit(
            &mut b,
            WELT,
            &[
                [y - 0.013, x, d - 0.004, w - 0.003],
                [y - 0.010, x, d + 0.003, w + 0.002],
                [y + 0.010, x, d + 0.003, w + 0.002],
                [y + 0.013, x, d - 0.003, w - 0.002],
            ],
        );
        oval(
            &mut b,
            BRASS,
            [x + 0.011, y, side * (w + 0.002)],
            [0.007, 0.007, 0.003],
        );
    }
    b
}

fn shoe(side: f32) -> Batch {
    let mut b = Batch::new();
    // Oval through the heel, squared at the welt, raised and tapered at
    // the toe. The centre of rotation is the ankle, above the heel block.
    let last = |[x, y, z]: P, a: f32| {
        let toe = ((x - 0.135) / 0.088).clamp(0., 1.);
        // Lift the shank between heel and ball. The outer heel and
        // forefoot retain their original contact height.
        let arch = ((x - 0.013) / 0.09).clamp(0., 1.);
        let arch = 0.017 * (std::f32::consts::PI * arch).sin().powi(2);
        let widen = 1. + 0.14 * (x * 13.).sin();
        [
            x,
            y + 0.033 * toe * toe + arch * ((-y - 0.023) / 0.060).clamp(0., 1.),
            z * widen * (1. + 0.29 * a.cos().powi(2)) - 0.006 * side * toe,
        ]
    };
    form(
        &mut b,
        WELT,
        &[
            [-0.093, 0.073, 0.148, 0.055],
            [-0.091, 0.073, 0.151, 0.059],
            [-0.078, 0.073, 0.152, 0.060],
            [-0.073, 0.073, 0.149, 0.059],
        ],
        36,
        last,
    );
    form(
        &mut b,
        WEAR,
        &[
            [-0.077, 0.073, 0.151, 0.060],
            [-0.073, 0.073, 0.153, 0.061],
            [-0.070, 0.073, 0.149, 0.059],
        ],
        36,
        last,
    );
    form(
        &mut b,
        LEATHER,
        &[
            [-0.073, 0.073, 0.149, 0.059],
            [-0.065, 0.073, 0.149, 0.060],
            [-0.048, 0.072, 0.149, 0.059],
            [-0.031, 0.066, 0.141, 0.058],
            [-0.019, 0.050, 0.121, 0.055],
            [-0.009, 0.025, 0.096, 0.053],
            [0.014, 0.001, 0.068, 0.049],
            [0.032, -0.004, 0.058, 0.044],
            [0.053, -0.006, 0.045, 0.041],
        ],
        36,
        last,
    );
    // Block heel and layered counter with a curved upper edge.
    form(
        &mut b,
        LEATHER,
        &[
            [-0.093, -0.031, 0.044, 0.042],
            [-0.089, -0.031, 0.048, 0.046],
            [-0.073, -0.031, 0.048, 0.046],
            [-0.058, -0.030, 0.047, 0.046],
        ],
        36,
        |[x, y, z], a| [x, y, z * (1. + 0.22 * a.cos().powi(2))],
    );
    let counter: Vec<_> = (-10..=10)
        .map(|i| {
            let a = i as f32 * 0.165;
            [
                -0.074 * a.cos(),
                -0.012 - 0.032 * a.sin().powi(2),
                0.054 * a.sin(),
            ]
        })
        .collect();
    piping(&mut b, WELT, &counter, 0.0036);
    stitching(&mut b, &counter, WEAR);
    // Toe-cap welt and crossed thongs over the instep.
    let toe: Vec<_> = (-6..=6)
        .map(|i| {
            let a = i as f32 * 0.227;
            [
                0.148 - 0.012 * a.cos(),
                -0.068 + 0.049 * a.cos(),
                0.056 * a.sin() - 0.002 * side,
            ]
        })
        .collect();
    piping(&mut b, SADDLE, &toe, 0.003);
    for (x, y) in [(0.063, 0.015), (0.080, 0.006), (0.097, -0.003)] {
        for s in [-1., 1.] {
            piping(
                &mut b,
                WELT,
                &[
                    [x, y - 0.025, s * 0.044],
                    [x + 0.009, y, 0.0],
                    [x + 0.016, y - 0.034, -s * 0.041],
                ],
                0.003,
            );
        }
    }
    b
}

fn sleeve(side: f32) -> Batch {
    let mut b = Batch::new();
    let linen = [
        [-ARM - 0.047, -0.004, 0.039, 0.037],
        [-0.325, -0.003, 0.063, 0.056],
        [-0.309, -0.005, 0.074, 0.064],
        [-0.294, -0.006, 0.071, 0.064],
        [-0.274, -0.003, 0.079, 0.067],
        [-0.261, 0.001, 0.065, 0.063],
        [-0.239, 0.003, 0.081, 0.071],
        [-0.224, 0.004, 0.076, 0.069],
        [-0.204, 0.006, 0.081, 0.075],
        [-0.189, 0.002, 0.075, 0.070],
        [-0.152, 0.001, 0.077, 0.074],
        [-0.116, 0.002, 0.079, 0.075],
        [-0.091, -0.003, 0.085, 0.081],
        [-0.064, -0.007, 0.083, 0.080],
        [-0.031, -0.010, 0.088, 0.086],
        [-0.002, -0.006, 0.087, 0.084],
        [0.024, -0.007, 0.082, 0.078],
        [0.048, -0.008, 0.067, 0.064],
        [0.061, -0.008, 0.049, 0.043],
        [0.069, -0.011, 0.023, 0.023],
    ];
    let join = rumple(
        &mut b,
        LINEN,
        &linen,
        side,
        &[
            [-0.301, 0.008, 0.010, -0.014, 0.06],
            [-0.275, 0.011, 0.015, 0.021, 0.40],
            [-0.236, 0.010, 0.015, 0.020, -0.80],
            [-0.204, 0.010, 0.012, -0.027, 0.60],
            [-0.161, 0.013, 0.013, -0.043, 0.23],
            [-0.129, 0.010, 0.011, 0.022, -0.7],
            [-0.078, 0.011, 0.009, 0.034, 0.53],
            [-0.034, 0.010, 0.008, 0.019, -0.50],
        ],
    );
    piping(&mut b, HEM, &join, 0.003);
    stitching(&mut b, &join, EDGE);
    b
}

fn cuff(side: f32) -> Batch {
    let mut b = Batch::new();
    // The muscle belly is largest just down from the elbow. The wrist has
    // flatter sides, a small ulnar ridge and a distinct taper on the inside.
    form(
        &mut b,
        SKIN,
        &[
            [-FOREARM - 0.021, 0.001, 0.024, 0.021],
            [-0.25, 0.002, 0.030, 0.023],
            [-0.232, 0.001, 0.032, 0.024],
            [-0.217, 0.002, 0.030, 0.024],
            [-0.186, 0.002, 0.032, 0.026],
            [-0.142, 0.004, 0.040, 0.034],
            [-0.103, 0.006, 0.048, 0.041],
            [-0.071, 0.005, 0.050, 0.045],
            [-0.044, 0.002, 0.051, 0.045],
            [-0.019, -0.004, 0.046, 0.041],
            [0.022, -0.007, 0.036, 0.034],
        ],
        24,
        |[x, y, z], a| [x, y, z * (1. + 0.034 * (a * 3. + side * y * 7.).sin())],
    );
    gather(
        &mut b,
        HEM,
        &[
            [-0.079, 0.003, 0.050, 0.045],
            [-0.075, 0.003, 0.061, 0.055],
            [-0.068, 0.003, 0.067, 0.059],
            [-0.059, 0.001, 0.062, 0.057],
            [-0.049, 0.001, 0.074, 0.065],
            [-0.023, -0.003, 0.071, 0.066],
            [0.009, -0.005, 0.070, 0.062],
            [0.031, -0.008, 0.055, 0.054],
        ],
        0.4 * side,
        0.045,
    );
    gather(
        &mut b,
        LINEN,
        &[
            [-0.059, 0.002, 0.067, 0.061],
            [-0.052, 0.001, 0.075, 0.069],
            [-0.041, 0.001, 0.072, 0.067],
            [-0.035, 0.001, 0.074, 0.069],
            [-0.021, -0.003, 0.070, 0.064],
        ],
        0.4 * side,
        0.048,
    );
    gather(
        &mut b,
        EDGE,
        &[
            [-0.075, 0.003, 0.062, 0.056],
            [-0.071, 0.003, 0.066, 0.060],
            [-0.068, 0.003, 0.065, 0.059],
        ],
        0.4 * side,
        0.04,
    );
    if side > 0. {
        fit(
            &mut b,
            LEATHER,
            &[
                [-0.230, 0.002, 0.031, 0.026],
                [-0.227, 0.002, 0.035, 0.029],
                [-0.205, 0.002, 0.035, 0.029],
                [-0.202, 0.002, 0.031, 0.026],
            ],
        );
        oval(&mut b, BRASS, [0.001, -0.214, 0.030], [0.005, 0.005, 0.002]);
    }
    b
}

fn palm(side: f32) -> Batch {
    let mut b = Batch::new();
    fit(
        &mut b,
        SKIN,
        &[
            [-0.104, -0.002, 0.027, 0.014],
            [-0.089, 0.001, 0.039, 0.016],
            [-0.065, 0.002, 0.042, 0.018],
            [-0.042, 0.002, 0.038, 0.020],
            [-0.021, 0.001, 0.031, 0.022],
            [0.001, 0.001, 0.029, 0.024],
            [0.012, 0.001, 0.025, 0.020],
        ],
    );
    // Four different lengths and flexion angles. Fingertips curve toward
    // the palm; thumb opposes the index finger from the forward edge.
    for (i, (x, l)) in [
        (0.030, 0.074),
        (0.010, 0.081),
        (-0.010, 0.074),
        (-0.029, 0.056),
    ]
    .into_iter()
    .enumerate()
    {
        let r = 0.0102 - i as f32 * 0.00042;
        let y = if i == 3 { -0.082 } else { -0.088 };
        let curl = side * (0.018 + i as f32 * 0.007);
        let last = [x * 1.10, y - l + 0.36 * curl.abs(), -curl];
        b.tube(
            SKIN.0,
            SKIN.1,
            &[
                ([x, y + 0.012, 0.001], r),
                ([x * 1.10, y - 0.35 * l, 0.002], r * 0.95),
                ([x * 1.12, y - 0.58 * l, -curl * 0.24], r * 0.89),
                ([x * 1.14, y - 0.79 * l, -curl * 0.60], r * 0.78),
                (last, r * 0.54),
            ],
            10,
        );
        oval(&mut b, SKIN, last, [r * 0.57, r * 0.62, r * 0.58]);
        oval(
            &mut b,
            BLUSH,
            [x, y + 0.004, 0.010 * side],
            [r * 0.89, 0.009, 0.006],
        );
    }
    b.tube(
        SKIN.0,
        SKIN.1,
        &[
            ([0.016, -0.024, -side * 0.006], 0.017),
            ([0.036, -0.042, -side * 0.012], 0.016),
            ([0.052, -0.059, -side * 0.023], 0.013),
            ([0.057, -0.078, -side * 0.027], 0.011),
            ([0.052, -0.092, -side * 0.031], 0.007),
        ],
        12,
    );
    b
}
