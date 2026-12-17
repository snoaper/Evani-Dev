//! The waistcoat moves with the rib cage while the belt, bag and trouser
//! seat follow the pelvis. Straps are cut on the surface of the garment.
use super::{tailor::*, *};

const VEST: Dye = (Mat::Cloth, 0x514132);
const PANEL: Dye = (Mat::Cloth, 0x503b2e);
const SATCHEL: Dye = (Mat::Cloth, 0x583a26);
const CUT: &[Section] = &[
    [0.074, -0.006, 0.128, 0.169],
    [0.084, -0.006, 0.133, 0.172],
    [0.115, -0.004, 0.126, 0.159],
    [0.142, -0.003, 0.115, 0.152],
    [0.163, -0.003, 0.112, 0.147],
    [0.182, -0.006, 0.118, 0.151],
    [0.193, -0.009, 0.122, 0.152],
    [0.203, -0.007, 0.115, 0.149],
    [0.228, -0.008, 0.119, 0.149],
    [0.255, -0.012, 0.113, 0.148],
    [0.305, -0.011, 0.119, 0.153],
    [0.365, -0.006, 0.129, 0.166],
    [0.402, -0.003, 0.136, 0.172],
    [0.437, -0.006, 0.135, 0.178],
    [0.470, -0.014, 0.125, 0.186],
    [0.498, -0.018, 0.114, 0.191],
    [0.514, -0.018, 0.103, 0.188],
    [0.531, -0.015, 0.094, 0.170],
    [0.548, -0.012, 0.080, 0.133],
    [0.559, -0.008, 0.065, 0.093],
    [0.564, -0.006, 0.052, 0.065],
];

fn vest_warp([x, y, z]: P, a: f32) -> P {
    let tension = tuck(
        y,
        a,
        &[
            [0.166, 0.012, 0.014, 0.028, -0.6],
            [0.221, 0.016, 0.013, -0.035, 0.85],
            [0.272, 0.013, 0.012, -0.039, 0.02],
            [0.378, 0.017, 0.007, 0.061, -0.12],
            [0.447, 0.013, 0.009, -0.028, 0.45],
        ],
    );
    let drag = tension * 6.5 + 0.013 * (6. * a + y * 16.).sin() + 0.012 * (4. * a - y * 19.).cos();
    let tails = (0.15 - y).max(0.) * a.cos().min(0.);
    [
        x * (1. + drag) + tails * 0.40,
        y + 0.006 * (2. * a - y * 15.).sin() + tails * 0.43,
        z * (1. + drag),
    ]
}

fn cut(i: usize, a: f32, ease: f32) -> P {
    let [y, x, d, w] = CUT[i];
    let (s, c) = a.sin_cos();
    vest_warp([x + (d + ease) * c, y, (w + ease) * s], a)
}

