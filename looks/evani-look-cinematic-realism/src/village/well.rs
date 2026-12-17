use super::*;

/// A coopered, open-topped vessel. Vary the stave width, bulge and taper
/// together with its hoops. The bottom is recessed into the wall.
pub(super) fn tub(b: &mut Batch, r: &mut Rng, p: P, radius: f32, h: f32, barrel: bool) {
    let n = if radius > 0.18 { 18 } else { 13 };
    let section = if barrel {
        [0.83, 0.96, 1., 0.96, 0.83]
    } else {
        [0.82, 0.868, 0.91, 0.95, 1.]
    };
    let scale = |v: f32| {
        let q = (4. * v).min(3.999);
        let i = q.floor() as usize;
        radius * (section[i] + (section[i + 1] - section[i]) * (q - i as f32))
    };
    let floor = if barrel { 0.967 } else { 0.079 };
    b.rod(
        Wood,
        UMBER,
        p,
        add(p, [0., floor * h, 0.]),
        radius * 0.801,
        n * 2,
    );
    for i in 0..n {
        let a = TAU * (i as f32 + 0.01) / n as f32;
        let c = TAU * (i as f32 + 0.99) / n as f32;
        let high = h * r.range(0.985, 1.015);
        let point = |u: f32, v: f32, inset: f32| {
            add(
                p,
                [
                    (scale(v) - inset) * u.sin(),
                    v * high,
                    (scale(v) - inset) * u.cos(),
                ],
            )
        };
        let col = r.pick(OAK);
        for j in 0..4 {
            let v = j as f32 * 0.25;
            b.quad(
                Wood,
                col,
                point(a, v, 0.),
                point(c, v, 0.),
                point(c, v + 0.25, 0.),
                point(a, v + 0.25, 0.),
            );
        }
        let t = 0.057 * radius;
        b.quad(
            Wood,
            col,
            point(a, 1., 0.),
            point(c, 1., 0.),
            point(c, 1., t),
            point(a, 1., t),
        );
        b.quad(
            Wood,
            UMBER,
            point(c, 0., t),
            point(a, 0., t),
            point(a, 1., t),
            point(c, 1., t),
        );
    }
    let bands: &[f32] = if barrel {
        &[0.095, 0.312, 0.688, 0.905]
    } else {
        &[0.13, 0.862]
    };
    for &v in bands {
        let outer = scale(v) * 1.043;
        let h0 = (v - 0.03) * h;
        let h1 = (v + 0.03) * h;
        turned(
            b,
            Metal,
            IRON,
            p,
            &[
                [outer * 0.92, h0],
                [outer, h0 + 0.003],
                [outer, h1 - 0.003],
                [outer * 0.92, h1],
            ],
            n * 2,
        );
        for j in 0..5 {
            let a = TAU * j as f32 / 5.;
            b.ellipsoid(
                Metal,
                IRON,
                add(p, [a.sin() * outer, v * h, a.cos() * outer]),
                [0.014; 3],
                6,
            );
        }
    }
}

fn casing(b: &mut Batch, r: &mut Rng, f: Frame) {
    turned(
        b,
        Rock,
        MORTAR,
        f.o,
        &[
            [0.736, -0.025],
            [0.736, 0.677],
            [0.584, 0.68],
            [0.584, -0.03],
        ],
        68,
    );
    b.rod(
        Water,
        0x646c62,
        f.at(0., 0.015, 0.),
        f.at(0., 0.087, 0.),
        0.59,
        48,
    );
    let at = |a: f32, y: f32, d: f32| f.at(d * a.sin(), y, d * a.cos());
    for j in 0..4 {
        let n = if j % 2 == 0 { 16 } else { 15 };
        let mut a = j as f32 * 0.17;
        let end = a + TAU;
        for i in 0..n {
            let t = if i == n - 1 {
                end
            } else {
                end - (n - i - 1) as f32 * TAU / n as f32 + r.range(-0.061, 0.061)
            };
            let y = j as f32 * 0.166;
            let d = r.range(0.744, 0.782);
            let col = r.pick(STONE);
            hewn(
                b,
                r,
                col,
                [
                    at(a + 0.005, y, d),
                    at(t - 0.005, y + 0.002, d + 0.006),
                    at(t - 0.005, y + 0.163, d),
                    at(a + 0.005, y + 0.167, d - 0.006),
                ],
                0.089,
                0.029,
            );
            a = t;
        }
    }
    for i in 0..15 {
        let a = i as f32 * TAU / 15. + 0.005;
        let t = a + TAU / 15. - 0.011;
        let d = r.range(0.804, 0.834);
        let y = r.range(0.783, 0.792);
        let col = r.pick(PALE);
        hewn(
            b,
            r,
            col,
            [at(a, y, d), at(t, y, d), at(t, y, 0.536), at(a, y, 0.536)],
            0.136,
            0.022,
        );
    }
}

