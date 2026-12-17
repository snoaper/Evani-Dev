//! The moon gate garden. A thin shell of pearl voussoirs sits on spires
//! of fluted basalt. The two walking surfaces keep the kit's extent.
use super::*;

const MARBLE: u32 = 0xfff1de;
const STONE: u32 = 0x938abb;
const LEAF: u32 = 0x7d9c35;
const LIME: u32 = 0xc6db4c;
const BARK: u32 = 0x493151;
const BLOSSOM: u32 = 0xe596f7;
const HAZE: u32 = LIT | 0xc7ddff;
const CLOUD: u32 = LIT | 0xfffaff;

fn wobble(f: f32) -> f32 {
    (0.56 * f.sin() + 0.29 * (f * 2.71).sin() + 0.15 * (f * 5.53).cos()).clamp(-1., 1.)
}

pub(super) fn garden(
    g: &mut Carving,
    seed: u32,
    contacts: &mut Vec<evani_world_engram::style::Contact>,
) {
    let phase = (seed % 8513) as f32 * 0.032;
    ledge(g, -13.1, -7.24, phase);
    ledge(g, -3.88, 1.14, phase + 1.09);
    gate(g, [-9.638, 0.62, 18.43], 1., contacts);
    let root = [-10.93, 0.62, 19.35];
    bough(g, root, phase);
    contacts.push(evani_world_engram::style::Contact::Trunk(root, 0.169, 2.76));
    for (i, (x, y, z, drop)) in [
        (-10.21, 0.69, 20.515, 0.46),
        (-10.018, 0.683, 20.51, 0.85),
        (-9.864, 0.66, 20.526, 1.12),
        (-9.613, 0.668, 20.534, 0.757),
        (-9.398, 0.644, 20.56, 1.229),
        (-9.139, 0.67, 20.53, 0.81),
        (-8.898, 0.642, 20.536, 0.657),
        (-8.708, 0.642, 20.5, 0.362),
        (-2.449, 0.647, 20.542, 0.55),
        (-2.218, 0.66, 20.523, 0.87),
        (-2.054, 0.69, 20.539, 1.308),
        (-1.84, 0.683, 20.523, 0.939),
        (-1.65, 0.663, 20.511, 0.776),
        (-1.479, 0.64, 20.517, 0.56),
    ]
    .into_iter()
    .enumerate()
    {
        raceme(g, [x, y, z], drop, phase + i as f32 * 2.194);
    }
    sky(g, phase);
}

fn slab(g: &mut Carving, c: u32, at: Point, size: Point, r: f32) {
    g.put(c, rounded_box(size, r, 4), at, [1.; 3]);
}

fn facet(g: &mut Carving, c: u32, a: Point, b: Point, d: Point) {
    let dst = g.0.entry(c).or_default();
    let base = dst.vertices.len() as u32;
    let [u, v, w] = normalize(cross(sub(b, a), sub(d, a)));
    for [x, y, z] in [a, b, d] {
        dst.vertices.push([x, y, z, u, v, w]);
    }
    dst.indices.extend([base, base + 1, base + 2]);
}

