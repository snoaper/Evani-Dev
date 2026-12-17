//! Branches, young shoots, blossom, meadow grasses and fractured schist.
use super::*;

const BARK: Paint = (R::Wood, 0x614d43);
const LICHEN: Paint = (R::Rock, 0x50736a);
const BLUSH: Paint = (R::Accent, 0xf39191);
const BLOOM: [Paint; 6] = [
    (R::Accent, 0xb74e66),
    ROSE,
    (R::Accent, 0xef7778),
    BLUSH,
    (R::Accent, 0xffbbaf),
    (R::Wall, 0xffd5bd),
];

/// Bent and folded lamina. The notch at the tip of a cherry petal catches
/// the light, while narrow curling leaves finish in points.
fn petal(a: &mut Layers, paint: Paint, p: P, axis: P, across: P, curl: P, flower: bool) {
    a.surface(paint, 4, 5, false, true, |u, v| {
        let t = u * 2. - 1.;
        let r = if flower {
            (0.06 + (v * 2.36).sin()) * (0.66 + 0.38 * v)
        } else {
            0.018 + (v * PI).sin()
        };
        let end = if flower {
            1. - 0.19 * (1. - t.abs()) * v.powi(3)
        } else {
            1.
        };
        plus(
            plus(p, mul(axis, v * end)),
            plus(mul(across, t * r), mul(curl, v * v + 0.46 * t.abs() * r)),
        )
    });
}

fn floret(a: &mut Layers, p: P, r: f32, angle: f32, tilt: f32, paint: Paint, center: bool) {
    let (st, ct) = tilt.sin_cos();
    for j in 0..5 {
        let (s, c) = (angle + j as f32 * TAU / 5.).sin_cos();
        petal(
            a,
            paint,
            p,
            [r * c, r * s * ct, r * s * st],
            [-r * s * 0.56, r * c * ct * 0.56, r * c * st * 0.56],
            [0., r * st * 0.32, -r * ct * 0.32],
            true,
        );
    }
    if center {
        a.line(
            HONEY,
            &[
                (p, r * 0.21),
                (plus(p, [0., r * st * 0.46, -r * ct * 0.46]), r * 0.135),
            ],
            9,
        );
    }
}

// Irregular branchlets surround an open heart. A scalloped underpainting
// connects the flowers while leaving holes between adjacent branchlets.
fn spray(a: &mut Layers, d: &mut Dabs, p: P, r: f32, shade: usize) {
    let phase = d.sample() * TAU;
    let flatten = 0.46 + 0.25 * d.sample();
    a.surface(BLOOM[shade], 30, 10, true, false, |u, v| {
        let k = u * TAU;
        let (s, c) = k.sin_cos();
        let wave = (PI * v).sin();
        let edge = 1. + 0.19 * (5. * k + phase + v * 3.).sin() + 0.078 * (12. * k - 7. * v).cos();
        let radius = r * (0.014 + wave.max(0.).powf(0.72)) * edge;
        plus(
            p,
            [
                radius * c,
                r * flatten * ((v - 0.5) * 2. + wave * 0.26 * (3. * k + phase).sin()),
                -radius * s * 0.82,
            ],
        )
    });
    for i in 0..15 {
        let k = phase + i as f32 * 2.4;
        let (s, c) = k.sin_cos();
        let scale = 0.5 + 0.55 * d.sample();
        let q = plus(
            p,
            [
                r * c * scale,
                r * (s * flatten * scale + 0.19 * d.spread()),
                -r * (0.31 + 0.53 * (1. - scale) + 0.4 * d.sample()),
            ],
        );
        let tone = (shade + usize::from(s > 0.) + (d.sample() * 2.9) as usize).min(5);
        let len = r * (0.21 + 0.21 * d.sample());
        floret(a, q, len, k, d.spread() * 0.88, BLOOM[tone], i % 5 == 1);
        if i % 4 == 0 {
            let bud = plus(q, [len * c, len * s, len * 0.36]);
            a.line(BARK, &[(p, len * 0.07), (bud, len * 0.027)], 6);
            petal(
                a,
                if i == 0 { HONEY } else { BLOOM[tone] },
                bud,
                [len * c, len * s, 0.],
                [-len * s * 0.39, len * c * 0.39, 0.],
                [0., len * 0.3, -len * 0.42],
                false,
            );
        }
    }
}

