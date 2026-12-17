//! Valley mass, water-cut bedding planes and the masonry crossing.
use super::*;
use evani_procedural::noise::{fbm3, perlin3, value2};

const LIMESTONE: &[u32] = &[
    0x797267, 0x897e70, 0x867969, 0x756e60, 0x696257, 0x938676, 0x938472,
];
const SHADE: &[u32] = &[0x544e42, 0x60594d, 0x655f59, 0x524f48, 0x47473e];
const WET: &[u32] = &[0x434945, 0x4c5050, 0x474c4e, 0x595c5c, 0x545450, 0x64645f];
const DISTANT: &[u32] = &[0x646564, 0x717271, 0x5d6160, 0x79807c];
const MASONRY: &[u32] = &[0x857f72, 0x8c867c, 0x988d7d, 0x716f64, 0x807d72];

/// A joint-bounded block reduced by bedding, inclined split planes and erosion.
/// Six parameterised faces share their border displacement. Extents are radii.
/// Keeping discontinuous normals across the joint edges preserves hard arrises.
pub(super) fn stone(b: &mut Batch, rng: &mut Rng, pigment: u32, centre: P, half: P, cells: usize) {
    let seed = rng.0;
    let (s, c) = rng.range(-0.29, 0.29).sin_cos();
    let slope = rng.range(-0.214, 0.157);
    let shear = rng.range(-0.183, 0.175);
    let chip = unit([
        rng.range(-1., 1.),
        rng.range(-0.67, 0.67),
        rng.range(-1., 1.),
    ]);
    let clip = rng.range(0.827, 1.10);
    let bevel = rng.range(0.55, 0.79);
    let form = |p: P| {
        let [x, y, z] = p;
        // A flat fractured side is defined by a plane, not by a sinusoidal
        // radius. Lower ledges break into thinner beds than vertical columns.
        let corner = bevel * (x.abs() + 0.84 * y.abs() + z.abs()) * 0.773;
        let cuts = (dot(p, chip) / clip).max(corner).max(1.);
        let q = mul(p, cuts.recip());
        let erosion = if cells > 4 {
            let [u, v, w] = q;
            let bed = [u * 2.7 + 0.17 * v, v * 3.86 + u * 0.247, w * 2.87];
            let fine = perlin3(mul(bed, 3.8), seed ^ 0x99de_f403);
            let broad = fbm3([u * 1.72, v * 1.85, w * 1.63], seed, 3);
            // Narrow solution grooves erode through the smoother ledge top.
            let notch = (1. - (v * 2.9 + u * 0.41 + w * 0.29 + broad).abs() * 5.6).max(0.);
            1. + broad * 0.242 + fine * 0.065 - notch * 0.095
        } else {
            1. + 0.17 * perlin3(q, seed)
        };
        let [u, v, w] = mul(q, erosion);
        let x = (u + v * shear) * half[0];
        let z = w * half[2];
        add(
            centre,
            [
                x * c + z * s,
                v * half[1] + slope * (0.9 * x + 0.32 * z).clamp(-half[1], half[1]),
                z * c - x * s,
            ],
        )
    };
    for (n, u, v) in [(FRONT, EAST, UP), (EAST, UP, FRONT), (UP, FRONT, EAST)] {
        for side in [-1., 1.] {
            patch(b, Mat::Rock, pigment, [cells, cells], false, |i, j| {
                form(add(
                    mul(n, side),
                    add(mul(u, (i * 2. - 1.) * side), mul(v, j * 2. - 1.)),
                ))
            });
        }
    }
    // Parent rock and growth have independent streams; extra fronds cannot
    // change the neighbouring buttress or invalidate the route.
    let mut vegetation = Rng(seed ^ 0xab71_62fe);
    if cells >= 7
        && centre[1] > -3.2
        && centre[2].abs() > 1.02
        && half[0] > 0.24
        && vegetation.unit() < 0.736
    {
        green::colonise(b, &mut vegetation, form, half);
    }
}

fn outcrop(b: &mut Batch, rng: &mut Rng, palette: &[u32], at: P, size: P, detail: usize) {
    let base = rng.pick(palette);
    stone(b, rng, base, at, size, detail);
}