/// Individual mineral columns break through a continuous, undercut core.
/// Adjacent courses share a rim but wind away from each other toward the tip.
fn spire(g: &mut Carving, top: Point, radii: Point, phase: f32, remote: bool) {
    let [rx, h, rz] = radii;
    let rings = [
        (0., 0.925),
        (0.098, 1.),
        (0.275, 0.912),
        (0.382, 0.771),
        (0.59, 0.648),
        (0.724, 0.406),
        (0.882, 0.279),
        (1., 0.017),
    ];
    let count = if rx > 1. { 43 } else { 11 };
    let mut prev = Vec::new();
    for (row, (fall, ratio)) in rings.into_iter().enumerate() {
        let mut points = Vec::new();
        for j in 0..count {
            let u = j as f32 * TAU / count as f32;
            let turn = u + 0.104 * fall + 0.033 * ((j + row * 2) as f32 * 2.376 + phase).cos();
            let factor = ratio
                * (0.945
                    + 0.083 * wobble(phase + u * 5.)
                    + 0.048 * wobble(phase + row as f32 * 2.675 + j as f32 * 2.72));
            let x = (turn.cos().abs().powf(0.692) * turn.cos().signum() * factor
                + 0.143 * fall * wobble(phase + fall * 2.864))
                * rx;
            let z =
                (turn.sin().abs().powf(0.778) * turn.sin().signum() * factor - 0.086 * fall) * rz;
            let y = -(fall
                + 0.064 * (fall * PI).sin() * wobble(2. * phase + row as f32 + j as f32 * 1.73))
                * h;
            points.push(add(top, [x, y, z]));
        }
        let shades = if remote {
            [0x87a5d6, 0xacc5eb, 0x91abd9, 0x7185bb]
        } else {
            [0x675a85, 0x877aa3, 0x594e73, 0x7c6f98]
        };
        for j in 0..count {
            let n = (j + 1) % count;
            let color = shades[(j * 19 + row / 3) % 4];
            if row == 0 {
                facet(g, color, top, points[n], points[j]);
            } else {
                facet(g, color, prev[j], prev[n], points[j]);
                facet(
                    g,
                    if j % 3 == 0 {
                        shades[(j + row) % 4]
                    } else {
                        color
                    },
                    prev[n],
                    points[n],
                    points[j],
                );
            }
            if row == rings.len() - 1 {
                facet(
                    g,
                    color,
                    add(
                        top,
                        [0.143 * rx * wobble(phase + 2.864), -h * 1.023, -0.086 * rz],
                    ),
                    points[j],
                    points[n],
                );
            }
        }
        prev = points;
    }
}

fn ledge(g: &mut Carving, lo: f32, hi: f32, seed: f32) {
    let width = hi - lo;
    let x = (lo + hi) * 0.5;
    spire(
        g,
        [x, 0.487, 19.],
        [width * 0.493, 2.184, 1.496],
        seed,
        false,
    );
    for j in 0..24 {
        let f = j as f32;
        let t = f * TAU / 24.;
        let u = t.cos().abs().powf(0.593) * t.cos().signum();
        let v = t.sin().abs().powf(0.62) * t.sin().signum();
        let depth = 0.831 + 0.603 * (1. - u.abs()) + 0.352 * wobble(seed + 2.848 * f);
        spire(
            g,
            [x + u * (width * 0.5 - 0.467), 0.413, 19. + 1.051 * v],
            [0.422 + 0.068 * wobble(f + seed), depth, 0.393],
            seed + f * 2.52,
            false,
        );
    }
    slab(
        g,
        0x6a483d,
        [x, 0.384, 19.],
        [width - 0.043, 0.096, 3.015],
        0.031,
    );
    slab(
        g,
        GOLD,
        [x, 0.427, 19.],
        [width - 0.024, 0.046, 3.066],
        0.016,
    );
    slab(
        g,
        LEAF,
        [x, 0.535, 19.],
        [width - 0.137, 0.164, 2.951],
        0.079,
    );
    let divisions = (width / 0.598).round() as usize;
    let span = width / divisions as f32;
    for edge in [-1., 1.] {
        for j in 0..divisions {
            let px = lo + span * (j as f32 + 0.5);
            let z = 19. + edge * 1.389;
            slab(
                g,
                if j % 3 == 1 { PEARL } else { MARBLE },
                [px, 0.532, z],
                [span - 0.008, 0.176, 0.302],
                0.026,
            );
            slab(
                g,
                LIT | 0xffefd4,
                [px, 0.591, z + 0.147 * edge],
                [span - 0.051, 0.013, 0.012],
                0.005,
            );
        }
        for j in 0..4 {
            slab(
                g,
                MARBLE,
                [
                    x + (width * 0.5 - 0.126) * edge,
                    0.531,
                    18.07 + j as f32 * 0.62,
                ],
                [0.252, 0.178, 0.614],
                0.024,
            );
        }
        let n = if width > 5.5 { 6 } else { 5 };
        let pitch = (width - 0.208) / n as f32;
        for i in 0..n {
            let px = lo + 0.104 + (i as f32 + 0.5) * pitch;
            arch(
                g,
                [px, 0.064, 19. + edge * 1.394],
                pitch * 0.5,
                0.327,
                0.086,
                0.165,
                GOLD,
            );
        }
        for i in 0..=n {
            let px = lo + 0.104 + i as f32 * pitch;
            let p = [px, 0.296, 19. + edge * 1.478];
            jewel(g, p, 0.091, 0.149);
            slab(g, AMBER, [px, 0.098, p[2]], [0.16, 0.101, 0.121], 0.022);
            slab(g, GOLD, [px, 0.061, p[2]], [0.175, 0.041, 0.134], 0.016);
            slab(g, MARBLE, [px, 0.028, p[2]], [0.136, 0.032, 0.126], 0.009);
        }
    }
    for j in 0..94 {
        let i = j as f32;
        let p = [
            lo + 0.128 + i * (width - 0.256) / 93.,
            0.608,
            20.224 + 0.137 * wobble(i * 2.79 + seed),
        ];
        let h = 0.108 + 0.066 * wobble(i * 1.47 + seed);
        for b in 0..3 {
            let dx = (b as f32 - 1.) * 0.052 + 0.039 * wobble(i * 1.465 + seed);
            leaf(
                g,
                if (j + b) % 3 == 0 { LIME } else { LEAF },
                p,
                [dx, h * (1. - 0.269 * b as f32), 0.036 * b as f32],
                0.024,
            );
        }
        if j % 5 == 1 {
            daisy(g, p, 0.052 + 0.021 * wobble(i + seed), seed + i);
        }
    }
    for j in 0..44 {
        let i = j as f32;
        let p = [
            lo + 0.176 + i * (width - 0.352) / 43.,
            0.607,
            17.796 + 0.112 * wobble(2.84 * i + seed),
        ];
        if j % 4 == 0 {
            daisy(g, p, 0.095 + 0.025 * wobble(i * 3.732), i);
        }
        for b in 0..4 {
            leaf(
                g,
                if b % 2 == 0 { LIME } else { LEAF },
                p,
                [
                    0.145 * wobble(i + b as f32),
                    0.127 + 0.068 * wobble(i * 3.34 + b as f32),
                    0.05,
                ],
                0.053,
            );
        }
    }
}

