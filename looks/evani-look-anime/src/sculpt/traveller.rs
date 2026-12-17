//! Traveller, profile in +X, proximal arm on +Z. Both poses share the same
//! tailoring, with independently articulated elbows, wrists and boot lasts.
use super::*;

const BLUSH: u32 = 0xffbb95;
const SKIN: u32 = 0xffdfbf;
const SILK: u32 = 0xb9aadd;
const HAIR: u32 = 0x47206f;
const GLOVE: u32 = 0x472740;
const LEATHER: u32 = 0x5c3045;

pub(super) fn pose(g: &mut Carving, k: f32) {
    let hip = [-0.166 * k, 0.953 - 0.014 * k, 0.];
    let throat = [-0.046 * k, 1.455 - 0.034 * k, 0.];
    let spine = |f| between(hip, throat, f);
    for s in [-1.0_f32, 1.] {
        let at = |x, y, d| [x, y, s * d];
        let near = s > 0.;
        let pelvis = add(hip, at(0., -0.017, 0.093));
        let knee = between(
            at(0.032, 0.515, 0.102),
            if near {
                at(0.376, 1.018, 0.148)
            } else {
                at(-0.555, 0.521, 0.119)
            },
            k,
        );
        let ankle = between(
            at(-0.016, 0.139, 0.125),
            if near {
                at(0.067, 0.665, 0.15)
            } else {
                at(-0.884, 0.201, 0.124)
            },
            k,
        );
        leg(g, pelvis, knee, ankle, s, k);
        let arm = add(spine(0.881), at(0., 0., 0.177));
        let elbow = between(
            at(-0.052, 1.068, 0.252),
            if near {
                at(-0.407, 1.297, 0.254)
            } else {
                at(0.209, 1.142, 0.201)
            },
            k,
        );
        let hand = between(
            at(0.070, 0.806, 0.27),
            if near {
                at(-0.668, 1.105, 0.313)
            } else {
                at(0.424, 1.334, 0.182)
            },
            k,
        );
        sleeve(g, arm, elbow, hand, s);
    }
    g.form(
        PEARL,
        &[
            station(spine(-0.194), 0.062, 0.137),
            station(spine(-0.065), 0.142, 0.191),
            station(spine(0.16), 0.131, 0.176),
            station(spine(0.31), 0.103, 0.137),
            station(spine(0.49), 0.128, 0.157),
            station(add(spine(0.68), [0.034, 0., 0.]), 0.159, 0.176),
            station(spine(0.84), 0.137, 0.192),
            station(spine(0.943), 0.101, 0.167),
            station(throat, 0.061, 0.079),
        ],
    );
    for (lo, hi, r, d, c) in [
        (0.15, 0.303, 0.14, 0.181, INK),
        (0.171, 0.28, 0.145, 0.186, LEATHER),
        (0.239, 0.263, 0.148, 0.19, GOLD),
        (0.611, 0.663, 0.171, 0.187, AMBER),
        (0.632, 0.648, 0.173, 0.19, LIGHT),
        (0.921, 0.989, 0.111, 0.169, GOLD),
    ] {
        g.form(c, &[station(spine(lo), r, d), station(spine(hi), r, d)]);
    }
    for s in [-1.0_f32, 1.] {
        let hem = |t, z| add(spine(t), [-0.033, 0., s * z]);
        g.bead(
            AMBER,
            &[
                (hem(0.818, 0.16), 0.019),
                (hem(0.651, 0.193), 0.026),
                (hem(0.415, 0.152), 0.015),
                (hem(0.297, 0.171), 0.014),
            ],
        );
        g.bead(
            LIGHT,
            &[
                (hem(0.79, 0.183), 0.005),
                (hem(0.651, 0.219), 0.006),
                (hem(0.417, 0.168), 0.005),
                (hem(0.3, 0.186), 0.004),
            ],
        );
        let clasp = hem(0.224, 0.194);
        g.ball(AMBER, clasp, [0.078, 0.066, 0.023]);
        g.ball(GOLD, add(clasp, [0., 0., s * 0.018]), [0.065, 0.055, 0.022]);
        g.ball(HAIR, add(clasp, [0., 0., s * 0.036]), [0.038, 0.046, 0.017]);
        g.ball(
            LILAC,
            add(clasp, [0.009, 0.013, s * 0.049]),
            [0.015, 0.021, 0.007],
        );
    }
    mantle(g, hip, throat, k);
    let face = add(throat, [0.139 * k, 0.234, 0.]);
    g.bead(
        SKIN,
        &[
            (spine(0.933), 0.076),
            (throat, 0.073),
            (add(face, [-0.031, -0.084, 0.]), 0.076),
        ],
    );
    head(g, face, k);
}