/// The top is an explicit area, not merely the crown of the rocks below it.
/// The upper 12 cm retain both edges even where the gorge undercuts the lip.
fn takeoff(b: &mut Batch, rng: &mut Rng) {
    let seed = rng.0;
    let block = |u: f32, v: f32, t: f32| {
        let d = (1. - t) * 9.06;
        let scallop = (d * 0.617).min(1.);
        let groove = value2(v * 2.6 + d * 0.213, d * 2.18, seed);
        let retreat = 0.323 * (d - 0.355).max(0.) + 0.548 * scallop * groove;
        let side_erosion = (value2(u * 19., d * 2.31, seed ^ 0x5482) - 0.295) * 0.35 * scallop;
        [
            -10.25 + u * (9.03 - retreat),
            -d,
            (0.5 - v) * (3.1 + side_erosion),
        ]
    };
    patch(b, Mat::Rock, 0x756e60, [84, 34], false, |u, v| {
        block(u, v, 1.)
    });
    patch(b, Mat::Rock, 0x544e42, [70, 38], false, |u, t| {
        block(u, 0., t)
    });
    patch(b, Mat::Rock, 0x47473e, [64, 30], false, |u, t| {
        block(1. - u, 1., t)
    });
    patch(b, Mat::Rock, 0x655f59, [41, 80], false, |v, t| {
        block(1., v, t)
    });

    // Inclined strata. Use different break positions on neighbouring beds.
    for (row, y, h, end) in [
        (0, -0.34, 0.325, -1.24),
        (1, -0.849, 0.28, -1.58),
        (2, -1.375, 0.381, -1.737),
        (3, -2.066, 0.463, -2.173),
        (4, -2.915, 0.584, -2.49),
        (5, -4.274, 0.93, -2.699),
        (6, -6.395, 1.54, -3.104),
        (7, -8.163, 1.18, -3.331),
    ] {
        let mut x = end;
        while x > -9.38 {
            let width = if row == 0 && x == end {
                1.36
            } else {
                rng.range(0.466, 1.623)
            };
            let z = rng.range(1.184, 1.399);
            let scale = rng.range(0.78, 1.062);
            let at = [x - width * 0.503, y + rng.range(-0.049, 0.011), z];
            let size = [width * 0.557, h * scale, rng.range(0.405, 0.654)];
            let rock = if row == 0 {
                LIMESTONE
            } else if row < 4 {
                SHADE
            } else {
                WET
            };
            let quality = if row < 3 && x > -5.2 { 21 } else { 8 };
            outcrop(b, rng, rock, at, size, quality);
            x -= width;
        }
        for i in 0..4 {
            let z = i as f32 * 0.782 - 0.995;
            let at = [end - 0.331 - rng.range(0.014, 0.136), y, z];
            let size = [
                rng.range(0.306, 0.476),
                h * rng.range(0.866, 1.02),
                rng.range(0.386, 0.623),
            ];
            outcrop(
                b,
                rng,
                if row == 0 { LIMESTONE } else { SHADE },
                at,
                size,
                11,
            );
        }
    }
    // Smaller sheared fragments interrupt the lip without introducing jump
    // obstacles. Keep the centre of the trail distinct from its broken border.
    for _ in 0..174 {
        let x = rng.range(-6.48, -1.34);
        let z = if rng.unit() < 0.78 {
            rng.range(1.17, 1.578)
        } else {
            rng.range(-1.407, -0.75)
        };
        let d = rng.range(0.023, 0.132) * rng.range(0.34, 1.);
        let at = [x, -0.007, z];
        let scale = rng.range(0.47, 1.14);
        outcrop(b, rng, LIMESTONE, at, [d, d * 0.53, d * scale], 3);
    }
    // Fractured shelves beside the wheel, with a slot behind for the gear.
    for (at, size) in [
        ([-5.585, -0.411, 1.902], [1.995, 0.663, 0.553]),
        ([-4.198, 0.228, 1.526], [0.695, 0.465, 0.456]),
        ([-5.703, 0.734, 1.629], [1.273, 0.884, 0.697]),
        ([-7.323, 2.428, -1.928], [0.866, 2.847, 0.684]),
        ([-6.681, 3.781, -1.899], [0.932, 1.572, 0.996]),
        ([-6.878, 3.169, -3.34], [1.474, 2.124, 0.895]),
        ([-7.793, 1.359, -2.961], [1.834, 3.22, 1.481]),
    ] {
        outcrop(b, rng, LIMESTONE, at, size, 15);
    }
}

