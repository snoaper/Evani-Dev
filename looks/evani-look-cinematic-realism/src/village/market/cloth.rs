//! Cut the roof, valances and table linen from the same backed fabric.
//! Keep the warp and weft continuous across changes in dye.
use super::*;

const OAT: u32 = 0xe7d2ab;
const STRIPE: u32 = 0xb48b70;
const SEAM: u32 = 0xc3ac88;
const UNDERSIDE: u32 = 0xa28b6e;
const SPANS: usize = 6;
const PANEL: usize = 24;
const ALONG: usize = SPANS * PANEL;
const ACROSS: usize = 56;
const DROP: usize = 16;

#[derive(Clone, Copy)]
struct Stitch {
    p: P,
    normal: P,
}

/// Shared vertices keep the small ripples smooth without softening the
/// edge binding. +v cross +u faces out. The lining follows the same
/// diagonal as the face, offset inwards by the gauge of the fabric.
fn sheet(
    b: &mut Batch,
    [nu, nv]: [usize; 2],
    gauge: f32,
    map: impl Fn(f32, f32) -> P,
    dye: impl Fn(usize, usize) -> u32,
    lining: u32,
) {
    let point = |i: usize, j: usize| map(i as f32 / nu as f32, j as f32 / nv as f32);
    let stride = nu + 1;
    let mut grid = Vec::with_capacity(stride * (nv + 1));
    for j in 0..=nv {
        for i in 0..=nu {
            let du = sub(point((i + 1).min(nu), j), point(i.saturating_sub(1), j));
            let dv = sub(point(i, (j + 1).min(nv)), point(i, j.saturating_sub(1)));
            grid.push(Stitch {
                p: point(i, j),
                normal: unit(cross(dv, du)),
            });
        }
    }
    let inside = |Stitch { p, normal }: Stitch| sub(p, mul(normal, gauge));
    let mut indices = std::collections::BTreeMap::new();
    for j in 0..nv {
        for i in 0..nu {
            let a = j * stride + i;
            let ids = [a, a + stride, a + stride + 1, a + 1];
            for (colour, inner) in [(dye(i, j), false), (lining, true)] {
                let mesh = b.mesh(Cloth, colour);
                let [a, c, d, e] = ids.map(|id| {
                    *indices.entry((colour, inner, id)).or_insert_with(|| {
                        let s = grid[id];
                        let [x, y, z] = if inner { inside(s) } else { s.p };
                        let [u, v, w] = if inner { mul(s.normal, -1.) } else { s.normal };
                        let k = mesh.vertices.len() as u32;
                        mesh.vertices.push([x, y, z, u, v, w]);
                        k
                    })
                });
                mesh.indices.extend(if inner {
                    [a, d, c, a, e, d]
                } else {
                    [a, c, d, a, d, e]
                });
            }
        }
    }
    let mut bind = |from: usize, to: usize| {
        let (p, q) = (grid[from], grid[to]);
        b.tri(Cloth, lining, p.p, inside(p), inside(q));
        b.tri(Cloth, lining, p.p, inside(q), q.p);
    };
    for i in 0..nu {
        bind(i + 1, i);
        bind(nv * stride + i, nv * stride + i + 1);
    }
    for j in 0..nv {
        bind(j * stride, (j + 1) * stride);
        bind((j + 1) * stride + nu, j * stride + nu);
    }
}

// Three crooks beside the trading aisle. The other end of the middle
// spar sits in a shoe fixed to the stone wall.
const AISLE: [P; 3] = [
    [2.735, 2.64, -10.792],
    [2.95, 2.657, -7.839],
    [4.026, 2.567, -5.945],
];
const WALL: [P; 3] = [
    [5.401, 3.405, -10.756],
    [5.389, 3.543, -8.449],
    [5.407, 3.308, -6.401],
];