fn leg(g: &mut Carving, hip: Point, knee: Point, a: Point, s: f32, k: f32) {
    let upper = |t| between(hip, knee, t);
    let lower = |t| between(knee, a, t);
    let sections = |c: &mut Carving, color, profile: &[(f32, f32, f32)]| {
        c.form(
            color,
            &profile
                .iter()
                .map(|&(t, r, d)| station(upper(t), r, d))
                .collect::<Vec<_>>(),
        );
    };
    sections(
        g,
        PEARL,
        &[
            (-0.162, 0.045, 0.053),
            (-0.052, 0.121, 0.11),
            (0.171, 0.128, 0.108),
            (0.542, 0.103, 0.086),
            (0.84, 0.079, 0.077),
            (0.977, 0.08, 0.072),
            (1.073, 0.063, 0.058),
            (1.135, 0.018, 0.02),
        ],
    );
    sections(
        g,
        GLOVE,
        &[
            (-0.12, 0.093, 0.092),
            (0.026, 0.135, 0.117),
            (0.267, 0.135, 0.114),
            (0.425, 0.123, 0.102),
        ],
    );
    sections(
        g,
        GOLD,
        &[
            (0.355, 0.131, 0.112),
            (0.404, 0.134, 0.111),
            (0.438, 0.124, 0.104),
        ],
    );
    g.form(
        PEARL,
        &[
            station(lower(-0.094), 0.039, 0.042),
            station(knee, 0.077, 0.068),
            station(lower(0.24), 0.082, 0.071),
            station(lower(0.523), 0.078, 0.066),
            station(lower(0.884), 0.047, 0.048),
            station(a, 0.053, 0.052),
        ],
    );
    for (lo, hi, r, c) in [
        (0.098, 0.282, 0.088, GLOVE),
        (0.128, 0.207, 0.097, GOLD),
        (0.146, 0.166, 0.099, LIGHT),
        (0.684, 0.763, 0.067, AMBER),
        (0.719, 0.746, 0.07, LIGHT),
        (0.84, 1.077, 0.062, INK),
    ] {
        g.form(
            c,
            &[
                station(lower(lo), r, 0.91 * r),
                station(lower(hi), r * 0.968, 0.9 * r),
            ],
        );
    }
    let brooch = add(lower(0.18), [0., 0., s * 0.085]);
    g.ball(GOLD, brooch, [0.058, 0.047, 0.021]);
    g.ball(
        LIGHT,
        add(brooch, [0.012, 0.011, 0.016 * s]),
        [0.029, 0.026, 0.008],
    );
    let toe = add(a, between([0.172, -0.075, 0.], [-0.018, -0.158, 0.], k));
    let heel = add(a, between([-0.061, -0.076, 0.], [-0.055, 0.046, 0.], k));
    let arch = between(heel, toe, 0.51);
    g.form(
        INK,
        &[
            station(heel, 0.036, 0.047),
            station(between(heel, arch, 0.42), 0.068, 0.061),
            station(arch, 0.05, 0.058),
            station(between(arch, toe, 0.61), 0.065, 0.069),
            station(toe, 0.049, 0.048),
            station(between(arch, toe, 1.272), 0.008, 0.012),
        ],
    );
    g.form(
        LEATHER,
        &[
            station(between(a, toe, -0.242), 0.049, 0.056),
            station(a, 0.064, 0.066),
            station(between(a, toe, 0.37), 0.055, 0.063),
            station(between(a, toe, 0.805), 0.033, 0.042),
        ],
    );
    g.bead(
        GOLD,
        &[
            (add(a, [0.024, 0.039, s * 0.057]), 0.012),
            (add(arch, [0.016, 0.017, s * 0.061]), 0.009),
            (add(toe, [0., 0.004, s * 0.048]), 0.005),
        ],
    );
}

