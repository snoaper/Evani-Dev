//! A profile-led head, built around the neck socket. The hairline climbs
//! from the nape to the temples and individual locks sweep back from it.
use super::{tailor::*, *};

const HAIR: Dye = (Mat::Cloth, 0x231b17);
const ROOT: Dye = (Mat::Cloth, 0x1d1614);
const LOCK: Dye = (Mat::Cloth, 0x33231b);
const TIP: Dye = (Mat::Cloth, 0x553727);
const SHADOW: Dye = (Mat::Skin, 0x653f2d);
const BEARD: Dye = (Mat::Skin, 0x573e2f);
const LIP: Dye = (Mat::Skin, 0x925344);

pub(super) fn head(seed: u32) -> Batch {
    let mut b = Batch::new();
    // The upper neck turns with the head. Its lower edge sits inside
    // the collar socket even when the neck cranes forward in the jump.
    fit(
        &mut b,
        SKIN,
        &[
            [-0.057, -0.041, 0.051, 0.041],
            [-0.016, -0.029, 0.056, 0.050],
            [0.016, -0.018, 0.059, 0.054],
            [0.046, -0.013, 0.064, 0.057],
            [0.075, -0.010, 0.061, 0.053],
        ],
    );
    form(
        &mut b,
        SKIN,
        &[
            [0.009, 0.069, 0.019, 0.023],
            [0.014, 0.064, 0.034, 0.031],
            [0.021, 0.049, 0.053, 0.042],
            [0.030, 0.038, 0.068, 0.054],
            [0.043, 0.027, 0.080, 0.061],
            [0.055, 0.019, 0.090, 0.065],
            [0.070, 0.012, 0.095, 0.068],
            [0.082, 0.009, 0.097, 0.070],
            [0.098, 0.007, 0.100, 0.074],
            [0.109, 0.007, 0.098, 0.075],
            [0.119, 0.006, 0.094, 0.074],
            [0.129, 0.006, 0.097, 0.074],
            [0.139, 0.006, 0.101, 0.076],
            [0.151, 0.005, 0.099, 0.077],
            [0.166, 0.005, 0.096, 0.078],
            [0.183, 0.003, 0.088, 0.074],
            [0.200, 0.000, 0.072, 0.062],
            [0.212, -0.002, 0.049, 0.043],
            [0.218, -0.006, 0.025, 0.023],
        ],
        48,
        |[x, y, z], a| {
            let hollow = ((y - 0.118) * 145.).powi(2);
            let cheek = ((y - 0.091) * 82.).powi(2);
            let eye = ((z.abs() - 0.032) * 54.).powi(2);
            let front = a.cos().max(0.);
            [
                x + front * (0.005 / (1. + cheek) - 0.009 / (1. + hollow + eye)),
                y,
                z * (1. + 0.054 / (1. + cheek)),
            ]
        },
    );
    // Aquiline bridge, tip and alar wings.
    fit(
        &mut b,
        SKIN,
        &[
            [0.076, 0.107, 0.005, 0.006],
            [0.080, 0.113, 0.011, 0.013],
            [0.084, 0.113, 0.015, 0.014],
            [0.090, 0.113, 0.015, 0.013],
            [0.095, 0.115, 0.014, 0.011],
            [0.110, 0.109, 0.011, 0.009],
            [0.130, 0.102, 0.008, 0.010],
            [0.139, 0.099, 0.006, 0.012],
        ],
    );
    for side in [-1., 1.] {
        oval(
            &mut b,
            BLUSH,
            [0.112, 0.083, 0.012 * side],
            [0.011, 0.006, 0.008],
        );
        oval(
            &mut b,
            SHADOW,
            [0.116, 0.079, 0.011 * side],
            [0.005, 0.002, 0.003],
        );
        let s = |z: f32| side * z;
        // Ears are hollowed with a second ridge and a darker concha.
        oval(
            &mut b,
            SKIN,
            [-0.008, 0.099, s(0.075)],
            [0.018, 0.031, 0.011],
        );
        oval(
            &mut b,
            BLUSH,
            [-0.006, 0.099, s(0.084)],
            [0.011, 0.021, 0.005],
        );
        piping(
            &mut b,
            SKIN,
            &[
                [0.004, 0.112, s(0.085)],
                [-0.003, 0.124, s(0.084)],
                [-0.018, 0.120, s(0.083)],
                [-0.022, 0.107, s(0.083)],
                [-0.016, 0.088, s(0.083)],
                [-0.009, 0.080, s(0.082)],
            ],
            0.0032,
        );
        // Keep the eye recessed behind the brow and shaded upper lid.
        oval(
            &mut b,
            (Mat::Skin, 0xbfa48b),
            [0.090, 0.117, s(0.031)],
            [0.005, 0.0046, 0.014],
        );
        oval(
            &mut b,
            ROOT,
            [0.094, 0.117, s(0.028)],
            [0.0024, 0.004, 0.0048],
        );
        piping(
            &mut b,
            SHADOW,
            &[
                [0.098, 0.118, s(0.015)],
                [0.095, 0.121, s(0.029)],
                [0.088, 0.120, s(0.043)],
                [0.083, 0.116, s(0.048)],
            ],
            0.0017,
        );
        b.tube(
            HAIR.0,
            HAIR.1,
            &[
                ([0.106, 0.133, s(0.010)], 0.002),
                ([0.103, 0.134, s(0.022)], 0.0046),
                ([0.096, 0.137, s(0.035)], 0.004),
                ([0.086, 0.137, s(0.050)], 0.003),
                ([0.079, 0.133, s(0.056)], 0.001),
            ],
            8,
        );
        // Fold of the lower lid and a broken plane below the cheekbone.
        piping(
            &mut b,
            BLUSH,
            &[
                [0.096, 0.113, s(0.019)],
                [0.092, 0.110, s(0.032)],
                [0.087, 0.112, s(0.042)],
                [0.084, 0.115, s(0.047)],
            ],
            0.0014,
        );
        oval(
            &mut b,
            SKIN,
            [0.094, 0.118, s(0.027)],
            [0.0013, 0.0011, 0.0011],
        );
        // Short beard follows the jaw from sideburn to chin.
        b.tube(
            BEARD.0,
            BEARD.1,
            &[
                ([0.018, 0.098, s(0.069)], 0.004),
                ([0.021, 0.078, s(0.066)], 0.007),
                ([0.028, 0.051, s(0.059)], 0.010),
                ([0.052, 0.030, s(0.048)], 0.011),
                ([0.077, 0.018, s(0.036)], 0.012),
                ([0.089, 0.017, s(0.017)], 0.012),
                ([0.093, 0.017, 0.000], 0.011),
            ],
            12,
        );
        b.tube(
            BEARD.0,
            BEARD.1,
            &[
                ([0.109, 0.065, s(0.001)], 0.003),
                ([0.108, 0.066, s(0.012)], 0.004),
                ([0.102, 0.062, s(0.020)], 0.004),
                ([0.098, 0.054, s(0.025)], 0.002),
            ],
            10,
        );
    }
    oval(&mut b, BEARD, [0.090, 0.019, 0.], [0.016, 0.016, 0.030]);
    oval(&mut b, LIP, [0.107, 0.054, 0.], [0.006, 0.005, 0.021]);
    piping(
        &mut b,
        SHADOW,
        &[
            [0.099, 0.053, -0.023],
            [0.111, 0.055, -0.011],
            [0.112, 0.054, 0.],
            [0.111, 0.055, 0.011],
            [0.099, 0.053, 0.023],
        ],
        0.0016,
    );
    hair(&mut b, &mut Rng(seed));
    b
}