fn viaduct(b: &mut Batch, rng: &mut Rng) {
    let z = -18.741;
    let r = 0.982;
    let spacing = 2.408;
    let crown = |x: f32| 6.535 + 0.041 * (x - 5.);
    for span in -1..=1 {
        let x = 6.112 + span as f32 * spacing;
        let spring = 4.492 + 0.041 * (x - 5.);
        let ring = |a: f32, t: f32, z: f32| [x + t * a.cos(), spring + t * a.sin(), z];
        let n = 19;
        for i in 0..n {
            let a = PI * i as f32 / n as f32;
            let h = PI * (i + 1) as f32 / n as f32;
            let e = if i == n / 2 {
                0.061
            } else {
                rng.range(-0.013, 0.018)
            };
            let col = rng.pick(MASONRY);
            let face = z + 0.052 + e;
            let inner = ring(a, r, face);
            let outer = ring(a, r + 0.184 + e, face);
            let inner2 = ring(h, r, face);
            let outer2 = ring(h, r + 0.184 + e, face);
            b.quad(Mat::Rock, col, inner, outer, outer2, inner2);
            b.quad(
                Mat::Rock,
                0x544e42,
                inner,
                inner2,
                ring(h, r, z - 1.09),
                ring(a, r, z - 1.09),
            );
            let base0 = ring(a, r, z - 1.09);
            let base1 = ring(h, r, z - 1.09);
            let top = |p: P| [p[0], crown(p[0]), p[2]];
            let back0 = [inner[0], inner[1], z];
            let back1 = [inner2[0], inner2[1], z];
            b.quad(Mat::Rock, 0x807d72, back1, back0, top(back0), top(back1));
            b.quad(Mat::Rock, 0x716f64, base0, base1, top(base1), top(base0));
            b.quad(
                Mat::Rock,
                col,
                outer2,
                outer,
                [outer[0], outer[1], z],
                [outer2[0], outer2[1], z],
            );
        }
    }
    for i in 0..4 {
        let x = 6.112 + (i as f32 - 1.5) * spacing;
        let y = crown(x);
        let half = spacing * 0.5 - r + 0.009;
        b.block(
            Mat::Rock,
            0x716f64,
            [x, (y - 0.2) * 0.5, z - 0.53],
            [2. * half, y + 0.2, 1.067],
            0.,
        );
        for row in 0_i32..14 {
            let width = 0.537 + (0.055 * (9 - row).max(0) as f32);
            let c = rng.pick(MASONRY);
            b.block(
                Mat::Rock,
                c,
                [x, 0.255 + row as f32 * 0.322, z - 0.502],
                [width, 0.319, 1.249],
                0.,
            );
        }
        b.block(
            Mat::Rock,
            0x716f64,
            [x, 4.608, z - 0.46],
            [0.651, 0.142, 1.412],
            0.011,
        );
        b.block(
            Mat::Rock,
            0x857f72,
            [x, y + 0.065, z - 0.479],
            [0.418, 0.52, 1.319],
            0.012,
        );
        b.block(
            Mat::Rock,
            0x988d7d,
            [x, y + 0.341, z - 0.479],
            [0.487, 0.081, 1.381],
            0.009,
        );
    }
    for row in 0..24 {
        let x = 2.43 + row as f32 * 0.301;
        let c = rng.pick(MASONRY);
        b.block(
            Mat::Rock,
            c,
            [x, crown(x) - 0.025, z - 0.533],
            [0.304, 0.132, 1.302],
            0.,
        );
        for side in [-0.96, -0.062] {
            let h = rng.range(0.121, 0.173);
            b.block(
                Mat::Rock,
                c,
                [x, crown(x) + h * 0.5 + 0.025, z + side],
                [0.295, h, 0.183],
                0.,
            );
        }
    }
}

/// Undercut ledges behind the falls. The rims join the upper rock mass with
/// a dark vertical bed and a broken cap. Small ribs divide the wet channels.
fn spillway(b: &mut Batch, rng: &mut Rng, centre: P, half: f32, depth: f32, height: f32) {
    let seed = rng.0;
    let [x, y, z] = centre;
    let edge = |u: f32, v: f32| {
        let q = u * 2. - 1.;
        let relief = fbm3([q * 3.13, v * 2.39, q * 2.765], seed, 3);
        let joint = (1. - (8.7 * q + v + relief * 0.47).sin().abs() * 4.).max(0.);
        let corner = depth * (q.abs().powi(5) * 0.81 + v * 0.232);
        [
            x + (q + 0.076 * relief * v) * half,
            y - v * height + 0.066 * relief + 0.048 * (7. * q).sin() - 0.095 * q.powi(4),
            z + 0.172 * relief - 0.108 * joint - corner,
        ]
    };
    let col = rng.pick(WET);
    patch(b, Mat::Rock, col, [48, 31], false, |u, v| edge(u, 1. - v));
    patch(b, Mat::Rock, 0x64645f, [48, 11], false, |u, v| {
        let p = edge(u, 0.);
        let erosion = fbm3([u * 9., v * 3., 0.614], seed, 3);
        add(
            p,
            [
                0.,
                v * (0.045 + 0.128 * erosion),
                -depth * v * (1. - 0.682 * (u * 2. - 1.).powi(4)),
            ],
        )
    });
    for i in 0..11 {
        let u = (i as f32 + 0.35) / 11.;
        let v = rng.range(0.048, 0.228);
        let p = edge(u, v);
        let size = [
            half * rng.range(0.084, 0.221),
            height * rng.range(0.049, 0.179).min(v * 0.83),
            rng.range(0.114, 0.334),
        ];
        outcrop(b, rng, WET, p, size, 8);
    }
}