fn limb(a: &mut Layers, path: &[(P, f32)]) {
    a.line(BARK, path, 36);
    // The broken spiral of ochre and verdigris follows the actual bark,
    // interrupted at forks and exposed again in the roots.
    for i in 0..11 {
        let phase = i as f32 * TAU / 11.;
        let mut fluting = Vec::new();
        for (j, &(p, r)) in path.iter().enumerate() {
            let v = sub(
                path[(j + 1).min(path.len() - 1)].0,
                path[j.saturating_sub(1)].0,
            );
            let across = normalize([v[1], -v[0], 0.]);
            let (s, c) = (phase + 0.47 * j as f32).sin_cos();
            let b = plus(mul(across, c), mul(normalize(cross(across, v)), s));
            let amount = if j + 1 == path.len() {
                0.024
            } else {
                0.13 + 0.072 * (j as f32 * 4.2 + phase).sin()
            };
            fluting.push((plus(p, mul(b, r * 0.91)), r * amount));
        }
        let color = [
            LICHEN,
            BARK,
            (R::Wood, 0xb77238),
            CEDAR,
            (R::Wood, 0x412f39),
            (R::Wood, 0xc3894b),
        ][i % 6];
        a.line(color, &fluting, 12);
    }
}

pub(super) fn apricot(
    a: &mut Layers,
    d: &mut Dabs,
    h: &dyn Fn(f32, f32) -> f32,
    contacts: &mut Vec<evani_world_engram::style::Contact>,
) {
    let y = h(8.22, -14.9);
    let at = |x: f32, b: f32, z: f32| [x, y + b, z];
    let knee = at(7.84, 1.34, -15.08);
    let fork = at(7.01, 2.38, -14.87);
    let crown = at(6.45, 2.91, -14.94);
    let trunk = [
        (at(8.35, -0.23, -14.92), 0.54),
        (at(8.15, 0.39, -14.96), 0.382),
        (at(7.99, 0.78, -15.11), 0.30),
        (knee, 0.308),
        (at(7.31, 1.85, -14.97), 0.23),
        (fork, 0.218),
        (at(6.89, 2.64, -14.85), 0.175),
        (crown, 0.139),
        (at(5.96, 2.98, -14.76), 0.10),
        (at(5.54, 3.33, -14.82), 0.065),
        (at(5.12, 3.47, -14.9), 0.008),
    ];
    limb(a, &trunk);
    for pair in trunk[..5].windows(2) {
        let (p, r) = pair[0];
        let (q, s) = pair[1];
        contacts.push(evani_world_engram::style::Contact::Trunk(
            p,
            (r + s) * 0.5,
            q[1] - p[1],
        ));
    }
    for j in 0..7 {
        let (s, c) = (j as f32 * 2.399).sin_cos();
        let root = [
            8.21 + c,
            h(8.21 + c, -14.97 + s * 0.85) - 0.07,
            -14.97 + s * 0.85,
        ];
        a.line(
            if j % 2 == 0 { LICHEN } else { BARK },
            &[
                (at(8.13, 0.69, -15.), 0.161),
                (at(8.19 + c * 0.32, 0.27, -14.94 + s * 0.28), 0.21),
                (mix(at(8.18, 0.2, -14.96), root, 0.72), 0.115),
                (root, 0.025),
            ],
            18,
        );
    }
    // Control the overhang in metres. A slim drooping branch on the right
    // separates pale flowers from the denser upper layers.
    for (n, (start, x, b, z, thick)) in [
        (knee, 8.35, 2.37, -14.69, 0.117),
        (fork, 8.44, 3.48, -14.86, 0.167),
        (fork, 7.36, 3.78, -14.5, 0.148),
        (crown, 6.11, 3.82, -14.83, 0.113),
        (crown, 5.25, 2.69, -14.55, 0.087),
        (at(5.96, 2.98, -14.76), 4.45, 3.39, -14.41, 0.089),
        (at(5.55, 3.29, -14.82), 3.49, 2.67, -14.65, 0.073),
        (at(5.55, 3.29, -14.82), 3.03, 3.71, -14.75, 0.072),
        (at(7.31, 1.85, -14.97), 7.58, 3.29, -13.7, 0.106),
        (fork, 6.02, 3.63, -15.55, 0.097),
    ]
    .into_iter()
    .enumerate()
    {
        let end = at(x, b, z);
        let step = plus(mix(start, end, 0.36), [0.09, 0.15, -0.052]);
        let elbow = plus(mix(start, end, 0.68), [-0.06, -0.036, 0.095]);
        a.line(
            BARK,
            &[
                (start, thick),
                (step, thick * 0.77),
                (elbow, thick * 0.51),
                (end, 0.008),
            ],
            16,
        );
        for j in 0..6 {
            let t = j as f32 / 5.;
            let base = if t < 0.5 {
                mix(step, elbow, 2. * t)
            } else {
                mix(elbow, end, t * 2. - 1.)
            };
            let sign = if j % 2 == 0 { 1. } else { -1. };
            let mid = plus(base, [sign * 0.126, 0.12 * d.spread(), 0.102 * d.spread()]);
            let tip = plus(
                mid,
                [0.19 * sign, 0.22 * d.spread() + 0.097, 0.142 * d.spread()],
            );
            a.line(CEDAR, &[(base, 0.037), (mid, 0.021), (tip, 0.007)], 9);
            let rad = if n == 0 || n == 6 || n == 7 {
                0.128 + 0.1 * d.sample()
            } else {
                0.264 + 0.198 * d.sample()
            };
            spray(a, d, tip, rad, (n + j) % 3);
            if j % 2 == 0 {
                let t2 = plus(mid, [-0.043, -0.22 * d.sample(), -0.134]);
                a.line(CEDAR, &[(mid, 0.016), (t2, 0.005)], 9);
                spray(a, d, t2, rad * 0.59, 1 + (n % 2));
            }
        }
    }
    for i in 0..31 {
        let t = d.sample();
        let q = at(
            8.2 - 4.9 * t,
            2.65 - 1.6 * d.sample(),
            -14.79 + 0.69 * d.spread(),
        );
        if (q[0] - 5.94).abs() < 0.45 {
            continue;
        }
        let angle = i as f32 * 2.4;
        let (s, c) = angle.sin_cos();
        petal(
            a,
            BLOOM[i % 6],
            q,
            [0.073 * c, 0.037 * s, 0.022],
            [-0.022 * s, 0.024 * c, 0.012],
            [0., 0.008, -0.013],
            true,
        );
    }
}