fn jewel(g: &mut Carving, center: Point, w: f32, h: f32) {
    let [x, y, z] = center;
    for s in [-1.0_f32, 1.] {
        for (c, q, d) in [
            (AMBER, 1., 0.),
            (GOLD, 0.892, 0.016),
            (VIOLET, 0.57, 0.031),
            (LILAC, 0.4, 0.046),
        ] {
            let sides = [
                [x + w * q, y, z + s * d],
                [x, y + h * q, z + s * d],
                [x - w * q, y, z + s * d],
                [x, y - h * q, z + s * d],
            ];
            for i in 0..4 {
                let a = sides[i];
                let b = sides[(i + 1) % 4];
                let apex = [x, y + 0.026 * q, z + s * (d + 0.026 * q)];
                if s > 0. {
                    facet(g, c, apex, a, b);
                } else {
                    facet(g, c, apex, b, a);
                }
            }
        }
    }
}

/// A curved stone intrados with separate mouldings on both elevations.
fn arch(g: &mut Carving, center: Point, rx: f32, h: f32, width: f32, depth: f32, color: u32) {
    let pt = |t: f32, r: f32, z: f32| add(center, [(rx + r) * t.cos(), (h + r) * t.sin(), z]);
    let n = 64;
    let edge = [
        (-0.5, -0.386),
        (-0.42, -0.50),
        (0.42, -0.50),
        (0.5, -0.386),
        (0.5, 0.386),
        (0.42, 0.50),
        (-0.42, 0.50),
        (-0.5, 0.386),
    ];
    for i in 0..n {
        let a = i as f32 * PI / n as f32;
        let b = (i + 1) as f32 * PI / n as f32;
        for j in 0..8 {
            let (r, z) = edge[j];
            let (u, v) = edge[(j + 1) % 8];
            let a0 = pt(a, r * width, z * depth);
            let a1 = pt(a, u * width, v * depth);
            let b0 = pt(b, r * width, z * depth);
            let b1 = pt(b, u * width, v * depth);
            let c = if j == 7 {
                AMBER
            } else if j == 0 || j == 6 {
                GOLD
            } else {
                color
            };
            facet(g, c, a0, b0, a1);
            facet(g, c, b0, b1, a1);
        }
    }
    for s in [-1.0_f32, 1.] {
        for (r, dr, c) in [
            (-0.42, 0.092, AMBER),
            (-0.296, 0.093, GOLD),
            (-0.233, 0.035, LIGHT),
            (0.36, 0.086, GOLD),
            (0.433, 0.032, LIGHT),
        ] {
            let curve: Vec<_> = (0..=17)
                .map(|i| {
                    (
                        pt(PI * i as f32 / 17., r * width, s * depth * 0.515),
                        width * dr,
                    )
                })
                .collect();
            g.bead(c, &curve);
        }
    }
}

