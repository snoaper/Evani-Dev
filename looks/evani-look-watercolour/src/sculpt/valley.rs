//! A stepped, partly ruined cloister and the hillsides of the river town.
use super::flowering::stone;
use super::*;

const PINE: Paint = (R::Leaf, 0x245d5a);
const PEWTER: Paint = (R::Rock, 0x717b75);
const LIMESTONE: Paint = (R::Wall, 0xbea987);
const SLATE: Paint = (R::Glass, 0x35636c);

fn cypress(a: &mut Layers, d: &mut Dabs, p: P, h: f32) {
    let shift = d.spread() * 0.055;
    let r = h * (0.072 + 0.047 * d.sample());
    let phase = d.sample() * TAU;
    a.line(
        CEDAR,
        &[(p, 0.024 * h), (plus(p, [0., h * 0.46, 0.]), 0.014 * h)],
        8,
    );
    let col = [TEAL, PINE, (R::Leaf, 0x53796e), (R::Leaf, 0x374f47)][(d.sample() * 4.) as usize];
    a.surface(col, 16, 19, true, false, |u, v| {
        let k = TAU * u;
        let (s, c) = k.sin_cos();
        let ripple = 1.
            + 0.106 * (5. * k + phase + 8. * v).cos()
            + 0.086 * (k * 3. + phase - 18. * v).cos()
            + 0.075 * (36. * v + c).sin();
        let w = r * (0.01 + (PI * v).sin().max(0.).powf(0.56)) * (1.31 - 0.75 * v) * ripple;
        plus(
            p,
            [
                w * c + h * shift * v * v,
                h * (0.128 + 0.872 * v) + 0.04 * w * s,
                -w * s,
            ],
        )
    });
    for i in 0..5 {
        let k = i as f32 * 2.4 + phase;
        let (s, c) = k.sin_cos();
        let y = 0.26 + 0.093 * i as f32;
        let x = h * shift * y * y;
        a.line(
            if i == 2 { PINE } else { col },
            &[
                (plus(p, [x, h * y, 0.]), r * 0.39),
                (
                    plus(p, [x + r * c * 0.82, h * (y + 0.067), r * s * 0.82]),
                    r * 0.374,
                ),
                (
                    plus(p, [x + r * c * 0.94, h * (y + 0.23), r * s * 0.94]),
                    r * 0.02,
                ),
            ],
            7,
        );
    }
}

fn bell_tower(a: &mut Layers, [x, y, z]: P, r: f32, h: f32, roof: bool) {
    let base = [x, y, z];
    a.turn(
        PEWTER,
        base,
        &[
            [1.12, -0.5],
            [1.09, 0.07],
            [0.92, 0.101],
            [0.91, 0.67],
            [1.07, 0.7],
            [1.07, 0.729],
            [0.72, 0.74],
            [0.71, 0.93],
            [0.99, 0.96],
            [0.99, 1.],
            [0.002, 1.],
        ],
        [r, h, r],
    );
    for i in 0..8 {
        let (s, c) = (i as f32 * TAU / 8.).sin_cos();
        let pt = [x + r * 0.74 * c, y + h * 0.83, z + r * 0.74 * s];
        a.line(
            LIMESTONE,
            &[
                ([pt[0], y + 0.717 * h, pt[2]], r * 0.146),
                ([pt[0], y + 0.965 * h, pt[2]], r * 0.108),
            ],
            10,
        );
        let lip = [x + r * 0.87 * c, y + h * 0.99, z + r * 0.87 * s];
        a.block(PEWTER, lip, [0.31 * r, r * 0.55, r * 0.31], r * 0.034);
    }
    if roof {
        a.turn(
            SLATE,
            [x, y + h, z],
            &[
                [1.14, 0.],
                [1.09, 0.17],
                [0.81, 0.36],
                [0.39, 1.17],
                [0.072, 2.184],
                [0.018, 2.34],
            ],
            [r, r, r],
        );
        a.line(
            HONEY,
            &[
                ([x, y + h + 1.96 * r, z], 0.064 * r),
                ([x, y + h + 2.86 * r, z], 0.024 * r),
            ],
            9,
        );
    }
}