pub(super) fn torso() -> Batch {
    let mut b = Batch::new();
    form(&mut b, VEST, &subdivide(CUT), 80, vest_warp);
    // Hand-felled back seam, slits at the flared hem and an inset yoke.
    let back: Vec<_> = (0..CUT.len()).map(|i| cut(i, TAU * 0.5, 0.001)).collect();
    piping(&mut b, PANEL, &back, 0.0037);
    let hem: Vec<_> = (0..=48)
        .map(|k| cut(1, TAU * k as f32 / 48., 0.001))
        .collect();
    piping(&mut b, WEAR, &hem, 0.0034);
    for side in [-1., 1.] {
        let join: Vec<_> = (1..18)
            .map(|i| cut(i, (1.89 + 0.065 * (i as f32 * 0.41).cos()) * side, 0.001))
            .collect();
        piping(&mut b, PANEL, &join, 0.003);
        let yoke: Vec<_> = (0..=9)
            .map(|k| cut(14, side * ((TAU * 0.5) - 0.129 * k as f32), 0.002))
            .collect();
        piping(&mut b, PANEL, &yoke, 0.0037);
        // Fitted armhole facing. A tailored shoulder rim stays in place
        // while the gathered sleeve turns through the hole.
        let mut rim = vec![];
        for (i, angle) in [
            (12, 1.58),
            (13, 1.23),
            (14, 1.06),
            (16, 1.02),
            (17, 1.21),
            (18, 1.56),
            (17, 1.99),
            (16, 2.14),
            (14, 2.10),
            (13, 1.92),
            (12, 1.58),
        ] {
            rim.push(cut(i, angle * side, 0.003));
        }
        piping(&mut b, PANEL, &rim, 0.006);
    }
    // A linen shirt visible inside the open front and folded collar.
    let bib: Vec<_> = (11..=20)
        .map(|i| {
            let a = 0.032 + (i - 11) as f32 * 0.091;
            (cut(i, a, 0.004), cut(i, -a, 0.004))
        })
        .collect();
    strap(&mut b, LINEN, &bib, PANEL);
    for i in [3, 6, 9, 10, 11] {
        oval(&mut b, BRASS, cut(i, 0.052, 0.004), [0.005, 0.008, 0.008]);
    }
    fit(
        &mut b,
        SKIN,
        &[
            [0.515, -0.004, 0.066, 0.059],
            [0.541, 0.000, 0.068, 0.060],
            [0.585, 0.016, 0.063, 0.055],
            [0.621, 0.022, 0.059, 0.054],
            [0.660, 0.034, 0.064, 0.055],
        ],
    );
    form(
        &mut b,
        HEM,
        &[
            [0.533, 0.004, 0.094, 0.090],
            [0.554, 0.003, 0.088, 0.081],
            [0.588, 0.009, 0.083, 0.074],
            [0.599, 0.013, 0.077, 0.068],
        ],
        36,
        |[x, y, z], a| [x, y - 0.032 * a.cos(), z],
    );
    form(
        &mut b,
        LINEN,
        &[
            [0.546, 0.005, 0.090, 0.086],
            [0.552, 0.004, 0.095, 0.089],
            [0.569, 0.007, 0.091, 0.087],
            [0.578, 0.009, 0.085, 0.080],
        ],
        36,
        |[x, y, z], a| [x, y - 0.037 * a.cos() + 0.003 * (4. * a).cos(), z],
    );
    // Cross-body baldric with a finished edge. The return passes over
    // the shoulder and runs to the opposite side of the front belt.
    let mut leather = vec![];
    for (i, section) in CUT.iter().enumerate().take(18).skip(1) {
        let t = (section[0] - 0.084) / 0.464;
        let a = 3.55 - 1.42 * t;
        let w = 0.030 / section[3];
        leather.push((cut(i, a + w, 0.007), cut(i, a - w, 0.007)));
    }
    leather.extend([
        ([-0.061, 0.554, 0.096], [-0.059, 0.545, 0.149]),
        ([-0.025, 0.557, 0.087], [-0.031, 0.551, 0.142]),
        ([0.019, 0.556, 0.085], [0.015, 0.548, 0.139]),
    ]);
    for (i, section) in CUT.iter().enumerate().take(19).skip(2).rev() {
        let t = (section[0] - 0.115) / 0.433;
        let a = -0.58 + 1.52 * t;
        let w = 0.029 / section[3];
        leather.push((cut(i, a - w, 0.009), cut(i, a + w, 0.009)));
    }
    strap(&mut b, LEATHER, &leather, WELT);
    for i in [8, 12, 16, 24, 27] {
        let (a, c) = leather[i];
        oval(&mut b, BRASS, lerp(a, c, 0.48), [0.005, 0.006, 0.006]);
    }
    // Warm worn line just inside one edge of the shoulder strap.
    let crease: Vec<_> = leather.iter().map(|&(a, c)| lerp(a, c, 0.13)).collect();
    piping(&mut b, WEAR, &crease, 0.0018);
    stitching(&mut b, &crease, HEM);
    b
}

