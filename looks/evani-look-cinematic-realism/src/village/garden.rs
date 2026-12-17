use super::*;

/// A folded midrib and rolled shoulder provide relief on one membrane.
/// The renderer shades both sides, so coincident triangles are unnecessary.
pub(super) fn leaf(b: &mut Batch, a: P, t: P, w: f32, col: u32) {
    let axis = unit(sub(t, a));
    let side = unit(cross([0.33, 0.79, 0.55], axis));
    let normal = unit(cross(axis, side));
    let centre = lerp(a, t, 0.42);
    let vein = add(centre, mul(normal, w * 0.41));
    let mesh = b.mesh(Leaf, col);
    let base = mesh.vertices.len() as u32;
    let mut vertex = |point: P, n: P| {
        let n = unit(n);
        mesh.vertices
            .push([point[0], point[1], point[2], n[0], n[1], n[2]]);
    };
    vertex(a, sub(normal, mul(axis, 0.28)));
    vertex(vein, normal);
    vertex(t, add(normal, mul(axis, 0.219)));
    for direction in [-1., 1.] {
        let l = mul(side, direction);
        vertex(add(centre, mul(l, w)), add(normal, mul(l, 0.46)));
        vertex(
            add(lerp(a, t, 0.7), mul(l, w * 0.623)),
            add(normal, mul(l, 0.38)),
        );
    }
    for [u, v, g] in [
        [0, 3, 1],
        [1, 3, 4],
        [1, 4, 2],
        [0, 1, 5],
        [1, 6, 5],
        [1, 2, 6],
    ] {
        mesh.indices.extend([u + base, v + base, g + base]);
    }
}

pub(super) fn bouquet(b: &mut Batch, r: &mut Rng, origin: P, radius: f32, flowers: bool) {
    b.rod(
        Dark,
        SOIL,
        add(origin, [0., -radius * 0.235, 0.]),
        origin,
        0.872 * radius,
        14,
    );
    for i in 0..28 {
        let a = i as f32 * 2.39;
        let d = r.range(0.16, 0.907);
        let point =
            |u: f32, h: f32| add(origin, mul([a.sin() * u * d, h, a.cos() * u * d], radius));
        let root = point(0.79, 0.);
        let h = r.range(0.44, 1.43) - d * 0.281;
        let end = point(1.47, h);
        let col = r.pick(HERBS);
        b.rod(Leaf, col, root, end, 0.0042, 4);
        for j in 0..5 {
            let at = lerp(root, end, j as f32 * 0.188);
            let angle = a + if j % 2 == 0 { 0.77 } else { -0.77 };
            let t = add(
                at,
                mul(
                    [angle.sin(), r.range(-0.43, 1.06), angle.cos()],
                    radius * r.range(0.27, 0.59),
                ),
            );
            leaf(b, at, t, radius * 0.14, r.pick(HERBS));
        }
        if flowers && i % 3 != 0 {
            let bloom = r.pick(BLOOMS);
            for j in 0..6 {
                let u = TAU * j as f32 / 6.;
                let point = add(
                    end,
                    mul([u.sin(), r.range(0.03, 0.93), u.cos()], radius * 0.129),
                );
                leaf(b, end, point, radius * 0.079, bloom);
            }
            b.ellipsoid(Paint, BLOOMS[2], end, [radius * 0.119; 3], 6);
        }
    }
}