fn spillways(b: &mut Batch, rng: &mut Rng) {
    for (p, w, d, h) in [
        ([4.883, 3.376, -13.283], 2.119, 1.951, 4.669),
        ([3.478, 1.367, -12.493], 0.813, 1.446, 3.93),
        ([4.823, 0.313, -12.315], 1.143, 1.81, 3.689),
        ([1.213, -3.123, -9.426], 1.739, 1.736, 5.951),
        ([0.076, -4.462, -8.591], 0.676, 1.586, 3.861),
        ([1.818, -5.431, -8.43], 0.695, 1.924, 3.85),
        ([-4.659, 1.331, -5.603], 0.694, 1.572, 3.624),
        ([-5.19, 5.699, -6.304], 0.704, 1.832, 4.099),
    ] {
        spillway(b, rng, p, w, d, h);
    }
    for (p, half) in [
        ([4.085, 2.756, -13.042], [0.266, 0.867, 0.419]),
        ([4.018, 1.009, -12.476], [0.249, 0.724, 0.421]),
        ([4.814, 0.126, -12.278], [0.146, 0.649, 0.298]),
        ([5.911, 1.378, -12.68], [0.257, 1.172, 0.457]),
        ([5.696, -0.84, -11.863], [0.389, 1.256, 0.685]),
        ([0.576, -3.862, -11.977], [1.395, 1.548, 1.481]),
        ([-0.119, -3.791, -10.511], [0.935, 1.419, 1.021]),
        ([-0.287, -3.341, -9.556], [0.588, 0.699, 0.715]),
        ([1.895, -2.945, -11.178], [0.405, 0.413, 0.373]),
        ([3.251, -3.44, -9.625], [0.713, 0.849, 0.763]),
        ([2.687, -3.174, -9.861], [0.378, 0.416, 0.587]),
        ([0.696, -3.462, -9.364], [0.126, 0.534, 0.246]),
        ([1.878, -3.787, -9.062], [0.203, 0.951, 0.435]),
        ([2.348, -4.625, -8.752], [0.378, 1.457, 0.589]),
        ([1.732, -3.671, -8.638], [0.134, 0.427, 0.25]),
    ] {
        outcrop(b, rng, WET, p, half, 11);
    }
}

