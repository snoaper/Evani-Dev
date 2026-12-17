//! Roof additions share the house below. Make a complete upper storey
//! with a side-facing dormer, a lookout, or a flowered gallery. Each
//! assembly is built in source coordinates, before the wall fit.
use super::{MeshId, Parts, Role as R};
use evani_world_engram::style::{beam, block, place, transform};
use std::f32::consts::TAU;

pub(super) fn build(style: &str, width: f32, cut: usize) -> Parts {
    if style == "WK08" {
        return block_lodge(width, cut);
    }
    let toon = style == "WK01";
    let mist = style == "WK22";
    let eave = if toon {
        2.86
    } else if width > 5.6 {
        4.2
    } else {
        2.69
    };
    let mut parts = vec![];
    let o = &mut parts;
    let rim = if mist {
        R::Ink
    } else if style == "WK14" {
        R::Glass
    } else {
        R::Trim
    };
    let wood = if mist { R::Ink } else { R::Wood };
    let cover = if style == "WK14" { R::Glass } else { R::Roof };
    let side = if cut == 0 { -1. } else { 1. };
    let tint = if mist { 0.283 } else { 0.83 };
    if cut == 0 {
        // A lookout on the left shoulder: a jam-pot cupola, an eight
        // pointed crown, a dovecote or a tall narrow bell chamber.
        let x = -width * 0.326;
        let z = -0.739;
        let y = eave
            + if mist {
                2.736
            } else if style == "WK04" {
                2.523
            } else {
                2.148
            };
        let shape = if toon {
            MeshId::CYLINDER
        } else {
            MeshId::BEVEL_CUBE
        };
        let a = if mist { 0.91 } else { 1.263 };
        place(
            o,
            shape,
            R::Wall,
            [x, (y + eave - 0.246) * 0.5, z],
            [a, y - eave + 0.246, a],
            0.974,
        );
        for (dy, rise, c) in [
            (-1.164, 0.112, wood),
            (-0.109, 0.153, wood),
            (0., 0.116, rim),
        ] {
            place(o, shape, c, [x, y + dy, z], [a + 0.18, rise, a + 0.182], 1.);
        }
        for k in 0..4 {
            let start = o.len();
            let d = a * 0.5;
            let pillar = if toon {
                MeshId::SPHERE
            } else {
                MeshId::BEVEL_CUBE
            };
            let w = a * 0.51;
            place(o, pillar, wood, [0., -0.61, d], [w, 0.874, 0.179], 1.);
            place(
                o,
                pillar,
                R::Glow,
                [0., -0.617, d + 0.072],
                [w - 0.113, 0.723, 0.135],
                tint,
            );
            block(o, wood, [0., -0.607, d + 0.148], [0.051, 0.736, 0.041]);
            block(o, wood, [0., -0.639, d + 0.143], [w - 0.103, 0.051, 0.059]);
            transform(&mut o[start..], [x, y, z], k as f32 * TAU / 4., 1.);
        }
        let rise = if toon {
            0.935
        } else if style == "WK14" {
            1.027
        } else {
            1.903
        };
        let shape = if toon { MeshId::DOME } else { MeshId::CONE };
        place(
            o,
            shape,
            cover,
            [x, if toon { y + 0.032 } else { y + rise * 0.5 }, z],
            [a * 1.737, rise * if toon { 2. } else { 1. }, a * 1.736],
            1.103,
        );
        for j in 0..8 {
            let (s, c) = (j as f32 * TAU / 8.).sin_cos();
            if toon {
                place(
                    o,
                    MeshId::LOW_SPHERE,
                    cover,
                    [x + a * 0.768 * c, y + 0.063, z + a * 0.764 * s],
                    [0.502, 0.263, 0.521],
                    0.934,
                );
            } else {
                beam(
                    o,
                    rim,
                    [x + a * 0.864 * c, y, z + a * 0.864 * s],
                    [x, y + rise + 0.046, z],
                    0.061,
                    0.062,
                );
            }
        }
        place(
            o,
            MeshId::SPHERE,
            rim,
            [x, y + rise + 0.04, z],
            [0.24; 3],
            1.31,
        );
        if !toon {
            beam(
                o,
                rim,
                [x, y + rise, z],
                [x, y + rise + 0.639, z],
                0.042,
                0.041,
            );
            for k in 0..6 {
                let u = k as f32;
                let l = 0.403 - 0.056 * u;
                block(
                    o,
                    if mist { R::Ink } else { R::Accent },
                    [
                        x + 0.051 + u * 0.1,
                        y + rise + 0.402 + 0.047 * (u * 1.33).sin(),
                        z + 0.069 * u.sin(),
                    ],
                    [0.107, l, 0.076],
                );
            }
        }
    } else {
        // The transverse gable faces out over the side lane. A
        // glazed oriel and cross beams carry the ridge out of the main slope.
        let start = o.len();
        let base = eave + 0.044;
        let face = width * 0.491;
        let y = base + 1.013;
        let z = face - 0.916;
        block(o, R::Wall, [0., base + 0.46, z], [1.658, 1.141, 1.832]);
        for k in 0..8 {
            let t = k as f32 / 8.;
            block(
                o,
                R::Wall,
                [0., y + t * 0.827, z],
                [1.685 * (1. - t), 0.136, 1.826],
            );
        }
        for d in [-1., 1.] {
            beam(
                o,
                cover,
                [d * 1.099, y - 0.083, z],
                [0., y + 0.898, z],
                2.332,
                0.179,
            );
            beam(
                o,
                rim,
                [d * 1.102, y - 0.12, face + 0.26],
                [0., y + 0.878, face + 0.26],
                0.109,
                0.135,
            );
            block(
                o,
                wood,
                [d * 0.669, base + 0.454, face],
                [0.105, 1.172, 0.151],
            );
        }
        block(o, wood, [0., base + 0.543, face], [1.031, 0.963, 0.152]);
        block(
            o,
            R::Glow,
            [0., base + 0.548, face + 0.085],
            [0.856, 0.811, 0.052],
        );
        for n in -1..=1 {
            block(
                o,
                wood,
                [n as f32 * 0.22, base + 0.546, face + 0.121],
                [0.046, 0.804, 0.063],
            );
        }
        block(
            o,
            wood,
            [0., base + 0.582, face + 0.128],
            [0.92, 0.064, 0.059],
        );
        balcony(o, base, face, wood, rim, style);
        transform(&mut o[start..], [0.; 3], side * TAU * 0.25, 1.);
    }

    // Shops face the street with projecting upper galleries. Smaller
    // cottages get rows of shaped corbels under the side eaves.
    if eave > 3.5 {
        let start = o.len();
        balcony(o, 2.658, 1.771, wood, rim, style);
        transform(&mut o[start..], [0.; 3], TAU * 0.5, 1.);
    } else if !toon {
        for s in [-1., 1.] {
            let d = s * width * 0.5;
            for k in -2..=2 {
                let z = k as f32 * 0.743;
                beam(
                    o,
                    wood,
                    [d, 2.204, z],
                    [s * width * 0.573, 2.608, z],
                    0.097,
                    0.123,
                );
            }
        }
    }
    if toon {
        super::market::toon(o);
    }
    parts
}