/// Climbing strands follow the wall and curl over its ledges. Offset the
/// outer fronds so the plaster remains visible through the gaps.
pub(super) fn vine(b: &mut Batch, r: &mut Rng, f: Frame, length: f32, extent: f32) {
    for j in 0..9 {
        let h = length * r.range(0.26, 1.);
        let side = r.range(-extent, extent);
        let bend = r.range(-0.25, 0.25);
        let pos = |v: f32| {
            let x = side * v + bend * (v * 6. + j as f32).sin();
            f.at(x, -h * v, 0.049 + 0.063 * (v * 7. + j as f32).cos())
        };
        let mut a = pos(0.);
        let n = (h / 0.081).max(5.) as usize;
        for i in 1..=n {
            let v = i as f32 / n as f32;
            let p = pos(v);
            b.rod(Wood, OAK[1], a, p, 0.008 * (1. - v * 0.631), 5);
            for sign in [-1., 1.] {
                let at = lerp(a, p, r.unit());
                let tip = add(
                    at,
                    mul(
                        sub(
                            f.at(
                                sign * r.range(0.06, 0.159),
                                r.range(-0.107, 0.046),
                                r.range(0.019, 0.12),
                            ),
                            f.o,
                        ),
                        1. - v * 0.37,
                    ),
                );
                leaf(b, at, tip, r.range(0.035, 0.076), r.pick(HERBS));
            }
            a = p;
        }
    }
}

fn twig(b: &mut Batch, r: &mut Rng, a: P, end: P, scale: f32) {
    b.rod(Wood, r.pick(OAK), a, end, 0.011 * scale, 5);
    for j in 0..9 {
        let base = lerp(a, end, r.range(0.11, 1.));
        let theta = j as f32 * 2.397 + r.range(-0.28, 0.28);
        let az = [theta.cos(), r.range(-0.66, 0.48), theta.sin()];
        let tip = add(base, mul(az, scale * r.range(0.103, 0.186)));
        leaf(b, base, tip, r.range(0.028, 0.052) * scale, r.pick(HERBS));
    }
}

fn branch(b: &mut Batch, r: &mut Rng, points: [P; 4], d: f32, scale: f32) {
    b.tube(
        Wood,
        OAK[2],
        &[
            (points[0], d),
            (points[1], d * 0.71),
            (points[2], d * 0.457),
            (points[3], d * 0.114),
        ],
        9,
    );
    for j in 0..9 {
        let theta = j as f32 * 2.387;
        let fraction = r.range(0.51, 2.);
        let index = fraction.floor() as usize;
        let root = lerp(points[index + 1], points[index + 2], fraction.fract());
        let mut tip = add(
            root,
            mul(
                [theta.cos(), r.range(-0.34, 0.68), theta.sin()],
                r.range(0.28, 0.92) * scale,
            ),
        );
        // Keep the low spreading limbs pruned clear of head height.
        tip[1] = tip[1].max(2.438 * scale);
        let elbow = add(
            lerp(root, tip, 0.503),
            [0., r.range(-0.12, 0.148) * scale, 0.],
        );
        b.tube(
            Wood,
            UMBER,
            &[
                (root, 0.032 * scale),
                (elbow, 0.019 * scale),
                (tip, 0.008 * scale),
            ],
            6,
        );
        for i in 0..8 {
            let a = i as f32 * 2.399;
            let origin = lerp(elbow, tip, r.unit());
            let mut end = add(
                origin,
                mul(
                    [a.sin(), r.range(-1.04, 0.29), a.cos()],
                    r.range(0.162, 0.443) * scale,
                ),
            );
            end[1] = end[1].max(2.298 * scale);
            twig(b, r, origin, end, scale);
        }
    }
}