/// Smooth successive lock guides with a Bézier curve before tubing.
/// The strips sweeping over a temple must not double back inside the
/// radius of a lock even at the low end of the seeded length range.
fn lock<const N: usize>(b: &mut Batch, dye: Dye, guide: [(P, f32); N], sides: usize) {
    let mut curve: [(P, f32); N] = std::array::from_fn(|i| {
        let t = i as f32 / (N - 1) as f32;
        let mut points = guide;
        for j in (1..N).rev() {
            for k in 0..j {
                let (p, r) = points[k];
                let (q, s) = points[k + 1];
                points[k] = (lerp(p, q, t), r + t * (s - r));
            }
        }
        points[0]
    });
    // Limit strand width by the local radius of curvature. A tight
    // curl compresses on the inner side instead of folding through itself.
    for i in 1..N - 1 {
        let a = sub(curve[i].0, curve[i - 1].0);
        let b = sub(curve[i + 1].0, curve[i].0);
        let c = add(a, b);
        let cross_ab = cross(a, b);
        let area = dot(cross_ab, cross_ab);
        if area > 1e-18 {
            let limit = 0.145 * (dot(a, a) * dot(b, b) * dot(c, c) / area).sqrt();
            curve[i].1 = curve[i].1.min(limit);
            curve[i - 1].1 = curve[i - 1].1.min(1.3 * limit);
            curve[i + 1].1 = curve[i + 1].1.min(1.3 * limit);
        }
    }
    b.tube(dye.0, dye.1, &curve, sides);
}