fn walls(b: &mut Batch, rng: &mut Rng) {
    // Tall broken limestone spur on the left. The cleft opens into a second,
    // bluer reach of the valley behind the player's trajectory.
    for (at, half) in [
        ([-7.212, 0.132, -17.78], [3.776, 9.811, 3.519]),
        ([-4.628, 0.524, -18.518], [3.675, 10.453, 2.184]),
        ([-1.225, -1.259, -19.896], [3.216, 11.632, 2.954]),
        ([0.746, 2.118, -20.622], [2.378, 8.491, 2.393]),
        ([2.064, -1.256, -21.678], [2.105, 6.32, 1.441]),
        ([5.545, -2.69, -22.110], [4.974, 6.051, 1.383]),
        ([9.193, 0.745, -20.942], [1.506, 7.877, 2.002]),
    ] {
        outcrop(b, rng, DISTANT, at, half, 13);
    }
    for (at, half) in [
        ([-8.093, 0.138, -12.131], [2.97, 10.417, 3.839]),
        ([-6.634, 2.474, -11.609], [2.148, 7.161, 2.197]),
        ([-4.441, 1.836, -14.285], [2.064, 7.639, 2.687]),
        ([-3.208, 3.173, -16.543], [1.883, 6.193, 1.939]),
        ([-1.245, 4.474, -16.893], [1.841, 5.725, 1.524]),
        ([-6.821, 0.632, -8.583], [2.567, 8.993, 2.135]),
        ([-5.136, -0.837, -7.631], [1.902, 6.663, 1.252]),
        ([-7.293, 2.737, -5.985], [1.918, 4.858, 1.317]),
        ([9.213, -1.288, -13.751], [1.309, 9.934, 4.262]),
        ([8.248, -1.396, -8.634], [1.647, 7.965, 2.859]),
        ([7.332, -2.367, -4.816], [2.255, 6.106, 1.944]),
        ([7.695, 3.358, -4.129], [1.937, 3.979, 1.186]),
        ([5.821, -1.864, -4.411], [1.226, 5.078, 1.881]),
        ([5.712, -5.836, -0.329], [2.345, 4.472, 2.445]),
    ] {
        outcrop(b, rng, WET, at, half, 15);
        for _ in 0..6 {
            let at = [
                at[0] + rng.range(-0.74, 0.72) * half[0],
                at[1] + rng.range(-0.73, 0.79) * half[1],
                at[2] + half[2] * rng.range(0.736, 1.089),
            ];
            let size = [
                rng.range(0.413, 1.169),
                rng.range(0.869, 2.931),
                rng.range(0.243, 0.813),
            ];
            outcrop(
                b,
                rng,
                if at[1] > 3.788 { LIMESTONE } else { WET },
                at,
                size,
                7,
            );
        }
    }

    // These are the rocky spillways. Their discontinuous front edges reveal
    // different lengths of runnel and leave little islands between the falls.
    for (at, half) in [
        ([4.526, -1.571, -16.136], [4.153, 4.617, 2.267]),
        ([2.223, -1.993, -14.357], [1.116, 5.441, 1.494]),
        ([4.291, -1.864, -14.612], [0.801, 5.138, 1.157]),
        ([5.988, -1.612, -14.215], [1.514, 4.818, 1.331]),
        ([5.726, -5.48, -12.513], [2.248, 4.523, 2.178]),
        ([1.666, -7.471, -11.918], [3.004, 3.56, 2.592]),
        ([3.828, -6.407, -9.376], [1.943, 3.024, 2.183]),
        ([4.148, -5.577, -6.933], [1.515, 3.096, 2.013]),
        ([4.843, -2.989, -5.137], [0.948, 4.87, 1.714]),
        ([5.028, 1.481, -5.165], [0.933, 1.070, 0.995]),
        ([-3.294, -5.953, -8.379], [2.457, 3.921, 2.307]),
        ([-2.978, -5.405, -6.215], [1.879, 3.67, 1.313]),
        ([-5.108, -4.843, -4.255], [1.619, 5.296, 1.481]),
    ] {
        outcrop(b, rng, WET, at, half, 15);
    }
    for i in 0..3 {
        for j in 0..23 {
            let k = j as f32 / 22.;
            let p = match i {
                0 => [1.711 + k * 5.856, 3.219, -13.627],
                1 => {
                    let x = -1.888 + k * 6.665;
                    let level = if (0.03..2.73).contains(&x) {
                        -3.691
                    } else {
                        -3.178
                    };
                    [x, level, -9.768]
                }
                _ => [-4.991 + k * 2.997, -2.401, -4.952],
            };
            let at = add(
                p,
                [
                    rng.range(-0.136, 0.093),
                    rng.range(-0.256, 0.11),
                    rng.range(-0.272, 0.204),
                ],
            );
            let half = [
                rng.range(0.239, 0.592),
                rng.range(0.174, 0.458),
                rng.range(0.258, 0.535),
            ];
            outcrop(b, rng, WET, at, half, 6);
        }
    }
    // Downstream cut and the footing under the right walkway. Keep all of
    // the downstream canyon below the play camera and its offset views.
    for side in [-1., 1.] {
        for i in 0..7 {
            let z = 1.942 + i as f32 * 1.902;
            let x = (5.815 + rng.range(-0.638, 0.493)) * side;
            let h = rng.range(2.94, 3.921);
            outcrop(b, rng, WET, [x, -6.646, z], [3.112, h, 1.951], 7);
        }
    }
    for x in [3.537, 5.189, 6.842] {
        for z in [1.435, 0.018, -1.437] {
            outcrop(b, rng, WET, [x, -8.281, z], [0.942, 1.73, 1.289], 7);
        }
    }
}

pub(super) fn gorge(b: &mut Batch, rng: &mut Rng) {
    takeoff(b, rng);
    viaduct(b, rng);
    walls(b, rng);
    spillways(b, &mut Rng(rng.0 ^ 0x3692_442f));
}