fn sleeve(g: &mut Carving, arm: Point, elbow: Point, hand: Point, s: f32) {
    let up = |t| between(arm, elbow, t);
    let low = |t| between(elbow, hand, t);
    g.form(
        SKIN,
        &[
            station(arm, 0.059, 0.068),
            station(up(0.431), 0.071, 0.063),
            station(up(0.895), 0.05, 0.05),
            station(elbow, 0.054, 0.054),
            station(up(1.122), 0.036, 0.031),
        ],
    );
    g.form(
        PEARL,
        &[
            station(up(-0.279), 0.029, 0.04),
            station(up(-0.135), 0.091, 0.084),
            station(arm, 0.105, 0.1),
            station(up(0.326), 0.083, 0.085),
            station(up(0.406), 0.085, 0.08),
        ],
    );
    for (lo, hi, r, c) in [
        (0.329, 0.396, 0.09, AMBER),
        (0.354, 0.39, 0.093, LIGHT),
        (0.782, 0.892, 0.066, AMBER),
        (0.797, 0.858, 0.07, GOLD),
    ] {
        g.form(c, &[station(up(lo), r, r), station(up(hi), r, r)]);
    }
    g.form(
        GLOVE,
        &[
            station(low(-0.126), 0.031, 0.032),
            station(low(0.162), 0.063, 0.055),
            station(low(0.708), 0.046, 0.043),
            station(hand, 0.047, 0.046),
        ],
    );
    g.form(
        PEARL,
        &[
            station(low(0.183), 0.065, 0.057),
            station(low(0.386), 0.064, 0.057),
            station(low(0.731), 0.05, 0.052),
        ],
    );
    for t in [0.175, 0.679] {
        let r = if t < 0.4 { 0.068 } else { 0.057 };
        g.form(
            GOLD,
            &[station(low(t), r, r), station(low(t + 0.092), r, r)],
        );
    }
    g.ball(GLOVE, hand, [0.061, 0.066, 0.055]);
    let fist = normalize(sub(hand, elbow));
    let normal = [-fist[1], fist[0], 0.];
    for j in 0..4 {
        let finger = add(
            hand,
            add(
                mul(fist, 0.033 + (j as f32 * 0.91).sin() * 0.013),
                [0., 0., (j as f32 - 1.5) * 0.026],
            ),
        );
        g.bead(
            if j == 0 { BLUSH } else { SKIN },
            &[
                (add(finger, mul(normal, 0.025)), 0.013),
                (add(finger, mul(fist, 0.038)), 0.015),
                (add(finger, mul(normal, -0.033)), 0.011),
            ],
        );
    }
    g.bead(
        BLUSH,
        &[
            (add(hand, [0., 0., 0.044 * s]), 0.019),
            (add(hand, add(mul(fist, 0.046), [0., 0., 0.052 * s])), 0.018),
            (add(hand, mul(fist, 0.061)), 0.013),
        ],
    );
}