pub(super) fn pelvis() -> Batch {
    let mut b = Batch::new();
    gather(
        &mut b,
        WOOL,
        &[
            [-0.073, -0.018, 0.060, 0.103],
            [-0.056, -0.014, 0.089, 0.133],
            [-0.020, -0.020, 0.114, 0.154],
            [0.021, -0.021, 0.124, 0.163],
            [0.059, -0.014, 0.123, 0.163],
            [0.103, -0.012, 0.116, 0.153],
            [0.135, -0.009, 0.104, 0.147],
            [0.177, -0.007, 0.100, 0.134],
        ],
        1.,
        0.017,
    );
    let droop = |[x, y, z]: P, a: f32| [x, y - 0.014 * a.cos() - 0.009 * a.sin(), z];
    form(
        &mut b,
        LEATHER,
        &[
            [0.065, -0.010, 0.136, 0.165],
            [0.070, -0.009, 0.143, 0.175],
            [0.119, -0.009, 0.143, 0.175],
            [0.123, -0.008, 0.134, 0.164],
        ],
        40,
        droop,
    );
    for y in [0.071, 0.114] {
        form(
            &mut b,
            WELT,
            &[
                [y - 0.004, -0.009, 0.142, 0.174],
                [y, -0.009, 0.145, 0.178],
                [y + 0.004, -0.009, 0.142, 0.174],
            ],
            40,
            droop,
        );
    }
    for a in [-2.87_f32, -1.85, -0.83, 0.64, 1.38, 1.95, 2.68] {
        let (s, c) = a.sin_cos();
        let loc = droop([-0.009 + 0.145 * c, 0.093, 0.178 * s], a);
        b.block_yaw(SADDLE.0, SADDLE.1, loc, [0.012, 0.067, 0.024], 0.004, -a);
        oval(
            &mut b,
            BRASS,
            add(loc, [0.006 * c, 0.017, 0.007 * s]),
            [0.005, 0.005, 0.005],
        );
    }
    // A stitched belt hanger spreads the loaded bag across two points.
    for x in [-0.024, 0.012] {
        b.tube(
            LEATHER.0,
            LEATHER.1,
            &[
                ([-0.084 + x, 0.108, 0.103], 0.013),
                ([-0.089 + x, 0.098, 0.130], 0.016),
                ([-0.113 + x, 0.093, 0.155], 0.014),
                ([-0.118 + x, 0.079, 0.161], 0.011),
            ],
            10,
        );
    }
    let buckle = [
        [0.136, 0.050, -0.043],
        [0.139, 0.050, 0.043],
        [0.138, 0.108, 0.043],
        [0.136, 0.108, -0.043],
        [0.136, 0.050, -0.043],
    ];
    piping(&mut b, BRASS, &buckle, 0.005);
    piping(
        &mut b,
        BRASS,
        &[[0.142, 0.079, -0.04], [0.145, 0.080, 0.011]],
        0.003,
    );
    b
}

pub(super) fn bag() -> Batch {
    let mut b = Batch::new();
    // Two loops rise back into the waist belt. The bag hangs from the
    // same local pivot as these loops, with its weight outside the thigh.
    for x in [-0.050, 0.024] {
        b.tube(
            LEATHER.0,
            LEATHER.1,
            &[
                ([x * 0.48, 0.016, -0.009], 0.012),
                ([x * 0.68, -0.016, 0.006], 0.014),
                ([x, -0.056, 0.023], 0.013),
                ([x, -0.096, 0.037], 0.014),
            ],
            10,
        );
        let ring: Vec<_> = (0..=12)
            .map(|i| {
                let (s, c) = (TAU * i as f32 / 12.).sin_cos();
                [x + 0.015 * c, -0.065 + 0.017 * s, 0.036]
            })
            .collect();
        piping(&mut b, BRASS, &ring, 0.0035);
    }
    let leather = |[x, y, z]: P, a: f32| {
        let w = 0.019 * (5. * a + 9. * y).sin();
        [
            x * (1. + w) - 0.036,
            y + 0.005 * a.cos(),
            z * (1. + 0.42 * a.cos().powi(2)) + 0.056,
        ]
    };
    form(
        &mut b,
        SATCHEL,
        &[
            [-0.239, 0.000, 0.066, 0.032],
            [-0.231, 0.000, 0.092, 0.044],
            [-0.208, 0.000, 0.108, 0.052],
            [-0.166, 0.002, 0.112, 0.054],
            [-0.122, 0.001, 0.109, 0.046],
            [-0.095, 0.001, 0.103, 0.044],
            [-0.082, 0.002, 0.094, 0.037],
            [-0.074, 0.003, 0.081, 0.026],
        ],
        36,
        leather,
    );
    form(
        &mut b,
        SADDLE,
        &[
            [-0.164, 0.000, 0.105, 0.050],
            [-0.159, 0.001, 0.115, 0.059],
            [-0.116, 0.000, 0.115, 0.054],
            [-0.086, 0.000, 0.110, 0.050],
            [-0.070, 0.000, 0.097, 0.038],
            [-0.065, 0.000, 0.072, 0.020],
        ],
        36,
        |p, a| {
            let [x, y, z] = leather(p, a);
            [x, y + 0.027 * a.cos().powi(2) * (-p[1] - 0.065) / 0.099, z]
        },
    );
    let edge: Vec<_> = (0..=24)
        .map(|i| {
            let a = TAU * i as f32 / 24.;
            let [x, y, z] = leather([0.115 * a.cos(), -0.159, 0.059 * a.sin()], a);
            [x, y + 0.026 * a.cos().powi(2), z]
        })
        .collect();
    piping(&mut b, WELT, &edge, 0.004);
    let tab: Vec<_> = [
        (-0.071, 0.083),
        (-0.093, 0.108),
        (-0.136, 0.116),
        (-0.176, 0.114),
        (-0.202, 0.110),
    ]
    .iter()
    .map(|&(y, z)| ([-0.027, y, z], [-0.055, y, z]))
    .collect();
    strap(&mut b, LEATHER, &tab, WEAR);
    oval(
        &mut b,
        BRASS,
        [-0.041, -0.174, 0.118],
        [0.012, 0.011, 0.005],
    );
    stitching(&mut b, &edge, WEAR);
    // Folded gussets and inset grooves outline the full grain leather.
    for sign in [-1., 1.] {
        let contour: Vec<_> = (0..=18)
            .map(|i| {
                let a = sign * (0.095 + 2.95 * i as f32 / 18.);
                leather(
                    [
                        0.104 * a.cos(),
                        -0.211 + 0.022 * a.cos().powi(2),
                        0.053 * a.sin(),
                    ],
                    a,
                )
            })
            .collect();
        piping(&mut b, WELT, &contour, 0.0028);
        stitching(&mut b, &contour, WEAR);
    }
    b
}