fn windlass(b: &mut Batch, r: &mut Rng, f: Frame) {
    for s in [-1., 1.] {
        let x = 0.647 * s;
        f.timber(b, r.pick(OAK), [x, 1.228, 0.], [0.121, 0.934, 0.151]);
        f.timber(b, UMBER, [x, 1.607, 0.], [0.146, 0.092, 0.744]);
        for z in [-1., 1.] {
            f.rail(
                b,
                r.pick(OAK),
                [x, 1.299, 0.043 * z],
                [x, 1.59, 0.316 * z],
                0.076,
                0.064,
            );
            b.rod(
                Metal,
                IRON,
                f.at(x, 1.46, 0.092 * z),
                f.at(x, 1.46, 0.106 * z),
                0.024,
                9,
            );
        }
        for y in [0.823, 1.50] {
            f.part(b, Metal, IRON, [x, y, 0.], [0.135, 0.045, 0.161]);
        }
        b.rod(
            Metal,
            IRON,
            f.at(x - 0.084, 1.422, 0.),
            f.at(x + 0.084, 1.422, 0.),
            0.082,
            20,
        );
    }
    b.rod(
        Wood,
        OAK[1],
        f.at(-0.84, 1.422, 0.),
        f.at(0.794, 1.422, 0.),
        0.063,
        20,
    );
    f.rail(
        b,
        UMBER,
        [-0.816, 1.422, 0.],
        [-0.816, 1.203, 0.091],
        0.049,
        0.042,
    );
    b.rod(
        Wood,
        OAK[4],
        f.at(-0.835, 1.203, 0.091),
        f.at(-0.99, 1.203, 0.091),
        0.024,
        14,
    );
    for x in [-0.119, 0.12] {
        b.rod(
            Wood,
            OAK[2],
            f.at(x - 0.013, 1.422, 0.),
            f.at(x + 0.013, 1.422, 0.),
            0.102,
            24,
        );
    }
    let mut rope = Vec::new();
    for i in 0..=192 {
        let a = TAU * i as f32 / 16.;
        rope.push((
            f.at(
                -0.10 + i as f32 * 0.00105,
                1.422 + 0.074 * a.sin(),
                0.074 * a.cos(),
            ),
            0.0095,
        ));
    }
    // A continuous winding around the drum rolls over the front edge.
    b.tube(Cloth, 0xa27b51, &rope, 6);
    b.rod(
        Cloth,
        0xa27b51,
        f.at(0.101, 1.423, 0.074),
        f.at(0.101, 1.147, 0.074),
        0.009,
        8,
    );
    let p = f.at(0.101, 0.671, 0.074);
    tub(b, r, p, 0.131, 0.32, false);
    let mut handle = Vec::new();
    for i in 0..=12 {
        let t = i as f32 * PI / 12.;
        handle.push((
            f.at(0.101 + 0.135 * t.cos(), 0.953 + 0.198 * t.sin(), 0.074),
            0.007,
        ));
    }
    b.tube(Metal, IRON, &handle, 6);
    buildings::roof(
        b,
        r,
        f.shifted(0., 1.62, 0., 0.),
        1.533,
        1.043,
        0.324,
        0.128,
    );
}

pub(super) fn spring(b: &mut Batch, r: &mut Rng) {
    let f = Frame::new([-0.55, 0., -5.85], 0.28);
    casing(b, r, f);
    windlass(b, r, f);
    let pot = [-1.355, 0., -5.156];
    tub(b, r, pot, 0.292, 0.463, false);
    garden::bouquet(b, r, add(pot, [0., 0.43, 0.]), 0.305, false);
    tub(b, r, [-0.971, 0., -4.935], 0.141, 0.288, false);
    tub(b, r, [0.439, 0., -5.731], 0.178, 0.269, false);
    b.tube(
        Metal,
        IRON,
        &[
            ([0.279, 0.223, -5.731], 0.008),
            ([0.328, 0.36, -5.741], 0.008),
            ([0.426, 0.389, -5.738], 0.008),
            ([0.547, 0.363, -5.739], 0.008),
            ([0.605, 0.223, -5.731], 0.008),
        ],
        6,
    );
}