fn cloister(
    a: &mut Layers,
    p: P,
    pitch: f32,
    count: usize,
    contacts: &mut Vec<evani_world_engram::style::Contact>,
) {
    let [x, y, z] = p;
    let radius = pitch * 0.5;
    let rise = radius * 0.926;
    for i in 0..=count {
        let xx = x - pitch * i as f32;
        for (paint, center, size, bevel) in [
            (
                PEWTER,
                [xx, 0.5 * y - 0.21, z],
                [0.23 * pitch, y + 0.42, 0.31 * pitch],
                0.064,
            ),
            (
                LIMESTONE,
                [xx, y, z],
                [0.31 * pitch, 0.112 * pitch, 0.35 * pitch],
                0.041,
            ),
        ] {
            a.block(paint, center, size, bevel);
            contacts.push(evani_world_engram::style::Contact::Block(center, size));
        }
        if i == count {
            break;
        }
        for j in 0..13 {
            let tone = if j % 4 == 0 { LIMESTONE } else { PEWTER };
            let span = |u: f32, t: f32, d: f32| {
                let k = PI * (j as f32 + u) / 13.;
                [
                    xx - radius + radius * k.cos() * (0.811 + 0.19 * t),
                    y + rise * k.sin() * (0.82 + 0.22 * t),
                    z + d * 0.129 * pitch,
                ]
            };
            for side in [-1., 1.] {
                a.surface(tone, 4, 2, false, true, |u, v| span(u, v, side));
            }
            for side in [0., 1.] {
                a.surface(tone, 4, 2, false, true, |u, v| span(u, side, v * 2. - 1.));
            }
        }
        let deck = [xx - radius, y + rise + 0.127, z];
        a.block(PEWTER, deck, [pitch, 0.28, 0.295 * pitch], 0.045);
        a.block(
            LIMESTONE,
            plus(deck, [0., 0.177, 0.]),
            [pitch, 0.107, pitch * 0.329],
            0.038,
        );
    }
}