pub(super) fn cinch() -> Batch {
    let mut b = Batch::new();
    // Hinge in the back gusset. Both free edges and the punched end move
    // with the strap independently of the stiff body of the bag.
    let edges: Vec<_> = (0..=22)
        .map(|i| {
            let t = i as f32 / 22.;
            let y = 0.013 * (t * TAU).sin() - 0.032 * t * t;
            let z = 0.014 * (t * 3.).sin();
            let r = 0.015 - 0.009 * t.powi(9);
            ([-0.227 * t, y + r, z], [-0.227 * t, y - r, z + 0.005])
        })
        .collect();
    strap(&mut b, LEATHER, &edges, WELT);
    let seam: Vec<_> = edges.iter().map(|&(a, b)| lerp(a, b, 0.12)).collect();
    stitching(&mut b, &seam, WEAR);
    for &(a, c) in &edges[16..20] {
        oval(
            &mut b,
            WELT,
            add(lerp(a, c, 0.5), [0., 0., 0.002]),
            [0.002, 0.002, 0.001],
        );
    }
    b
}

pub(super) fn skirts() -> Batch {
    let mut b = Batch::new();
    // The joined back panels of the vest flare from a sewn waist seam.
    // Thin pleats fan out toward the two corners of the split hem.
    let pattern = [
        [-0.116, -0.024, 0.012, 0.124],
        [-0.108, -0.023, 0.014, 0.131],
        [-0.080, -0.016, 0.016, 0.133],
        [-0.047, -0.009, 0.019, 0.132],
        [-0.018, -0.003, 0.022, 0.121],
        [0.007, 0.003, 0.022, 0.107],
        [0.018, 0.006, 0.014, 0.095],
    ];
    let fold = |[x, y, z]: P, _a: f32| {
        let drape = (-y / 0.115).clamp(0., 1.);
        let corner = (z / 0.127).powi(2);
        [
            x + 0.062 * corner + 0.009 * (57. * z + 5. * y).sin() * drape,
            y + drape
                * (0.042 * corner + 0.019 * (-(z / 0.020).powi(2)).exp() + 0.004 * (z * 92.).cos()),
            z,
        ]
    };
    form(&mut b, VEST, &subdivide(&pattern), 64, fold);
    let seam: Vec<_> = (0..=32)
        .map(|i| {
            let a = TAU * (0.25 + i as f32 / 64.);
            fold([-0.023 + 0.015 * a.cos(), -0.109, 0.131 * a.sin()], a)
        })
        .collect();
    piping(&mut b, PANEL, &seam, 0.003);
    stitching(&mut b, &seam, WEAR);
    b
}