/// The stole, lining and split overskirt each have a curved centre seam.
/// Their pleats twist around that seam so the lining can turn into sight.
fn panel(g: &mut Carving, start: Point, span: Point, width: f32, phase: f32, base: u32) {
    let axis = normalize([-span[1], span[0], 0.]);
    let at = |t: f32, v: f32| {
        let twist = phase * 0.21 + 0.4 * (t * TAU + phase).sin();
        let width_at = width * (0.39 + 0.72 * t + 0.1 * (3.7 * t + phase).sin());
        let length = t + 0.061 * t * t * v;
        let lift =
            span[0].hypot(span[1]) * (0.043 * (TAU * t + phase).sin() * t + 0.132 * (PI * t).sin());
        let ripple = width_at * 0.243 * (v * 5. + t * 2.7 + phase).sin();
        let across = width_at * v * twist.cos() - ripple * twist.sin();
        let depth = width_at * v * twist.sin() + ripple * twist.cos();
        add(
            add(start, mul(span, length)),
            add(mul(axis, across), [0., lift, depth]),
        )
    };
    let cuts = [
        -1., -0.943, -0.824, -0.78, -0.60, -0.41, -0.22, 0., 0.19, 0.39, 0.61, 0.8, 0.886, 0.968,
        1.,
    ];
    for i in 0..36 {
        for j in 0..cuts.len() - 1 {
            let (a, b) = (i as f32 / 36., (i + 1) as f32 / 36.);
            let (u, v) = (cuts[j], cuts[j + 1]);
            let ink = match (i, j) {
                (35, _) | (_, 0 | 13) => AMBER,
                (31..=34, _) | (_, 1 | 12) => GOLD,
                (30, _) | (_, 2 | 11) => LIGHT,
                (_, 5 | 6) if base == PEARL => SILK,
                _ => base,
            };
            // Reuse parametric derivatives across colour boundaries to keep the folds continuous.
            let samples = [(a, u), (b, u), (b, v), (a, v)].map(|(t, v)| {
                let tangent = sub(at(t + 0.001, v), at(t - 0.001, v));
                let crosswise = sub(at(t, v + 0.001), at(t, v - 0.001));
                (at(t, v), normalize(cross(tangent, crosswise)))
            });
            for dir in [1., -1.] {
                let target =
                    g.0.entry(if dir < 0. && ink == base { SILK } else { ink })
                        .or_default();
                let h = target.vertices.len() as u32;
                for (p, n) in samples {
                    let [x, y, z] = add(p, mul(n, dir * 0.002));
                    let [nx, ny, nz] = mul(n, dir);
                    target.vertices.push([x, y, z, nx, ny, nz]);
                }
                if dir > 0. {
                    target.indices.extend([h, h + 1, h + 2, h, h + 2, h + 3]);
                } else {
                    target.indices.extend([h, h + 2, h + 1, h, h + 3, h + 2]);
                }
            }
        }
    }
    for u in [-1., 1.] {
        let hem: Vec<_> = (0..=14).map(|i| (at(i as f32 / 14., u), 0.006)).collect();
        g.bead(AMBER, &hem);
    }
    let end: Vec<_> = cuts.iter().map(|&v| (at(1., v), 0.007)).collect();
    g.bead(GOLD, &end);
}

fn mantle(g: &mut Carving, hip: Point, throat: Point, k: f32) {
    for s in [-1.0_f32, 1.] {
        let root = add(throat, [-0.072, -0.021, 0.096 * s]);
        let span = between(
            [-0.225, -1.007, 0.091 * s],
            [-1.077 - 0.065 * s, -0.446 + 0.101 * s, 0.116 * s],
            k,
        );
        panel(
            g,
            root,
            span,
            0.132,
            s * 1.77,
            if s < 0. { SILK } else { PEARL },
        );
    }
    for j in -2..=2 {
        let s = j as f32 * 0.5;
        let root = add(hip, [-0.082 + 0.076 * s.abs(), 0.094, 0.171 * s]);
        let fall = between(
            [-0.107, -0.362, 0.087 * s],
            [-0.493 + 0.092 * s, -0.209 + 0.037 * s, 0.063 * s],
            k,
        );
        panel(
            g,
            root,
            fall,
            0.115,
            s * 2.12,
            if j % 2 == 0 { PEARL } else { VIOLET },
        );
    }
    for s in [-1.0_f32, 1.] {
        let p = add(hip, [0.018, 0.102, 0.169 * s]);
        g.form(
            GOLD,
            &[
                station(p, 0.047, 0.034),
                station(add(p, [-0.051, -0.089, 0.031 * s]), 0.066, 0.038),
                station(add(p, [-0.069, -0.188, 0.02 * s]), 0.002, 0.004),
            ],
        );
        g.form(
            PEARL,
            &[
                station(add(p, [0., -0.014, 0.033 * s]), 0.018, 0.015),
                station(add(p, [-0.046, -0.091, 0.056 * s]), 0.043, 0.017),
                station(add(p, [-0.063, -0.149, 0.049 * s]), 0.003, 0.003),
            ],
        );
    }
}