pub(super) fn stone(a: &mut Layers, p: P, r: P, k: f32, color: Paint) {
    a.surface(color, 30, 12, true, false, |u, v| {
        let angle = u * TAU;
        let (s, c) = angle.sin_cos();
        let ridges = 0.066 * (5. * angle + k + 0.64 * v).sin()
            + 0.053 * (3. * angle + k).cos()
            + 0.034 * (7. * angle - k).sin();
        let w = 0.008 + (PI * v).sin().max(0.).powf(0.29) * (1. + ridges);
        plus(
            p,
            [
                r[0] * (c * w + 0.19 * v),
                r[1] * (v * 2. - 1. + (0.18 * s + 0.22 * c * k.sin() + ridges) * w),
                r[2] * (-s * w + 0.083 * v),
            ],
        )
    });
}

fn herbs(a: &mut Layers, d: &mut Dabs, p: P, r: f32, flowers: bool) {
    for j in 0..11 {
        let (s, c) = (j as f32 * 2.39 + p[0]).sin_cos();
        let sz = r * (0.32 + 0.62 * d.sample());
        let q = plus(p, [0.22 * r * c, 0., 0.23 * r * s]);
        let bias = [OLIVE, TEAL, (R::Leaf, 0xb8a460), (R::Ground, 0xb4a776)][j % 4];
        petal(
            a,
            bias,
            q,
            [sz * 0.62 * c, sz, sz * 0.48 * s],
            [-sz * 0.086 * s, 0., sz * 0.086 * c],
            [sz * 0.36 * c, -sz * 0.41, sz * 0.42 * s],
            false,
        );
    }
    if !flowers {
        return;
    }
    for j in 0..4 {
        let k = d.sample() * TAU;
        let (s, c) = k.sin_cos();
        let tip = plus(
            p,
            [r * c * 0.52, r * (0.57 + 0.69 * d.sample()), r * 0.53 * s],
        );
        let elbow = plus(mix(p, tip, 0.54), [r * 0.09, -r * 0.08, -r * 0.036]);
        a.line(
            (R::Wood, 0x705439),
            &[(p, r * 0.026), (elbow, r * 0.019), (tip, r * 0.011)],
            7,
        );
        let tone = if j == 0 {
            PAPER
        } else {
            BLOOM[(d.sample() * 4.) as usize]
        };
        floret(
            a,
            tip,
            r * (0.11 + 0.07 * d.sample()),
            k,
            d.sample(),
            tone,
            true,
        );
    }
}