/// The sail draws tight across each spar, bellies between spars and
/// pinches into short fan folds near the corded corners.
fn sail(u: f32, v: f32) -> P {
    let k = usize::from(v >= 0.5);
    let t = v * 2. - k as f32;
    let left = lerp(AISLE[k], AISLE[k + 1], t);
    let right = lerp(WALL[k], WALL[k + 1], t);
    let mut p = lerp(left, right, u);
    let across = 4. * u * (1. - u);
    let tension = (PI * t).sin();
    let bias = (8.3 * u + 2.6 * v).cos() * 0.067;
    let pleat = (v * 34. + 2.7 * u + bias).cos() * 0.031
        + (v * 71. - u * 4.3 + bias * 5.).sin() * 0.014
        + (v * 133. + u * 3.1).cos() * 0.006;
    let radial = (t / (0.32 + u)).atan() * 22.;
    let folds = pleat
        + (radial + 3. * v).sin() * 0.024 * (1. - u)
        + (u * 16. + v * 5.2).sin() * 0.024 * across;
    p[0] += tension * (0.039 + 0.032 * (t * 13.).sin()) * (1. - u);
    p[1] += tension * (folds - 0.148 - 0.146 * across);
    p[1] -= across * v.powi(10) * (0.214 + 0.022 * (u * 16.).sin());
    p[2] += across * (0.028 * (14. * u + 3.22 * v).sin() - 0.031);
    p
}

fn flap(side: bool, s: f32, h: f32) -> P {
    let mut p = if side { sail(0., s) } else { sail(s, 1.) };
    let a = if side { 2.17 * s } else { s };
    let fall = (a * 11.46).sin() * 0.036 + (17. * a + 0.7).cos() * 0.023;
    let wave = (a * 37. + 1.33 * h + fall * 18.).sin() * 0.017
        + (a * 76. - 1.42 * h).cos() * 0.008
        + (a * 15. + h * 1.4).sin() * 0.022;
    let curl = (0.043 + wave) * h + 0.013 * (PI * h).sin();
    let wind = 0.023 * (h * 2.5).sin() + 0.029 * h * (8. * a).sin();
    p[0] += if side { -curl } else { wind };
    p[2] += if side { wind } else { curl };
    p[1] -= h * (0.367 + fall + 0.009 * (a * 51.).cos());
    p
}

fn woven(i: usize) -> u32 {
    match i % PANEL {
        0 => SEAM,
        2 | 4 => STRIPE,
        _ if (i / PANEL) % 3 == 1 => OAT,
        _ => LINEN,
    }
}

/// A rolled cord follows the same points as the turned-up edge. Use
/// a short-radius section so that the hem casts its own narrow shadow.
fn piping(b: &mut Batch, n: usize, radius: f32, col: u32, at: impl Fn(f32) -> P) {
    let path: Vec<_> = (0..=n).map(|i| (at(i as f32 / n as f32), radius)).collect();
    b.tube(Cloth, col, &path, 6);
}

fn post(b: &mut Batch, r: &mut Rng, q: P) {
    let foot = [
        q[0] + r.range(-0.029, 0.025),
        -0.035,
        q[2] + r.range(-0.024, 0.031),
    ];
    let head = add(q, [0., 0.176, 0.]);
    let col = r.pick(OAK);
    b.tube(
        Wood,
        col,
        &[(foot, 0.057), (lerp(foot, head, 0.47), 0.05), (head, 0.041)],
        11,
    );
    b.rod(
        Metal,
        IRON,
        add(foot, [0., 0.042, 0.]),
        add(foot, [0., 0.156, 0.]),
        0.062,
        12,
    );
    b.rod(
        Wood,
        UMBER,
        add(head, [0., -0.058, 0.]),
        add(head, [0., 0.009, 0.]),
        0.046,
        11,
    );
    // Continuous whipping, including the line running down from the knot.
    let mut lash = Vec::new();
    for i in 0..=48 {
        let a = i as f32 * TAU / 12.;
        lash.push((
            add(
                q,
                [
                    0.055 * a.sin(),
                    -0.048 + i as f32 * 0.00155,
                    0.055 * a.cos(),
                ],
            ),
            0.009,
        ));
    }
    lash.extend([
        (add(q, [-0.043, 0.007, 0.061]), 0.009),
        (add(q, [-0.063, -0.039, 0.043]), 0.01),
        (add(q, [-0.069, -0.103, 0.071]), 0.009),
        (add(q, [-0.086, -0.227, 0.056]), 0.007),
    ]);
    b.tube(Cloth, CORD, &lash, 6);
}