fn head(g: &mut Carving, center: Point, k: f32) {
    let at = |x, y, z| add(center, [x, y, z]);
    // Chin, cheek, eye socket and forehead are consecutive cross-sections
    // of one face. A forward shift gives the jaw its anime profile.
    let mut face = lathe(
        &[
            [0.014, -0.189],
            [0.061, -0.171],
            [0.106, -0.13],
            [0.144, -0.091],
            [0.166, -0.044],
            [0.172, -0.012],
            [0.173, 0.029],
            [0.167, 0.077],
            [0.149, 0.113],
            [0.114, 0.144],
            [0.043, 0.164],
        ],
        48,
    );
    for v in &mut face.vertices {
        let t = ((-v[1] - 0.041) / 0.146).clamp(0., 1.);
        v[0] += 0.09 * t * t + 0.016;
        v[3] /= 1.04;
        v[4] += 1.23 * t * v[3];
        let n = normalize([v[3], v[4], v[5]]);
        v[3..].copy_from_slice(&n);
    }
    g.put(SKIN, face, center, [1., 1., 0.959]);
    g.form(
        SKIN,
        &[
            station(at(0.161, -0.011, 0.), 0.019, 0.028),
            station(at(0.2, -0.057, 0.), 0.012, 0.013),
            station(at(0.179, -0.069, 0.), 0.009, 0.019),
        ],
    );
    for s in [-1.0_f32, 1.] {
        let p = |x, y, z| at(x, y, z * s);
        g.ball(BLUSH, p(-0.061, -0.058, 0.151), [0.038, 0.052, 0.026]);
        g.ball(GOLD, p(-0.064, -0.09, 0.174), [0.019, 0.026, 0.014]);
        g.bead(
            LIGHT,
            &[
                (p(-0.066, -0.099, 0.185), 0.006),
                (p(-0.077, -0.146, 0.192), 0.004),
            ],
        );
        g.form(
            LILAC,
            &[
                station(p(-0.077, -0.139, 0.192), 0.003, 0.003),
                station(p(-0.085, -0.156, 0.195), 0.016, 0.016),
                station(p(-0.091, -0.186, 0.192), 0.002, 0.002),
            ],
        );
        // The eye wraps onto the side of the face, under a fine tapered lid.
        g.ball(PEARL, p(0.123, -0.019, 0.122), [0.041, 0.051, 0.023]);
        g.ball(HAIR, p(0.14, -0.021, 0.137), [0.025, 0.042, 0.016]);
        g.ball(LILAC, p(0.143, -0.039, 0.146), [0.018, 0.021, 0.009]);
        g.ball(INK, p(0.146, -0.015, 0.15), [0.011, 0.03, 0.008]);
        g.ball(
            LIT | 0xffffff,
            p(0.151, 0.003, 0.158),
            [0.009, 0.012, 0.005],
        );
        g.bead(
            INK,
            &[
                (p(0.061, 0.026, 0.153), 0.002),
                (p(0.096, 0.023, 0.163), 0.013),
                (p(0.132, 0.027, 0.158), 0.01),
                (p(0.158, 0.008, 0.131), 0.007),
                (p(0.166, -0.012, 0.119), 0.003),
            ],
        );
        g.bead(
            INK,
            &[
                (p(0.077, 0.067, 0.164), 0.003),
                (p(0.114, 0.061, 0.142), 0.008),
                (p(0.16, 0.047, 0.108), 0.002),
            ],
        );
        g.bead(
            LEATHER,
            &[
                (p(0.146, -0.112, 0.065), 0.002),
                (p(0.164, -0.109, 0.047), 0.006),
                (p(0.172, -0.116, 0.016), 0.002),
            ],
        );
    }
    // A fitted crown flows into sideburns and individual sickle-shaped bangs.
    g.ball(HAIR, at(-0.048, 0.055, 0.), [0.207, 0.184, 0.198]);
    g.ball(VIOLET, at(-0.013, 0.106, 0.), [0.191, 0.148, 0.194]);
    for s in [-1.0_f32, 1.] {
        let p = |x, y, z, r, d| station(at(x, y, s * z), r, d);
        g.form(
            HAIR,
            &[
                p(-0.189, 0.109, 0.068, 0.042, 0.032),
                p(-0.165, 0.008, 0.104, 0.081, 0.068),
                p(-0.13, -0.087, 0.092, 0.057, 0.063),
                p(-0.152, -0.17, 0.102, 0.002, 0.003),
            ],
        );
        g.form(
            VIOLET,
            &[
                p(-0.1, 0.195, 0.112, 0.049, 0.043),
                p(-0.111, 0.087, 0.164, 0.079, 0.049),
                p(-0.044, -0.035, 0.172, 0.051, 0.036),
                p(-0.064, -0.127, 0.163, 0.016, 0.018),
                p(-0.107, -0.187, 0.166, 0.002, 0.002),
            ],
        );
        g.form(
            HAIR,
            &[
                p(-0.005, 0.177, 0.13, 0.048, 0.045),
                p(0.057, 0.107, 0.166, 0.076, 0.044),
                p(0.04, -0.003, 0.187, 0.041, 0.025),
                p(0.051, -0.091, 0.173, 0.016, 0.016),
                p(0.029, -0.134, 0.163, 0.001, 0.002),
            ],
        );
        g.form(
            VIOLET,
            &[
                p(0.009, 0.203, 0.084, 0.027, 0.051),
                p(0.121, 0.147, 0.122, 0.067, 0.046),
                p(0.174, 0.078, 0.099, 0.037, 0.036),
                p(0.178, 0.005, 0.078, 0.002, 0.003),
            ],
        );
        for j in 0..4 {
            let d = j as f32 * 0.022;
            g.bead(
                if j == 2 { LIT | 0xf7cbff } else { LILAC },
                &[
                    (
                        at(-0.133 + d, 0.119 + d * 0.4, s * (0.168 + d * 0.33)),
                        0.002,
                    ),
                    (at(-0.094 + d, 0.141 + d * 0.16, s * 0.206), 0.007),
                    (at(-0.054 + d, 0.149 - d * 0.14, s * 0.199), 0.001),
                ],
            );
        }
        g.bead(
            LILAC,
            &[
                (at(0.021, 0.162, s * 0.195), 0.002),
                (at(0.07, 0.118, s * 0.21), 0.008),
                (at(0.076, 0.056, s * 0.206), 0.001),
            ],
        );
    }
    g.form(
        VIOLET,
        &[
            station(at(0.021, 0.216, 0.), 0.019, 0.04),
            station(at(0.141, 0.18, 0.), 0.061, 0.082),
            station(at(0.213, 0.079, 0.008), 0.028, 0.051),
            station(at(0.222, 0.008, 0.014), 0.001, 0.002),
        ],
    );
    let knot = at(-0.213, 0.17, 0.);
    for j in -3..=3 {
        let f = j as f32 / 3.;
        let l = 0.845 + 0.075 * (2.37 * j as f32).sin();
        let loc = |t: f32, y: f32| {
            add(
                knot,
                [
                    -l * t * (0.53 + 0.47 * k),
                    y - (1. - k) * t * 0.719,
                    0.103 * f + 0.061 * (t * 4.4 + f).sin(),
                ],
            )
        };
        let root = loc(0.013, 0.);
        let a = loc(0.288, -0.084 + 0.083 * f);
        let b = loc(0.683, -0.045 + 0.154 * f);
        let tip = loc(1., -0.123 + 0.146 * f);
        g.form(
            if j % 2 == 0 { VIOLET } else { HAIR },
            &[
                station(root, 0.051, 0.042),
                station(a, 0.071, 0.061),
                station(b, 0.063, 0.062),
                station(loc(0.897, -0.047 + 0.149 * f), 0.034, 0.036),
                station(tip, 0.012, 0.016),
                station(loc(0.976, -0.191 + 0.163 * f), 0.001, 0.002),
            ],
        );
        let edge = |p| add(p, [0., 0.031, 0.057]);
        g.bead(
            if j == 3 { LIT | 0xf3b4ff } else { LILAC },
            &[
                (edge(between(root, a, 0.215)), 0.001),
                (edge(a), 0.009),
                (edge(b), 0.006),
                (edge(loc(0.886, -0.059 + 0.135 * f)), 0.001),
            ],
        );
    }
    g.ball(GOLD, knot, [0.059, 0.082, 0.14]);
    for s in [-1.0_f32, 1.] {
        let wing = |x, y, z, r, d| station(add(knot, [x, y, z * s]), r, d);
        g.form(
            PEARL,
            &[
                wing(0., 0., 0.086, 0.026, 0.025),
                wing(-0.063, 0.089, 0.133, 0.061, 0.031),
                wing(-0.137, 0.158, 0.14, 0.003, 0.004),
            ],
        );
        g.form(
            PEARL,
            &[
                wing(-0.011, 0., 0.089, 0.018, 0.024),
                wing(-0.078, -0.069, 0.131, 0.042, 0.032),
                wing(-0.164, -0.098, 0.177, 0.002, 0.003),
            ],
        );
        g.ball(LIGHT, add(knot, [0., 0., s * 0.137]), [0.024, 0.029, 0.012]);
    }
}