fn hair(b: &mut Batch, rng: &mut Rng) {
    // At the ears the lower edge rises clear of the helix, then drops
    // again at the temples. The swept mass is heavier behind the crown.
    form(
        b,
        HAIR,
        &[
            [0.052, -0.014, 0.098, 0.075],
            [0.081, -0.016, 0.104, 0.082],
            [0.116, -0.014, 0.109, 0.087],
            [0.151, -0.015, 0.113, 0.090],
            [0.178, -0.013, 0.111, 0.088],
            [0.197, -0.012, 0.104, 0.080],
            [0.216, -0.011, 0.086, 0.068],
            [0.228, -0.013, 0.064, 0.048],
            [0.233, -0.012, 0.034, 0.025],
        ],
        48,
        |[x, y, z], a| {
            let volume = 1. + 0.039 * (a * 9. + y * 24.).sin() + 0.021 * (a * 5. - 19. * y).cos();
            let lift = ((0.185 - y) / 0.133).max(0.);
            let (s, c) = a.sin_cos();
            let line = 0.058 + 0.063 * c + 0.016 * s.powi(6) - 0.012 * (3. * a).cos();
            [x * volume, y + lift * line, z * volume]
        },
    );
    // Sweep from the crown around both temples, varying depth and length
    // per lock. Root points start inside the cap, tips taper past its edge.
    for i in 0..44 {
        let a = TAU * (i as f32 + rng.range(-0.29, 0.29)) / 44.;
        let (s, c) = a.sin_cos();
        let r = rng.range(0.011, 0.017);
        let drop = rng.range(0.002, 0.026);
        let sweep = rng.range(0.016, 0.046);
        let rear = (-c).max(0.);
        let front = c.max(0.);
        let y = 0.122 + 0.049 * c - 0.030 * rear;
        let x = -0.012 + 0.104 * c;
        let z = 0.086 * s;
        let tone = match i % 7 {
            0 => TIP,
            1 | 3 => LOCK,
            4 => ROOT,
            _ => HAIR,
        };
        lock(
            b,
            tone,
            [
                ([-0.010 + 0.035 * c, 0.179, 0.047 * s], r * 0.85),
                (
                    [
                        -0.016 + 0.071 * c + 0.011 * front,
                        0.186 + 0.015 * front - 0.033 * rear,
                        0.068 * s,
                    ],
                    r,
                ),
                (
                    [x - 0.006 + 0.020 * front, y + 0.023 + 0.32 * drop, z * 1.03],
                    r * 0.87,
                ),
                ([x - 0.011 + 0.026 * front, y + 0.007, z * 1.07], r * 0.66),
                ([x - sweep + 0.034 * front, y - drop, z * 1.10], r * 0.32),
                (
                    [
                        x - sweep - 0.012 + 0.032 * front,
                        y - drop - 0.006,
                        z * 1.08,
                    ],
                    0.0011,
                ),
            ],
            9,
        );
    }
    // Broken silhouette over the ears and temples. Varying the part
    // direction keeps a tousled edge at both profile and rear angles.
    for i in 0..28 {
        let a = TAU * (i as f32 + 0.31) / 28.;
        let (s, c) = a.sin_cos();
        let k = (i as f32 * 2.39).sin();
        let front = c.max(0.);
        let mid = 0.178 + 0.036 * c;
        let x = 0.120 * c - 0.008;
        let z = 0.099 * s;
        let dye = match i % 5 {
            0 => TIP,
            1 => ROOT,
            2 => HAIR,
            _ => LOCK,
        };
        lock(
            b,
            dye,
            [
                ([x * 0.51, 0.185, z * 0.52], 0.010),
                ([x * 0.81, 0.229 - 0.016 * s.abs(), z * 0.87], 0.014),
                ([x * 1.04, mid + 0.019 + 0.014 * k, z * 1.12], 0.013),
                (
                    [x * 1.13, mid - 0.028 + 0.011 * k, z * 1.10 + 0.014 * k],
                    0.010,
                ),
                (
                    [x - 0.025 + 0.029 * front, mid - 0.056, z * 0.98 + 0.011 * k],
                    0.006,
                ),
                (
                    [x - 0.045 + 0.061 * front, mid - 0.056 + 0.012 * k, z * 1.09],
                    0.0018,
                ),
            ],
            10,
        );
    }
    // A loose asymmetric part and flyaway forelock.
    for i in 0..15 {
        let z = (i as f32 - 7.) * 0.010;
        let edge = (z / 0.073).powi(2);
        let high = rng.range(0.238, 0.258) - 0.025 * edge + 0.005 * (i as f32 * 2.19).sin();
        let end = rng.range(-0.136, -0.096) + 0.021 * edge;
        let dye = if i % 3 == 0 { LOCK } else { HAIR };
        lock(
            b,
            dye,
            [
                ([0.061 - 0.029 * edge, 0.161, z], 0.010),
                (
                    [0.086 - 0.020 * edge, 0.183 - 0.013 * edge, z + 0.002],
                    0.012,
                ),
                ([0.082 - 0.021 * edge, high - 0.026, z + 0.005], 0.012),
                ([0.054 - 0.016 * edge, high - 0.009, z + 0.006], 0.014),
                ([-0.009, high, z + 0.009], 0.015),
                ([-0.078 + 0.026 * edge, high - 0.022, z + 0.005], 0.012),
                ([end, high - 0.063, z], 0.006),
                ([end - 0.012, high - 0.066, z - 0.003], 0.001),
            ],
            10,
        );
    }
    b.tube(
        LOCK.0,
        LOCK.1,
        &[
            ([0.055, 0.197, 0.025], 0.013),
            ([0.096, 0.202, 0.036], 0.012),
            ([0.113, 0.180, 0.042], 0.010),
            ([0.114, 0.161, 0.040], 0.006),
            ([0.104, 0.151, 0.039], 0.002),
        ],
        12,
    );
}