fn gate(
    g: &mut Carving,
    base: Point,
    scale: f32,
    contacts: &mut Vec<evani_world_engram::style::Contact>,
) {
    let mut stone = Carving::default();
    let height = 2.078;
    let radius = 0.865;
    for s in [-1.0_f32, 1.] {
        let x = radius * s;
        contacts.push(evani_world_engram::style::Contact::Trunk(
            add(base, [x * scale, 0., 0.]),
            0.32 * scale,
            height * scale,
        ));
        for (c, y, w, h) in [
            (STONE, 0.061, 0.64, 0.122),
            (MARBLE, 0.184, 0.546, 0.142),
            (GOLD, 0.286, 0.502, 0.066),
            (AMBER, 1.952, 0.453, 0.056),
            (GOLD, 2.016, 0.498, 0.079),
            (MARBLE, 2.098, 0.574, 0.095),
        ] {
            slab(&mut stone, c, [x, y, 0.], [w, h, w], 0.027);
        }
        stone.put(
            MARBLE,
            lathe(
                &[
                    [0.221, 0.282],
                    [0.213, 0.363],
                    [0.177, 0.412],
                    [0.166, 1.684],
                    [0.183, 1.86],
                    [0.218, 1.945],
                ],
                32,
            ),
            [x, 0., 0.],
            [1.; 3],
        );
        for i in 0..12 {
            let (sn, cs) = (TAU * i as f32 / 12.).sin_cos();
            let at = |y, r| [x + r * sn, y, r * cs];
            stone.bead(
                if i % 3 == 0 { GOLD } else { PEARL },
                &[
                    (at(0.355, 0.204), 0.018),
                    (at(0.464, 0.171), 0.014),
                    (at(1.71, 0.161), 0.011),
                    (at(1.893, 0.192), 0.015),
                ],
            );
        }
        jewel(&mut stone, [x, 1.794, 0.199], 0.148, 0.268);
        jewel(&mut stone, [x, 0.389, 0.211], 0.12, 0.204);
    }
    arch(
        &mut stone,
        [0., height, 0.],
        radius,
        1.022,
        0.374,
        0.447,
        MARBLE,
    );
    jewel(&mut stone, [0., 3.128, 0.221], 0.153, 0.29);
    for s in [-1.0_f32, 1.] {
        let band: Vec<_> = (0..=20)
            .map(|i| {
                let t = PI * i as f32 / 20.;
                (
                    [0.858 * t.cos(), height + 1.073 * t.sin(), s * 0.225],
                    0.014,
                )
            })
            .collect();
        stone.bead(GOLD, &band);
    }
    for (c, m) in stone.0 {
        g.put(c, m, base, [scale; 3]);
    }
}

/// A keeled petal with an arched spine. Triangular sides meet at a point.
fn leaf(g: &mut Carving, c: u32, at: Point, axis: Point, width: f32) {
    let side = normalize([-axis[1], axis[0], 0.]);
    let depth = normalize(cross(axis, side));
    let mut previous = [at; 4];
    for j in 1..=7 {
        let f = j as f32 / 7.;
        let reach = (PI * f).sin().max(0.).powf(0.72) * width;
        let mid = add(add(at, mul(axis, f)), mul(depth, width * 0.53 * f * f));
        let current = [
            add(mid, mul(side, reach)),
            add(mid, mul(depth, reach * 0.45)),
            add(mid, mul(side, -reach)),
            sub(mid, mul(depth, reach * 0.213)),
        ];
        for i in 0..4 {
            let n = (i + 1) % 4;
            if j > 1 {
                facet(g, c, previous[i], previous[n], current[i]);
            }
            if j < 7 {
                facet(g, c, current[i], previous[n], current[n]);
            }
        }
        previous = current;
    }
}