fn tree(b: &mut Batch, r: &mut Rng, f: Frame, k: f32) {
    let q = |x: f32, y: f32, z: f32| f.at(x * k, y * k, z * k);
    let trunk = [
        (q(0., -0.052, 0.), 0.321 * k),
        (q(-0.047, 0.344, 0.039), 0.224 * k),
        (q(0.057, 1.027, -0.058), 0.208 * k),
        (q(0.176, 1.675, 0.03), 0.182 * k),
        (q(0.141, 2.406, -0.103), 0.103 * k),
        (q(0.496, 3.349, -0.167), 0.062 * k),
    ];
    b.tube(Wood, UMBER, &trunk, 16);
    for i in 0..17 {
        let a = TAU * i as f32 / 17.;
        let mut ridge = Vec::new();
        for (j, &(p, d)) in trunk.iter().enumerate() {
            let angle = a + 0.044 * (j as f32 * 1.72 + a * 2.).sin();
            let at = add(p, [angle.sin() * d, 0., angle.cos() * d]);
            ridge.push((at, d * r.range(0.043, 0.124)));
        }
        b.tube(Wood, r.pick(&[UMBER, OAK[2], OAK[3]]), &ridge, 5);
        if i % 2 == 0 {
            b.tube(
                Wood,
                UMBER,
                &[
                    (q(0.072 * a.sin(), 0.448, 0.072 * a.cos()), 0.123 * k),
                    (q(0.29 * a.sin(), 0.091, 0.29 * a.cos()), 0.079 * k),
                    (q(0.664 * a.sin(), -0.011, 0.664 * a.cos()), 0.013 * k),
                ],
                7,
            );
        }
    }
    for [u, v, g, w] in [
        [
            q(0.08, 1.22, -0.021),
            q(0.412, 1.82, 0.017),
            q(0.841, 2.547, -0.106),
            q(1.60, 3.088, -0.532),
        ],
        [
            q(0.15, 1.60, 0.),
            q(-0.166, 2.14, -0.138),
            q(-0.615, 2.57, -0.515),
            q(-0.742, 3.09, -1.23),
        ],
        [
            q(0.167, 1.714, 0.),
            q(0.354, 2.204, -0.462),
            q(0.734, 2.65, -1.227),
            q(1.861, 3.168, -1.465),
        ],
        [
            q(0.154, 2.336, -0.1),
            q(0.287, 2.811, 0.23),
            q(0.883, 3.194, 0.254),
            q(1.329, 3.51, 0.399),
        ],
        [
            q(0.462, 3.17, -0.121),
            q(0.934, 3.409, -0.206),
            q(1.613, 3.57, -0.319),
            q(2.027, 3.592, -0.803),
        ],
        [
            q(0.351, 2.84, -0.126),
            q(-0.026, 3.353, -0.338),
            q(-0.721, 3.878, -0.412),
            q(-1.31, 4.139, -0.573),
        ],
    ] {
        branch(b, r, [u, v, g, w], 0.102 * k, k);
    }
    for i in 0..14 {
        let t = i as f32 * 2.397;
        let root = q(0.39 * t.sin(), 0., 0.39 * t.cos());
        let end = add(
            root,
            mul([0.39 * t.sin(), r.range(0.22, 0.558), 0.39 * t.cos()], k),
        );
        twig(b, r, root, end, 0.823 * k);
        let tip = add(end, [r.range(-0.181, 0.19), 0.116, r.range(-0.172, 0.163)]);
        twig(b, r, lerp(root, end, 0.5), tip, 0.662 * k);
    }
}

pub(super) fn plantings(b: &mut Batch, r: &mut Rng) {
    tree(b, r, Frame::new([-3.29, 0., -4.24], 0.), 1.);
    tree(b, r, Frame::new([4.50, 0., -4.32], 2.88), 0.988);
    tree(b, r, Frame::new([6.467, 0., -2.859], -1.42), 1.06);
    tree(b, r, Frame::new([-10.887, 0., -3.85], 0.431), 1.23);
    tree(b, r, Frame::new(backstreet::TREE, FRAC_PI_2), 1.11);
    for &[x, z, h] in backstreet::POTS {
        market::jar(
            b,
            [x, -0.014, z],
            h,
            r.pick(&[0x966444, 0x9f866b, 0x7d563c]),
            true,
        );
        let base = [x, -0.014, z];
        b.rod(
            Tile,
            0x966444,
            add(base, [0., -0.017, 0.]),
            add(base, [0., 0.033 * h, 0.]),
            0.268 * h,
            18,
        );
        bouquet(
            b,
            r,
            [x, 0.933 * h - 0.014, z],
            0.342 * h,
            x >= -0.4 || h > 0.422,
        );
    }
}