pub(super) fn hill_town(
    a: &mut Layers,
    d: &mut Dabs,
    h: &dyn Fn(f32, f32) -> f32,
    contacts: &mut Vec<evani_world_engram::style::Contact>,
) {
    // Keep the walk up from the landing open. The shelves sit west of the
    // switchback, some way behind the existing waterfall.
    let colors = [
        (R::Rock, 0x9a8885),
        (R::Rock, 0xcd9486),
        (R::Rock, 0x667e7b),
        (R::Rock, 0x668483),
    ];
    for j in 0..31 {
        let t = j as f32 / 38.;
        let x = -23.7 - 24.7 * t;
        let z = 12.52 + t * 9.41 + 0.95 * d.spread();
        let top = 1.89 + 3.38 * t + 0.48 * (t * 8.).sin() + 0.26 * d.spread();
        let radius = 1.16 + 0.75 * d.sample();
        if x < -31. {
            contacts.push(evani_world_engram::style::Contact::Block(
                [x, top * 0.36, z],
                [1.82 * radius, top * 1.31, 5.51],
            ));
        }
        stone(
            a,
            [x, top * 0.36, z],
            [radius, top * 0.656, 3.05],
            t * 15.,
            colors[j % 4],
        );
        stone(
            a,
            [x, top - 0.16, z],
            [1.39, 0.44, 2.46],
            t * 13.,
            (R::Leaf, 0x7d8f6c),
        );
        let tree = 0.65 + 1.34 * d.sample();
        cypress(a, d, [x, top - 0.28, z - 1.64], tree);
    }
    cloister(a, [-23.89, 2.84, 14.61], 2.42, 3, contacts);
    cloister(a, [-31.15, 4.52, 18.16], 3.84, 2, contacts);
    cloister(a, [-37.88, 5.74, 21.64], 3.37, 2, contacts);
    for (x, y, z, r, top, spire) in [
        (-23.97, 1.2, 14.65, 0.42, 4.92, false),
        (-28.76, 1.4, 14.65, 0.53, 5.38, false),
        (-31.14, 2., 18.1, 0.69, 6.52, false),
        (-35.03, 2.25, 18.1, 0.49, 6.79, false),
        (-38.54, 2.2, 21.3, 1.03, 7.44, true),
        (-40.72, 2.42, 21.48, 0.71, 7.31, false),
        (-42.13, 3.04, 21.72, 0.53, 7.02, true),
        (-42.605, 3.66, 23.441, 0.82, 7.38, false),
    ] {
        bell_tower(a, [x, y, z], r, top - y, spire);
        contacts.push(evani_world_engram::style::Contact::Trunk(
            [x, y, z],
            r,
            top - y,
        ));
    }
    for [cx, cz, count, spread, size] in [
        [-26.1, 10.6, 15., 4.2, 2.4],
        [-14., 6.6, 13., 1.62, 1.93],
        [-17., 10.4, 12., 1.3, 1.77],
        [-27.1, 27.7, 36., 6.54, 2.85],
        [-11.46, 35.8, 24., 5.36, 1.92],
        [-2.2, 42.7, 35., 6.2, 2.1],
        [-34., 42., 24., 3.8, 2.54],
        [2.3, 7.3, 15., 1.9, 1.85],
        [8.93, 6.32, 11., 1.57, 1.51],
        [-0.67, -1.76, 5., 0.621, 2.28],
        [-14.28, -2.16, 4., 0.52, 1.9],
        [-15., -0.43, 5., 0.93, 1.74],
    ] {
        for _ in 0..(count as usize) {
            let x = cx + spread * d.spread();
            let z = cz + spread * d.spread() * 0.54;
            let height = size * (0.43 + 0.71 * d.sample());
            let root = [x, h(x, z) - 0.07, z];
            cypress(a, d, root, height);
            if x < -31. || z > 39. {
                contacts.push(evani_world_engram::style::Contact::Trunk(
                    root,
                    0.041 * height,
                    height,
                ));
            }
        }
    }
}

pub(super) fn watercourse(a: &mut Layers, w: &Definition, h: &dyn Fn(f32, f32) -> f32) {
    // A ribbon upstream of the stepping stones with nested sandy edges
    // and interrupted glints. Follow the actual terrain on either bank.
    for (start, end, half) in [(3.12, 16.7, 1.57), (28.89, 50.03, 2.34)] {
        let bank = |side: f32, t: f32| {
            let z = start + t * (end - start);
            let width = half * (0.88 + 0.11 * (z * 0.91).cos() + 0.087 * (z * 1.17).sin());
            let center = if z > 28. {
                -7. - (z - 28.) * 0.51 + 2.66 * ((z - 28.) * 0.47).sin()
            } else {
                -6.77 + 1.97 * ((z - 3.) * 0.51).sin()
            };
            let x = w.river.warp(center + width * side, z);
            [x, h(x, z) + 0.053, z]
        };
        a.surface((R::Water, 0x85c2c3), 22, 254, false, true, |u, v| {
            bank(1. - u * 2., v)
        });
        for s in [-1., 1.] {
            a.surface((R::Wall, 0xeccba7), 3, 254, false, true, |u, v| {
                bank(s * (1. + u * 0.158), v)
            });
        }
        for i in 0..47 {
            let k = i as f32;
            let t = k / 48.;
            let u = (k * 2.664).sin() * 0.83;
            let mut q = bank(u, t);
            let mut b = bank(u + 0.26, t + 0.003);
            q[1] += 0.026;
            b[1] += 0.026;
            a.line(PAPER, &[(q, 0.029), (b, 0.013)], 7);
        }
    }
}