fn daisy(g: &mut Carving, p: Point, r: f32, phase: f32) {
    let q = add(p, [r * 0.516 * phase.sin(), 2.687 * r, 0.]);
    g.bead(
        LEAF,
        &[
            (p, 0.106 * r),
            (add(between(p, q, 0.46), [0.01, 0., 0.]), 0.073 * r),
            (q, 0.067 * r),
        ],
    );
    for j in 0..8 {
        let (s, c) = (j as f32 * TAU / 8. + phase).sin_cos();
        leaf(
            g,
            if j % 3 == 1 { PEARL } else { CLOUD },
            q,
            [r * c, r * s * 0.84, 0.034 * s],
            r * 0.288,
        );
    }
    g.ball(
        GOLD,
        add(q, [0., 0., r * 0.109]),
        [r * 0.315, r * 0.326, r * 0.28],
    );
}

/// Pendant sprays grow from a horizontal vine and become smaller, darker
/// and more tightly folded towards the pendulous tip of each raceme.
fn raceme(g: &mut Carving, start: Point, h: f32, phase: f32) {
    let pos = |t: f32| {
        add(
            start,
            [
                0.07 * (t * 3. + phase).sin(),
                -h * t,
                0.12 + 0.03 * (phase + t * 6.).cos(),
            ],
        )
    };
    g.bead(
        BARK,
        &[
            (add(start, [0., 0.023, -0.209]), 0.021),
            (pos(0.), 0.019),
            (pos(0.319), 0.014),
            (pos(0.726), 0.008),
            (pos(0.939), 0.003),
        ],
    );
    for j in 0..5 {
        let (s, c) = (phase + TAU * j as f32 / 5.).sin_cos();
        leaf(
            g,
            if j % 2 == 0 { LEAF } else { LIME },
            pos(0.),
            [0.174 * c, 0.084 * s, 0.103 * s],
            0.044,
        );
    }
    let count = (h * 12.).round() as usize + 4;
    for i in 0..count {
        let t = i as f32 / count as f32;
        let f = i as f32;
        let scale = (1. - 0.62 * t * t) * (0.93 + 0.128 * wobble(f + phase));
        let p = pos(t);
        for j in 0..3 {
            let (s, c) = (2.0944 * j as f32 + f * 2.35 + phase).sin_cos();
            let d = mul([0.139 * c, -0.115 - 0.033 * t, 0.104 * s], scale);
            let hue = if s < -0.116 {
                0x562680
            } else if (j + i) % 3 == 0 {
                BLOSSOM
            } else if i % 2 == 0 {
                LILAC
            } else {
                0xb659e1
            };
            leaf(g, hue, p, d, 0.05 * scale);
            let q = add(p, mul(d, 0.23));
            leaf(
                g,
                if j % 2 == 0 { VIOLET } else { 0x8437b1 },
                q,
                mul([0.094 * c, -0.146, 0.089 * s], scale),
                0.038 * scale,
            );
            if s > 0.477 {
                leaf(
                    g,
                    LIT | 0xfab9ff,
                    add(p, [0.018 * c, 0.008, 0.039 * scale]),
                    mul([0.072 * c, -0.076, 0.084 * s], scale),
                    0.014 * scale,
                );
            }
        }
    }
}