fn balcony(o: &mut Parts, y: f32, z: f32, wood: R, rim: R, style: &str) {
    block(o, wood, [0., y, z + 0.252], [2.043, 0.143, 0.661]);
    for sign in [-1., 1.] {
        let x = 0.933 * sign;
        block(o, rim, [x, y + 0.616, z + 0.248], [0.072, 0.076, 0.612]);
        beam(
            o,
            wood,
            [x, y - 0.416, z - 0.066],
            [x, y - 0.031, z + 0.406],
            0.119,
            0.12,
        );
    }
    for k in -5..=5 {
        let x = k as f32 * 0.186;
        block(o, wood, [x, y + 0.331, z + 0.534], [0.056, 0.588, 0.066]);
        let h = y + 0.679 + 0.076 * (x * 6.3).sin();
        for j in 0..3 {
            let v = j as f32;
            place(
                o,
                MeshId::LOW_SPHERE,
                R::Leaf,
                [x, h - 0.133 * v, z + 0.553 + 0.107 * v],
                [0.236, 0.249, 0.259],
                0.85 + 0.136 * v,
            );
        }
        place(
            o,
            MeshId::LOW_SPHERE,
            if style == "WK04" && k % 2 == 0 {
                R::Cloth
            } else {
                R::Accent
            },
            [x, h - 0.142, z + 0.842],
            [0.153, 0.185, 0.142],
            1.25,
        );
    }
    block(o, rim, [0., y + 0.618, z + 0.534], [1.998, 0.077, 0.084]);
}

// Fine-unit masonry, timber slats, stepped copper caps and a firelit
// clerestory. All coordinates represent lower faces in sixteenths.
fn block_lodge(width: f32, cut: usize) -> Parts {
    let mut parts = vec![];
    let h = if width > 5.4 { 47 } else { 39 };
    let half = (8. * width).round() as i32;
    let mut row = |role: R, [x, y, z]: [i32; 3], whd: [i32; 3], tone: f32| {
        let p = [x, y, z].map(|v| v as f32 / 16.);
        let span = whd.map(|v| v as f32 / 16.);
        place(
            &mut parts,
            MeshId::CUBE,
            role,
            std::array::from_fn(|i| p[i] + span[i] * 0.5),
            span,
            tone,
        );
    };
    if cut == 0 {
        let x = -half + 10;
        let y = h + 31;
        row(R::Rock, [x - 9, h, -17], [18, 31, 18], 1.);
        row(R::Wood, [x - 10, y, -18], [20, 3, 20], 1.);
        row(R::Glow, [x - 7, y + 3, -15], [14, 12, 14], 1.142);
        for a in [-9, 6] {
            for b in [-9, 6] {
                row(R::Wood, [x + a, y + 3, b - 8], [3, 12, 3], 0.77);
            }
        }
        row(R::Wood, [x - 10, y + 15, -18], [20, 3, 20], 0.85);
        for k in 0..6 {
            let r = 13 - 2 * k;
            row(
                R::Roof,
                [x - r, y + 18 + 3 * k, -8 - r],
                [r * 2, 3, r * 2],
                0.87 + k as f32 * 0.075,
            );
        }
        row(R::Trim, [x - 2, y + 36, -10], [4, 6, 4], 1.187);
    } else {
        for side in [-1, 1] {
            let x = if side > 0 { half - 18 } else { -half - 2 };
            row(R::Wall, [x, h + 3, -12], [20, 18, 24], 1.);
            for k in 0..6 {
                let r = 15 - 2 * k;
                row(
                    R::Roof,
                    [x - 2, h + 21 + 2 * k, -r],
                    [24, 2, 2 * r],
                    0.88 + k as f32 * 0.089,
                );
            }
            let pane = if side > 0 { half + 2 } else { -half - 4 };
            row(R::Wood, [pane, h + 6, -9], [2, 14, 18], 1.);
            let front = if side > 0 { half + 4 } else { -half - 5 };
            row(R::Glow, [front, h + 8, -7], [1, 10, 14], 1.016);
            let u = if side > 0 { half + 5 } else { -half - 6 };
            row(R::Wood, [u, h + 8, -1], [1, 10, 2], 0.67);
            row(R::Wood, [u, h + 12, -7], [1, 2, 14], 0.76);
        }
    }
    parts
}