pub(super) fn meadow(a: &mut Layers, d: &mut Dabs, h: &dyn Fn(f32, f32) -> f32) {
    let schist = [
        (R::Rock, 0xa56964),
        (R::Rock, 0x867283),
        LICHEN,
        (R::Rock, 0x586776),
        (R::Rock, 0xb88770),
    ];
    // Exposed strata radiate out from an ochre shelf below the traveller.
    for j in 0..23 {
        let t = j as f32 / 22.;
        let x = 4.78 + t * 3.48;
        let z = -16.83 - 1.13 * t + 0.31 * (t * TAU).cos();
        let y = h(x, z);
        let k = 0.16 + 0.17 * d.sample();
        let rad = 0.21 + d.sample() * 0.19;
        stone(
            a,
            [x, y - 0.18, z],
            [rad, k + 0.174, rad * 1.35],
            t * 17.,
            schist[j % 5],
        );
        stone(
            a,
            [x - 0.057, y + 0.112, z + 0.108],
            [rad * 0.95, k * 0.42, rad * 0.93],
            t * 12.,
            if j % 4 == 0 {
                HONEY
            } else {
                (R::Ground, 0xb78b68)
            },
        );
    }
    for [x, z, r] in [
        [7.96, -15.86, 0.57],
        [8.46, -16.46, 0.42],
        [6.88, -17.94, 0.4],
        [2.25, -14.52, 0.41],
        [1.04, -12.1, 0.43],
        [2.37, -16.66, 0.32],
        [2.01, -9.6, 0.45],
        [5.3, -11.2, 0.3],
    ] {
        for j in 0..6 {
            let x = x + d.spread() * r;
            let z = z + d.spread() * r * 0.68;
            let radius = r * (0.22 + 0.45 * d.sample());
            stone(
                a,
                [x, h(x, z), z],
                [radius, radius * 0.82, radius * 0.76],
                j as f32 * 2.4,
                schist[(j + 2) % 5],
            );
        }
    }
    for [x, z, r] in [
        [7.68, -15.34, 0.64],
        [8.04, -16.12, 0.48],
        [7.12, -15.64, 0.4],
        [6.95, -17.45, 0.33],
        [5.09, -17.59, 0.46],
        [4.43, -16.75, 0.38],
        [4.94, -15.72, 0.24],
        [2.22, -15.7, 0.47],
        [2.28, -13.39, 0.38],
        [1.32, -12.21, 0.39],
        [5.21, -11.19, 0.43],
        [6.33, -12., 0.48],
    ] {
        for j in 0..11 {
            let x = x + r * d.spread() * 1.08;
            let z = z + r * d.spread() * 0.72;
            let size = r * (0.47 + 0.68 * d.sample());
            herbs(a, d, [x, h(x, z) - 0.038, z], size, j % 3 != 2);
        }
    }
    for j in 0..135 {
        let z = -18.8 + d.sample() * 12.;
        let x = if j % 2 == 0 {
            5.14 + d.sample() * 3.2
        } else {
            -0.94 + d.sample() * 3.53
        };
        if (x - 5.9).hypot(z + 16.3) < 0.89 {
            continue;
        }
        let r = 0.114 + d.sample() * 0.22;
        herbs(a, d, [x, h(x, z) - 0.042, z], r, j % 5 == 0);
    }
    // The smaller cherry on the far bank frames the path to the bridge.
    for [x, z, r] in [
        [-13.25, -4.25, 1.02],
        [-16., -0.42, 0.69],
        [-21., 15.2, 0.71],
        [5.83, 30.18, 1.27],
        [18.33, 30.24, 1.26],
        [7.9, 1.63, 0.74],
    ] {
        let p = [x, h(x, z) - 0.09, z];
        let q = plus(p, [0.25 * r, r, 0.]);
        a.line(
            BARK,
            &[
                (p, 0.162 * r),
                (q, 0.121 * r),
                (plus(q, [0.1, r, 0.]), 0.025),
            ],
            14,
        );
        for j in 0..7 {
            let (s, c) = (j as f32 * 2.4).sin_cos();
            let tip = plus(q, [r * c, r * (0.93 + 0.38 * d.spread()), r * s]);
            let bend = plus(mix(q, tip, 0.49), [r * 0.19, -0.077, 0.]);
            a.line(BARK, &[(q, 0.092 * r), (bend, 0.046 * r), (tip, 0.013)], 11);
            spray(a, d, tip, r * 0.92, j % 3);
        }
    }
}