fn bough(g: &mut Carving, p: Point, phase: f32) {
    let at = |x, y, z| add(p, [x, y, z]);
    g.bead(
        BARK,
        &[
            (p, 0.169),
            (at(-0.203, 1.129, -0.064), 0.143),
            (at(0.024, 2.073, -0.147), 0.113),
            (at(0.387, 2.762, -0.127), 0.092),
            (at(1.558, 3.271, -0.087), 0.038),
            (at(2.545, 3.177, -0.078), 0.008),
        ],
    );
    for j in 0..11 {
        let f = j as f32;
        let a = if j < 6 {
            between(at(0.387, 2.762, -0.127), at(1.558, 3.271, -0.087), f / 6.)
        } else {
            between(
                at(1.558, 3.271, -0.087),
                at(2.545, 3.177, -0.078),
                (f - 6.) / 4.,
            )
        };
        let b = at(
            0.341 + 0.217 * f,
            3.065 + 0.388 * wobble(f * 3.1 + phase),
            0.064 * wobble(f + phase),
        );
        g.bead(
            BARK,
            &[(a, 0.054), (between(a, b, 0.44), 0.029), (b, 0.008)],
        );
        for k in 0..12 {
            let ang = k as f32 * 2.4 + f;
            let (s, c) = ang.sin_cos();
            let q = add(b, [0.229 * s, 0.193 * c, 0.108 * ang.sin()]);
            leaf(
                g,
                if k % 2 == 0 { 0x562680 } else { VIOLET },
                b,
                sub(q, b),
                0.087,
            );
            let v = mul([0.173 * s, 0.118 * c, 0.075], 1. + 0.26 * wobble(f + ang));
            leaf(g, if k % 2 == 0 { VIOLET } else { LILAC }, q, v, 0.077);
            leaf(
                g,
                if k % 3 == 2 { BLOSSOM } else { 0x974ccd },
                add(q, [0., 0.038, 0.017]),
                [0.123 * c, -0.108 * s, 0.124],
                0.065,
            );
        }
        if j == 3 || j >= 7 {
            raceme(
                g,
                b,
                0.548 + 0.654 * (0.56 + 0.442 * wobble(phase + f * 2.191)),
                phase + f,
            );
        }
    }
    for i in 0..14 {
        let n = i as f32;
        let q = at(0.176 * n, 0.005, 0.167 * wobble(phase + n * 3.731));
        for j in 0..11 {
            let (sn, cs) = (j as f32 * 2.4 + n + phase).sin_cos();
            let r = add(q, [0.164 * sn, 0.159 + 0.066 * cs, 0.14 * cs]);
            leaf(g, 0x562680, q, sub(r, q), 0.067);
            leaf(
                g,
                if j % 2 == 0 { VIOLET } else { 0x9741cc },
                r,
                [0.159 * sn, 0.131 * cs, 0.117],
                0.079,
            );
            if j == 2 || j == 4 {
                daisy(g, r, 0.054, n);
            }
        }
    }
}

fn hanging_island(g: &mut Carving, top: Point, r: f32, phase: f32, ruin: bool) {
    let pt = |x, y, z| add(top, mul([x, y, z], r));
    spire(
        g,
        pt(0., -0.017, 0.),
        mul([1., 1.129, 0.691], r),
        phase,
        true,
    );
    g.ball(0xc5d77f, top, mul([1.028, 0.051, 0.741], r));
    for j in 0..15 {
        let f = j as f32;
        let (s, c) = (TAU * f / 15.).sin_cos();
        let q = pt(c * 0.756, -0.052, s * 0.497);
        let h = 0.507 + 0.274 * wobble(f + phase);
        spire(g, q, mul([0.187, h, 0.141], r), phase + 3.1 * f, true);
        for b in 0..3 {
            let d = b as f32;
            let stem = pt(0.884 * c, 0.023, 0.55 * s);
            leaf(
                g,
                if b == 1 { LIME } else { LEAF },
                stem,
                mul(
                    [
                        0.055 * (d - 1.),
                        0.084 + 0.042 * wobble(phase + f + d),
                        0.037,
                    ],
                    r,
                ),
                r * 0.019,
            );
        }
        if j % 3 == 0 {
            daisy(g, pt(c * 0.842, 0.017, s * 0.47), r * 0.036, phase + f);
        }
    }
    for i in 0..6 {
        let n = i as f32;
        let q = pt(
            0.049 * n - 0.157,
            -0.012 + 0.017 * n.sin(),
            0.68 + 0.021 * n.cos(),
        );
        let h = 1.441 + 0.321 * wobble(phase + n * 3.95);
        g.form(
            if i == 2 || i == 5 { CLOUD } else { 0x9cebff },
            &[
                station(q, 0.023 * r, 0.012 * r),
                station(add(q, mul([0.014, -0.132, 0.058], r)), 0.03 * r, 0.021 * r),
                station(add(q, mul([0.027, -0.426, 0.069], r)), 0.016 * r, 0.012 * r),
                station(add(q, mul([0.036, -h, 0.076], r)), 0.002 * r, 0.002 * r),
            ],
        );
    }
    if ruin {
        // This miniature gate belongs to a suspended island above the player.
        gate(g, pt(0.113, 0.023, -0.082), r * 0.267, &mut Vec::new());
        for (u, height) in [
            (-0.541, 0.301),
            (-0.39, 0.214),
            (0.513, 0.272),
            (0.729, 0.192),
        ] {
            g.put(
                MARBLE,
                lathe(
                    &[
                        [0.061, 0.],
                        [0.054, 0.031],
                        [0.043, 0.056],
                        [0.039, height - 0.042],
                        [0.054, height],
                    ],
                    16,
                ),
                pt(u, 0.025, 0.048),
                [r; 3],
            );
        }
    }
    for i in 0..5 {
        let n = i as f32;
        let h = 0.238 + 0.105 * wobble(phase + n * 3.85);
        let root = pt(
            if ruin {
                -0.757 + 0.057 * n
            } else {
                -0.594 + 0.108 * n
            },
            0.02,
            -0.159,
        );
        let crown = add(root, mul([0.032 * n.sin(), h, 0.], r));
        g.bead(
            0x655677,
            &[
                (root, 0.023 * r),
                (between(root, crown, 0.606), 0.016 * r),
                (crown, 0.008 * r),
            ],
        );
        for j in 0..7 {
            let m = j as f32;
            let p = add(
                crown,
                mul(
                    [
                        0.091 * (3.46 * m + n).cos(),
                        0.053 * (2.45 * m).sin(),
                        0.067 * (m + n).sin(),
                    ],
                    r,
                ),
            );
            g.ball(
                if j % 3 == 1 { LILAC } else { 0xa07aca },
                p,
                mul([0.073, 0.063, 0.071], r),
            );
        }
    }
}