pub(super) fn canopy(b: &mut Batch, r: &mut Rng) {
    sheet(b, [ACROSS, ALONG], 0.005, sail, |_, j| woven(j), UNDERSIDE);
    for side in [true, false] {
        let n = if side { ALONG } else { ACROSS };
        sheet(
            b,
            [n, DROP],
            0.005,
            |s, h| flap(side, s, h),
            |i, j| {
                let dye = if side { woven(i) } else { woven(i + 10) };
                match j {
                    0 | 15 => SEAM,
                    12 => STRIPE,
                    14 => CANVAS,
                    _ => dye,
                }
            },
            UNDERSIDE,
        );
        piping(b, n, 0.009, SEAM, |s| flap(side, s, 0.));
        piping(b, n, 0.0064, OAT, |s| flap(side, s, 1.));
    }
    for n in 1..SPANS {
        let v = n as f32 / SPANS as f32;
        piping(b, ACROSS / 2, 0.0053, CANVAS, |u| sail(u, v));
        piping(b, 8, 0.0045, SEAM, |h| flap(true, v, h));
    }
    for q in [AISLE[0], AISLE[1], AISLE[2], WALL[2], WALL[0]] {
        post(b, r, q);
    }
    let beam = |p| add(p, [0., -0.062, 0.]);
    for (a, z) in AISLE.into_iter().zip(WALL).take(2) {
        b.rod(Wood, UMBER, beam(a), beam(z), 0.043, 10);
        let start = add(a, [0., -0.435, 0.]);
        b.rod(Wood, OAK[2], start, lerp(beam(a), beam(z), 0.188), 0.024, 7);
    }
    piping(b, ACROSS / 2, 0.013, CORD, |u| {
        add(sail(u, 1.), [0., -0.027, -0.008])
    });
    b.block(
        Wood,
        OAK[2],
        add(WALL[1], [0.062, -0.116, 0.]),
        [0.205, 0.195, 0.139],
        0.,
    );
    for pair in WALL.windows(2) {
        b.rod(
            Wood,
            OAK[1],
            add(pair[0], [0., -0.147, 0.]),
            add(pair[1], [0., -0.147, 0.]),
            0.035,
            9,
        );
    }
    // A pendant on a tie line. Stop the hook on the existing lamp bail.
    let anchor = [4.32, 2.373, -6.90];
    b.tube(
        Cloth,
        CORD,
        &[
            (beam(AISLE[1]), 0.011),
            (anchor, 0.011),
            (beam(WALL[2]), 0.011),
        ],
        6,
    );
    b.tube(
        Metal,
        IRON,
        &[
            (anchor, 0.0067),
            ([4.32, 1.67, -6.90], 0.0058),
            ([4.316, 1.535, -6.9], 0.0058),
            ([4.32, 1.51, -6.899], 0.0058),
            ([4.334, 1.519, -6.884], 0.0058),
        ],
        6,
    );
}

pub(super) fn runner(b: &mut Batch, f: Frame, width: f32, col: u32) {
    // Roll the cloth over the lip on a radius before releasing the free
    // length. A little more of the outer corner hangs below the tabletop.
    let map = |u: f32, v: f32| {
        let mut x = (u - 0.5) * width;
        let w = (18. * u + v * 1.75).sin() * 0.014 + (32. * u - 2.3 * v).sin() * 0.007;
        let (y, z) = if v <= 0.25 {
            (0.0078 + 0.092 * w, -0.356 + 0.701 * v * 4.)
        } else if v <= 0.375 {
            let a = (v - 0.25) * 8. * FRAC_PI_2;
            (
                -0.033 + 0.0408 * a.cos() + 0.092 * w,
                0.345 + 0.0408 * a.sin(),
            )
        } else {
            let h = (v - 0.375) * 1.6;
            x += h * (0.018 + 0.012 * (12. * u).cos());
            (
                -0.033 + 0.092 * w - h * (0.524 + 0.041 * (9. * u).cos()),
                0.3858 + h * (0.037 + w),
            )
        };
        f.at(x, y, z)
    };
    sheet(
        b,
        [32, 32],
        0.0039,
        map,
        |i, j| {
            if i == 1 || i == 30 || j == 29 {
                if col == RED { 0x713625 } else { SEAM }
            } else {
                col
            }
        },
        col,
    );
    piping(b, 32, 0.0043, col, |u| map(u, 1.));
    for i in 0..24 {
        let u = i as f32 / 24.;
        let p = map(u, 1.);
        b.rod(
            Cloth,
            col,
            p,
            add(p, [0.003, -0.018 - 0.007 * (16. * u).sin(), 0.002]),
            0.0021,
            4,
        );
    }
}