fn sky(g: &mut Carving, phase: f32) {
    hanging_island(g, [0.884, 3.717, 12.493], 2.362, phase + 0.1, true);
    hanging_island(g, [-4.432, 0.977, 10.971], 1.514, phase + 0.62, false);
    hanging_island(g, [-10.641, 1.477, 11.741], 1.166, phase + 1.12, false);
    hanging_island(g, [-1.714, 0.204, 14.57], 0.776, phase + 2.01, false);
    // Cloud fields have separate sunlit crowns and cool cores. The breaks
    // between rows reveal the waterfalls and the mist over the river.
    for (x, y, z, width, height, count) in [
        (-5.691, -0.766, 16.438, 6.772, 1.039, 21),
        (-7.029, -0.409, 13.835, 8.562, 1.086, 24),
        (-5.264, -0.067, 10.284, 13.491, 1.154, 26),
        (-10.355, 1.494, 8.062, 6.85, 1.234, 17),
        (1.509, 1.172, 9.671, 6.091, 1.316, 19),
        (1.181, 3.527, 6.442, 5.673, 1.746, 14),
        (-5.724, -0.816, 21.32, 4.267, 0.571, 14),
    ] {
        for i in 0..count {
            let f = i as f32 / (count - 1) as f32;
            let a = phase + 3.411 * i as f32 + z;
            let p = [
                x + (f - 0.5) * width,
                y + 0.183 * height * wobble(a),
                z + 0.256 * wobble(a + 2.),
            ];
            let h = height * (0.438 + 0.23 * wobble(a * 0.918) + 0.171 * (f * PI).sin());
            let w = width / count as f32 * 1.52;
            g.ball(HAZE, p, [w, h, 0.701 * w]);
            for j in 0..4 {
                let b = j as f32 * 2.347;
                let q = add(
                    p,
                    [
                        0.497 * w * b.cos(),
                        h * (0.525 + 0.214 * b.sin()),
                        0.294 * w * (a + b).sin(),
                    ],
                );
                let d = 0.429 + 0.156 * wobble(a + b);
                g.ball(
                    if j == 2 { LIT | 0xe6ecff } else { CLOUD },
                    q,
                    [w * d, h * d * 1.148, w * d * 0.826],
                );
            }
        }
    }
}
