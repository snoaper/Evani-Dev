use super::*;

/// A pitched roof is based at the middle of the eave plane. Build its two
/// slopes in opposing frames. Each overlapping course sits proud of the one
/// below it and exposes the mouth of each curved clay tile at the drip edge.
pub(super) fn roof(
    b: &mut Batch,
    r: &mut Rng,
    f: Frame,
    width: f32,
    depth: f32,
    rise: f32,
    tile: f32,
) {
    let h = depth * 0.5;
    let n = (width / tile).round().max(3.) as i32;
    let rows = (h.hypot(rise) / (tile * 1.14)).round().max(3.) as i32;
    let step = width / n as f32;
    let gauge = step.min(0.26);
    for angle in [0., PI] {
        let f = f.shifted(0., 0., 0., angle);
        let point = |x: f32, v: f32, y: f32| f.at(x - width * 0.5, v * rise + y, (1. - v) * h);
        let board = [
            point(0., 0., 0.),
            point(width, 0., 0.),
            point(width, 1., 0.),
            point(0., 1., 0.),
        ];
        b.quad(Wood, UMBER, board[0], board[1], board[2], board[3]);
        b.quad(Wood, UMBER, board[3], board[2], board[1], board[0]);
        f.timber(
            b,
            OAK[2],
            [0., -0.19 * gauge, h - 0.25 * gauge],
            [width, 0.41 * gauge, 0.51 * gauge],
        );
        for i in 0..=n / 2 {
            let x = (i as f32 / (n / 2) as f32 - 0.5) * (width - 0.5 * gauge);
            f.rail(
                b,
                r.pick(OAK),
                [x, -gauge * 0.204, h],
                [x, rise - gauge * 0.182, 0.],
                0.422 * gauge,
                0.461 * gauge,
            );
        }
        for j in 0..rows {
            let skew = if j % 2 == 0 { 0. } else { 0.47 };
            for i in 0..n + (j % 2) {
                let x0 = ((i as f32 - skew) * step).max(0.) + 0.001;
                let x1 = ((i as f32 - skew + 0.994) * step).min(width);
                let col = r.pick(TILE);
                let v0 = (j as f32 + r.range(-0.111, -0.037)) / rows as f32;
                let v1 = (j + 1) as f32 / rows as f32;
                let lift = gauge * r.range(0.135, 0.209);
                let skew = r.range(-0.032, 0.032) * gauge;
                let p = |u: f32, back: bool, offset: f32| {
                    let rise = if back { gauge * 0.06 } else { lift + u * skew };
                    let profile = (1. - (u * 2. - 1.).powi(2)) * 0.092 * gauge;
                    point(
                        x0 + (x1 - x0) * u,
                        if back { v1 } else { v0 },
                        rise + profile + offset,
                    )
                };
                for k in 0..3 {
                    let u = k as f32 / 3.;
                    let t = (k + 1) as f32 / 3.;
                    b.quad(
                        Tile,
                        col,
                        p(u, false, 0.),
                        p(t, false, 0.),
                        p(t, true, 0.),
                        p(u, true, 0.),
                    );
                    b.quad(
                        Tile,
                        col,
                        p(u, false, -lift),
                        p(t, false, -lift),
                        p(t, false, 0.),
                        p(u, false, 0.),
                    );
                }
                b.quad(
                    Tile,
                    col,
                    p(0., false, 0.),
                    p(0., true, 0.),
                    p(0., true, -0.09 * gauge),
                    p(0., false, -lift),
                );
                b.quad(
                    Tile,
                    col,
                    p(1., false, -lift),
                    p(1., true, -0.09 * gauge),
                    p(1., true, 0.),
                    p(1., false, 0.),
                );
            }
        }
    }
    for i in 0..n {
        let x = i as f32 * step - width * 0.5;
        let y = rise + gauge * 0.105;
        b.rod(
            Tile,
            r.pick(TILE),
            f.at(x, y, 0.),
            f.at(x + step - 0.001, y, 0.),
            gauge * 0.393,
            12,
        );
        b.rod(
            Tile,
            TILE[2],
            f.at(x, y, 0.),
            f.at(x + gauge * 0.086, y, 0.),
            gauge * 0.443,
            12,
        );
    }
}

pub(super) fn stonework(b: &mut Batch, r: &mut Rng, f: Frame, width: f32, height: f32) {
    let rows = (height / 0.212).round().max(1.) as i32;
    let step = height / rows as f32;
    for j in 0..rows {
        let mut x = -width * 0.5;
        let y = j as f32 * step + 0.004;
        while x < width * 0.5 - 0.045 {
            let end = if width * 0.5 - x < 0.52 {
                width * 0.5
            } else {
                (x + r.range(0.228, 0.429)).min(width * 0.5)
            };
            let z = r.range(0.026, 0.068);
            let col = r.pick(STONE);
            let mut face =
                |x: f32, y: f32| f.at(x, y + r.range(-0.01, 0.01), z + r.range(-0.009, 0.009));
            let corners = [
                face(x + 0.003, y),
                face(end - 0.003, y),
                face(end - 0.003, y + step - 0.009),
                face(x + 0.003, y + step - 0.009),
            ];
            hewn(b, r, col, corners, 0.089, 0.034);
            x = end;
        }
    }
}

/// A real opening. The spandrel runs back into the shell so the crown, rear
/// face and underside remain visible from a room or from the tower stairs.
pub(super) fn arch(b: &mut Batch, r: &mut Rng, f: Frame, geometry: [f32; 5]) {
    let [radius, spring, width, h, depth] = geometry;
    let point = |a: f32, d: f32, z: f32| f.at(a.cos() * d, spring + a.sin() * d, z);
    for i in 0..17 {
        let a = i as f32 * PI / 17.;
        let t = (i + 1) as f32 * PI / 17.;
        for (z, rev) in [(0., false), (-depth, true)] {
            let pa = point(a, radius, z);
            let pt = point(t, radius, z);
            let q = f.at(t.cos() * radius, h, z);
            let w = f.at(a.cos() * radius, h, z);
            if rev {
                b.quad(Rock, MORTAR, w, q, pt, pa);
            } else {
                b.quad(Rock, MORTAR, pa, w, q, pt);
            }
        }
        b.quad(
            Rock,
            MORTAR,
            point(a, radius, 0.),
            point(t, radius, 0.),
            point(t, radius, -depth),
            point(a, radius, -depth),
        );
        let z = if i == 8 { 0.169 } else { r.range(0.10, 0.145) };
        let d = if i == 8 {
            width * 1.23
        } else {
            width * r.range(0.95, 1.049)
        };
        let stone = [
            point(a + 0.004, radius - 0.019, z),
            point(a + 0.004, radius + d, z),
            point(t - 0.004, radius + d, z),
            point(t - 0.004, radius - 0.019, z),
        ];
        let col = r.pick(PALE);
        hewn(b, r, col, stone, z + depth - 0.008, 0.018);
    }
    let count = (spring / 0.22).round().max(1.) as i32;
    for s in [-1., 1.] {
        let x = s * (radius + width * 0.5);
        for i in 0..count {
            let a = i as f32 * spring / count as f32;
            let t = (i + 1) as f32 * spring / count as f32 - 0.006;
            let z = r.range(0.109, 0.145);
            let w = width * r.range(0.49, 0.572);
            let col = r.pick(PALE);
            hewn(
                b,
                r,
                col,
                [
                    f.at(x - w, a, z),
                    f.at(x + w, a, z),
                    f.at(x + w, t, z),
                    f.at(x - w, t, z),
                ],
                z + depth - 0.01,
                0.021,
            );
        }
        f.part(
            b,
            Rock,
            PALE[1],
            [x, spring, 0.06],
            [width * 1.32, 0.081, 0.217],
        );
    }
}

/// A glazed lantern with a shaped copper hood, reinforcing bars, a bail and
/// a bracket. The centre of each flame is also a local light attachment.
pub(super) fn lamp(b: &mut Batch, f: Frame, bracket: bool) {
    turned(
        b,
        Metal,
        IRON,
        f.o,
        &[
            [0.026, -0.197],
            [0.045, -0.181],
            [0.043, -0.152],
            [0.103, -0.113],
            [0.104, -0.098],
            [0.083, -0.094],
        ],
        8,
    );
    turned(
        b,
        Metal,
        IRON,
        f.o,
        &[
            [0.132, 0.077],
            [0.135, 0.098],
            [0.112, 0.105],
            [0.053, 0.145],
            [0.036, 0.179],
            [0.021, 0.18],
        ],
        8,
    );
    turned(b, Light, LIGHT, f.o, &[[0.067, -0.104], [0.075, 0.085]], 8);
    b.ellipsoid(Light, 0xffd77e, f.o, [0.133, 0.187, 0.134], 10);
    for i in 0..6 {
        let a = TAU * i as f32 / 6.;
        b.rod(
            Metal,
            IRON,
            f.at(a.sin() * 0.078, -0.109, a.cos() * 0.078),
            f.at(a.sin() * 0.093, 0.091, a.cos() * 0.093),
            0.009,
            6,
        );
    }
    let bail = [
        (f.at(-0.035, 0.162, 0.), 0.008),
        (f.at(-0.042, 0.206, 0.), 0.008),
        (f.at(0., 0.228, 0.), 0.008),
        (f.at(0.042, 0.206, 0.), 0.008),
        (f.at(0.035, 0.162, 0.), 0.008),
    ];
    b.tube(Metal, IRON, &bail, 6);
    if bracket {
        b.tube(
            Metal,
            IRON,
            &[
                (f.at(0., -0.052, -0.391), 0.022),
                (f.at(0., 0.171, -0.378), 0.02),
                (f.at(0., 0.302, -0.168), 0.014),
                (f.at(0., 0.24, 0.006), 0.013),
                (f.at(0., 0.19, -0.015), 0.013),
            ],
            7,
        );
        f.part(b, Metal, IRON, [0., 0.029, -0.414], [0.104, 0.275, 0.061]);
    }
}

pub(super) fn casement(b: &mut Batch, r: &mut Rng, f: Frame, w: f32, h: f32, shutters: bool) {
    // Timber reveals shade individually glazed leaded lights. Recess each
    // sheet behind its bars, reveal and sill, including at the rear.
    f.part(
        b,
        Dark,
        DARK,
        [0., h * 0.5, 0.014],
        [w + 0.163, h + 0.162, 0.041],
    );
    for i in 0..3 {
        for j in 0..4 {
            let col = r.pick(&[0x4d5650, 0x353c3a, 0x414846, 0x51534c]);
            f.part(
                b,
                Glass,
                col,
                [(i as f32 - 1.) * w / 3., (j as f32 + 0.5) * h / 4., 0.041],
                [w / 3. - 0.017, h / 4. - 0.019, 0.014],
            );
        }
    }
    for i in 0..=3 {
        let x = (i as f32 / 3. - 0.5) * w;
        let edge = i % 3 == 0;
        f.timber(
            b,
            if edge { OAK[2] } else { OAK[0] },
            [x, h * 0.5, 0.077],
            [
                if edge { 0.075 } else { 0.022 },
                h + 0.075,
                if edge { 0.114 } else { 0.055 },
            ],
        );
    }
    for i in 0..=4 {
        let y = i as f32 * h / 4.;
        f.timber(
            b,
            OAK[2],
            [0., y, 0.073],
            [w + 0.021, if i % 4 == 0 { 0.067 } else { 0.021 }, 0.061],
        );
    }
    f.timber(b, OAK[0], [0., -0.075, 0.088], [w + 0.241, 0.086, 0.213]);
    f.timber(b, OAK[3], [0., h + 0.087, 0.059], [w + 0.221, 0.093, 0.162]);
    if shutters {
        for s in [-1., 1.] {
            let g = f.shifted(s * (w * 0.5 + 0.068), 0., 0.101, -s * r.range(0.13, 0.46));
            for i in 0..3 {
                g.timber(
                    b,
                    r.pick(OAK),
                    [s * w * ((i as f32 + 0.5) * 0.136), h * 0.5, 0.0],
                    [w * 0.131, h, 0.051],
                );
            }
            for y in [0.178 * h, 0.824 * h] {
                g.part(
                    b,
                    Metal,
                    IRON,
                    [s * w * 0.178, y, 0.031],
                    [w * 0.323, 0.028, 0.021],
                );
            }
        }
    }
}

pub(super) fn door(b: &mut Batch, r: &mut Rng, f: Frame, w: f32, h: f32) {
    f.part(
        b,
        Dark,
        DARK,
        [0., h * 0.5, 0.041],
        [w + 0.16, h + 0.067, 0.109],
    );
    for i in 0..8 {
        f.timber(
            b,
            r.pick(OAK),
            [w * ((i as f32 + 0.5) * 0.125 - 0.5), h * 0.5, 0.097],
            [w * 0.121, h, 0.051],
        );
    }
    for s in [-1., 1.] {
        f.timber(
            b,
            OAK[2],
            [s * (w * 0.5 + 0.047), h * 0.5, 0.123],
            [0.097, h, 0.166],
        );
        f.part(
            b,
            Metal,
            IRON,
            [-w * 0.231, h * (0.5 + 0.32 * s), 0.131],
            [w * 0.57, 0.051, 0.022],
        );
    }
    f.timber(b, OAK[1], [0., h + 0.061, 0.105], [w + 0.331, 0.126, 0.184]);
    b.ellipsoid(
        Metal,
        BRASS,
        f.at(w * 0.359, h * 0.463, 0.156),
        [0.068, 0.068, 0.071],
        9,
    );
}

fn chimney(b: &mut Batch, r: &mut Rng, f: Frame) {
    f.part(b, Plaster, LIME[2], [0., 0., 0.], [0.608, 1.75, 0.517]);
    for i in 0..3 {
        let d = 0.75 - i as f32 * 0.041;
        f.part(
            b,
            Rock,
            r.pick(PALE),
            [0., 0.857 - i as f32 * 0.087, 0.],
            [d, 0.081, d * 0.889],
        );
    }
    for x in [-0.15, 0.151] {
        turned(
            b,
            Tile,
            r.pick(TILE),
            f.at(x, 0.88, 0.),
            &[
                [0.122, 0.],
                [0.08, 0.182],
                [0.09, 0.194],
                [0.098, 0.214],
                [0.067, 0.215],
                [0.065, 0.024],
            ],
            10,
        );
    }
}

pub(super) fn flowers(b: &mut Batch, r: &mut Rng, f: Frame) {
    f.timber(b, OAK[1], [0., -0.102, 0.217], [0.736, 0.185, 0.237]);
    for x in [-0.254, 0.245] {
        f.part(b, Metal, IRON, [x, -0.114, 0.226], [0.033, 0.206, 0.246]);
        f.rail(
            b,
            OAK[2],
            [x, -0.352, 0.058],
            [x, -0.193, 0.291],
            0.068,
            0.068,
        );
    }
    for x in [-0.243, 0., 0.236] {
        garden::bouquet(b, r, f.at(x, -0.003, 0.217), 0.125, true);
    }
}

fn inn_room(b: &mut Batch, r: &mut Rng, f: Frame) {
    f.part(b, Rock, MORTAR, [0., 0.054, -1.431], [6.36, 0.149, 3.54]);
    for i in 0..21 {
        let x = (i as f32 - 10.) * 0.297;
        f.timber(b, r.pick(OAK), [x, 0.115, -1.589], [0.294, 0.04, 3.198]);
    }
    for (i, &col) in PALE[..4].iter().enumerate() {
        let x = (i as f32 - 1.5) * 0.454;
        hewn(
            b,
            r,
            col,
            [
                f.at(x - 0.226, 0.125, -0.177),
                f.at(x - 0.226, 0.125, 0.331),
                f.at(x + 0.226, 0.125, 0.331),
                f.at(x + 0.226, 0.125, -0.177),
            ],
            0.142,
            0.022,
        );
    }
    f.part(
        b,
        Plaster,
        0xa1764a,
        [0., 1.362, -3.285],
        [7.754, 2.733, 0.196],
    );
    f.timber(b, UMBER, [0., 2.587, -1.624], [7.818, 0.096, 3.313]);
    for i in -3..=3 {
        let x = i as f32 * 0.96;
        f.timber(b, OAK[2], [x, 1.398, -3.077], [0.121, 2.616, 0.163]);
        f.timber(b, OAK[0], [x, 2.497, -1.614], [0.131, 0.176, 3.128]);
    }
    for y in [0.67, 1.143, 1.671] {
        f.timber(b, OAK[0], [0., y, -2.962], [3.231, 0.062, 0.371]);
        for i in 0..10 {
            let h = r.range(0.175, 0.386);
            market::jar(
                b,
                f.at((i as f32 - 4.5) * 0.306, y + 0.031, -2.917),
                h,
                r.pick(TILE),
                i % 5 == 0,
            );
        }
    }
    // A tall table and two stools on the side of the open passage.
    for (x, z, w, h) in [
        (-1.338, -1.477, 1.113, 0.774),
        (-1.041, -0.746, 0.364, 0.468),
        (-1.317, -2.284, 0.364, 0.468),
    ] {
        for sx in [-1., 1.] {
            for sz in [-1., 1.] {
                f.timber(
                    b,
                    OAK[1],
                    [x + sx * w * 0.386, h * 0.5 + 0.135, z + sz * w * 0.322],
                    [0.061, h, 0.061],
                );
            }
        }
        f.timber(b, OAK[4], [x, h + 0.162, z], [w, 0.063, w * 0.824]);
    }
    for (i, &col) in TILE[..3].iter().enumerate() {
        market::jar(
            b,
            f.at(-1.617 + i as f32 * 0.263, 0.969, -1.358),
            0.261,
            col,
            false,
        );
    }
    let light = Frame::new([-4.94, 1.47, -10.04], f.yaw);
    lamp(b, light, false);
    b.rod(
        Metal,
        IRON,
        light.at(0., 0.214, 0.),
        light.at(0., 1.130, 0.),
        0.008,
        6,
    );
    // Door leaves hinged back against the jambs. Each plank follows the
    // curvature of the opening when the leaves are closed.
    for s in [-1., 1.] {
        let g = f.shifted(0.673 * s, 0., -0.284, s * r.range(1.59, 1.73));
        for i in 0..6 {
            let x = (i as f32 + 0.5) * 0.109;
            let h = 1.69 + (0.67f32.powi(2) - (0.67 - x).powi(2)).max(0.).sqrt() - 0.135;
            g.timber(
                b,
                r.pick(OAK),
                [s * x, h * 0.5 + 0.135, 0.],
                [0.104, h, 0.054],
            );
        }
        for y in [0.417, 1.496] {
            g.part(b, Metal, IRON, [s * 0.307, y, 0.039], [0.612, 0.049, 0.036]);
        }
        b.ellipsoid(Metal, BRASS, g.at(0.512 * s, 0.988, 0.047), [0.064; 3], 9);
    }
}

fn inn(b: &mut Batch, r: &mut Rng) {
    let f = Frame::new([-4.38, 0., -8.43], 0.119);
    let centre = -0.335;
    let width = 8.54;
    let h = 2.624;
    let eave = 4.363;
    let depth = 4.961;
    let wall = f.shifted(centre, 0., -depth * 0.5, 0.);
    for [left, right] in [[-4.605, -0.689], [0.689, 3.935]] {
        let x = (left + right) * 0.5;
        let w = right - left;
        f.part(b, Rock, MORTAR, [x, h * 0.5, -0.156], [w, h, 0.312]);
        stonework(b, r, f.shifted(x, 0., 0., 0.), w, h);
    }
    arch(b, r, f, [0.689, 1.686, 0.251, h, 0.313]);
    inn_room(b, r, f);
    for angle in [FRAC_PI_2, -FRAC_PI_2, PI] {
        let side = angle != PI;
        let w = if side { depth } else { width };
        let d = if side { width } else { depth };
        let end = wall.shifted(0., 0., 0., angle).shifted(0., 0., d * 0.5, 0.);
        end.part(b, Rock, MORTAR, [0., h * 0.5, -0.121], [w, h, 0.242]);
        stonework(b, r, end, w, h);
        let roof_h = 1.87;
        if side {
            b.tri(
                Plaster,
                LIME[1],
                end.at(-depth * 0.5, eave, 0.),
                end.at(depth * 0.5, eave, 0.),
                end.at(0., eave + roof_h, 0.),
            );
            end.timber(b, UMBER, [0., eave + 0.919, 0.044], [0.108, roof_h, 0.097]);
        }
        for j in -1..=1 {
            casement(
                b,
                r,
                end.shifted(j as f32 * w * 0.275, 3.032, 0.021, 0.),
                0.663,
                0.851,
                false,
            );
        }
        end.timber(b, UMBER, [0., h, 0.057], [w, 0.15, 0.181]);
    }
    // Project the lime plaster storey towards the square over oak corbels.
    f.part(
        b,
        Plaster,
        LIME[1],
        [centre, (eave + h) * 0.5, -depth * 0.5 + 0.106],
        [width, eave - h, depth + 0.212],
    );
    for y in [h, h + 0.187, eave - 0.128] {
        f.timber(
            b,
            r.pick(OAK),
            [centre, y, 0.231],
            [width + 0.123, 0.117, 0.148],
        );
    }
    for x in [-4.547, -3.33, -2.138, -1.122, 0.013, 1.359, 2.697, 3.862] {
        f.timber(
            b,
            r.pick(OAK),
            [x, (eave + h) * 0.5, 0.268],
            [0.113, eave - h, 0.12],
        );
        if x.abs() < 0.5 {
            continue;
        } // Clear the keystone above the inn.
        f.timber(b, OAK[0], [x, h - 0.074, 0.142], [0.132, 0.146, 0.533]);
        f.rail(
            b,
            OAK[2],
            [x, h - 0.45, 0.045],
            [x, h - 0.102, 0.314],
            0.102,
            0.088,
        );
    }
    for (j, x) in [-3.88, -2.697, -1.652, 0.718, 2.022, 3.274]
        .into_iter()
        .enumerate()
    {
        let g = f.shifted(x, 3.005, 0.217, 0.);
        casement(b, r, g, 0.598, 0.887, false);
        if matches!(j, 1 | 3 | 5) {
            flowers(b, r, g);
        }
    }
    lamp(b, Frame::new([-2.72, 1.94, -8.06], 0.119), true);
    for (x, y, z, drop, w) in [
        (-3.892, 4.217, 0.481, 2.861, 0.81),
        (-0.711, 3.217, 0.393, 0.862, 0.713),
        (2.676, 2.854, 0.359, 2.879, 0.562),
        (3.862, 3.954, 0.384, 2.318, 0.487),
        (1.376, 2.757, 0.359, 0.829, 0.365),
    ] {
        garden::vine(b, r, f.shifted(x, y, z, 0.), drop, w);
    }
    let bench = f.shifted(3.21, 0., 0.455, 0.);
    for x in [-0.428, 0.428] {
        bench.timber(b, OAK[2], [x, 0.211, 0.], [0.086, 0.422, 0.284]);
    }
    bench.timber(b, OAK[1], [0., 0.44, 0.], [1.107, 0.066, 0.379]);
    well::tub(b, r, f.at(-2.516, 0.0, 0.392), 0.321, 0.866, true);
    well::tub(b, r, f.at(-2.046, 0.0, 0.722), 0.198, 0.433, false);
    roof(
        b,
        r,
        wall.shifted(0., eave, 0.108, 0.),
        width + 0.602,
        depth + 0.922,
        2.038,
        0.238,
    );
    chimney(b, r, wall.shifted(1.79, 6.019, -0.454, 0.));
}

/// A stepped, overhanging bay above the left half of the stairway. The
/// open passage under it continues to the landing behind the two piers.
fn loggia(b: &mut Batch, r: &mut Rng) {
    let f = Frame::new([1.019, 0., -13.28], 0.);
    let w = 2.972;
    let d = 3.539;
    let eave = 4.697;
    let rise = 1.923;
    let base = 3.429;
    for (z, h) in [(0., 0.), (-3.3, 1.12)] {
        let x = 1.361;
        f.timber(b, OAK[1], [x, (base + h) * 0.5, z], [0.19, base - h, 0.188]);
        f.part(b, Rock, PALE[1], [x, h + 0.269, z], [0.294, 0.538, 0.296]);
        f.part(b, Rock, PALE[2], [x, h + 0.553, z], [0.316, 0.108, 0.328]);
        f.rail(
            b,
            UMBER,
            [x, base - 0.499, z],
            [x - 0.463, base - 0.086, z],
            0.146,
            0.151,
        );
        f.timber(b, OAK[0], [0.422, base - 0.059, z], [2.25, 0.182, 0.194]);
    }
    f.part(
        b,
        Plaster,
        LIME[0],
        [0., (base + eave) * 0.5, -d * 0.5],
        [w, eave - base, d],
    );
    for z in [0., -d] {
        let g = f.shifted(0., 0., z, if z == 0. { 0. } else { PI });
        b.tri(
            Plaster,
            LIME[1],
            g.at(-w * 0.5, eave, 0.),
            g.at(w * 0.5, eave, 0.),
            g.at(0., eave + rise, 0.),
        );
        for y in [base, eave] {
            g.timber(b, OAK[2], [0., y, 0.046], [w + 0.118, 0.124, 0.127]);
        }
        for x in [-1.433, -0.474, 0.453, 1.431] {
            g.timber(
                b,
                r.pick(OAK),
                [x, (base + eave) * 0.5, 0.059],
                [0.104, eave - base, 0.143],
            );
        }
        for x in [-0.962, 0., 0.935] {
            casement(b, r, g.shifted(x, 3.639, 0.008, 0.), 0.497, 0.761, false);
        }
        for s in [-1., 1.] {
            g.rail(
                b,
                UMBER,
                [w * 0.5 * s, eave, 0.041],
                [0., rise + eave, 0.041],
                0.151,
                0.129,
            );
            g.rail(
                b,
                OAK[0],
                [s * 1.052, eave + 0.075, 0.048],
                [s * 0.299, eave + 0.903, 0.048],
                0.092,
                0.075,
            );
            g.timber(
                b,
                OAK[1],
                [s * 0.303, eave + 0.709, 0.044],
                [0.076, 1.403, 0.085],
            );
        }
        casement(
            b,
            r,
            g.shifted(0., eave + 0.263, 0.012, 0.),
            0.393,
            0.681,
            false,
        );
    }
    let right = f.shifted(w * 0.5, 0., -d * 0.5, FRAC_PI_2);
    right.timber(b, OAK[2], [0., base, 0.021], [d, 0.128, 0.13]);
    for x in [-0.863, 0.863] {
        casement(b, r, right.shifted(x, 3.654, 0., 0.), 0.528, 0.71, true);
    }
    garden::vine(b, r, f.shifted(-0.855, 3.505, 0.176, 0.), 1.725, 0.731);
    garden::vine(b, r, f.shifted(1.34, 3.568, 0.143, 0.), 2.845, 0.254);
    roof(
        b,
        r,
        f.shifted(0., eave, -d * 0.5, FRAC_PI_2),
        d + 0.601,
        w + 0.416,
        rise + 0.261,
        0.208,
    );
}

fn house(
    b: &mut Batch,
    r: &mut Rng,
    bounds: [f32; 4],
    base: f32,
    eave: f32,
    along_z: bool,
    close: bool,
) {
    let [x0, z0, x1, z1] = bounds;
    let root = Frame::new([(x0 + x1) * 0.5, base, (z0 + z1) * 0.5], 0.);
    let w = x1 - x0;
    let d = z1 - z0;
    let width = if along_z { d } else { w };
    let depth = if along_z { w } else { d };
    let pigment = r.pick(LIME);
    let slope = r.range(0.249, 0.337);
    let rise = depth * if close && base > 1. { 0.146 } else { slope };
    let beam = r.unit() < 0.701;
    for j in 0..4 {
        let side = j % 2 == 1;
        let width = if side { d } else { w };
        let reach = if side { w } else { d };
        let f = root
            .shifted(0., 0., 0., j as f32 * FRAC_PI_2)
            .shifted(0., 0., reach * 0.5, 0.);
        let gable = if along_z != side { rise } else { 0. };
        let plan = facade::Elevation {
            width,
            eave,
            lime: pigment,
            beam,
            entrance: !side,
            gable,
        };
        facade::build(b, r, f, plan);
    }
    let top = root.shifted(0., eave, 0., if along_z { FRAC_PI_2 } else { 0. });
    backstreet::drains(b, r, top, width, depth);
    let tile = if close { 0.246 } else { 0.323 };
    roof(
        b,
        r,
        top,
        width + 0.612,
        depth + 0.621,
        rise * (1. + 0.621 / depth),
        tile,
    );
    chimney(
        b,
        r,
        top.shifted(width * 0.271, rise + 0.091, -depth * 0.089, 0.),
    );
}

fn campanile(b: &mut Batch, r: &mut Rng) {
    let f = Frame::new([14.43, 0., -34.516], -0.28);
    let height = 8.973;
    let w = 2.466;
    let stone = LIME[2];
    f.part(b, Plaster, stone, [0., height * 0.5, 0.], [w, height, w]);
    for j in 0..4 {
        let g = f
            .shifted(0., 0., 0., j as f32 * FRAC_PI_2)
            .shifted(0., 0., w * 0.5, 0.);
        for s in [-1., 1.] {
            for i in 0..14 {
                let x = (w * 0.5 - 0.112) * s;
                let y = 4.514 + i as f32 * 0.311;
                g.part(
                    b,
                    Rock,
                    r.pick(STONE),
                    [x, y, 0.027],
                    [if i % 2 == 0 { 0.274 } else { 0.417 }, 0.303, 0.165],
                );
            }
            g.part(
                b,
                Plaster,
                stone,
                [s * 0.917, height + 1.123, -0.183],
                [0.636, 2.246, 0.366],
            );
        }
        arch(
            b,
            r,
            g.shifted(0., height, 0., 0.),
            [0.601, 1.203, 0.163, 2.246, 0.344],
        );
        g.part(
            b,
            Dark,
            DARK,
            [0., height - 0.897, 0.022],
            [0.281, 0.69, 0.041],
        );
        g.part(
            b,
            Rock,
            PALE[1],
            [0., height - 1.273, 0.069],
            [0.447, 0.136, 0.183],
        );
        for i in -3..=3 {
            g.part(
                b,
                Rock,
                PALE[1],
                [i as f32 * 0.35, height - 0.221, 0.103],
                [0.181, 0.244, 0.203],
            );
        }
    }
    for y in [height, height + 2.251] {
        f.part(b, Rock, PALE[0], [0., y, 0.], [2.783, 0.188, 2.783]);
        f.part(
            b,
            Rock,
            STONE[2],
            [0., y - 0.128, 0.],
            [2.614, 0.074, 2.614],
        );
    }
    f.timber(b, UMBER, [0., height + 1.565, 0.], [2.214, 0.274, 0.196]);
    turned(
        b,
        Metal,
        0x64513c,
        f.at(0., height + 0.411, 0.),
        &[
            [0.52, 0.012],
            [0.519, 0.107],
            [0.428, 0.169],
            [0.349, 0.466],
            [0.31, 0.836],
            [0.279, 0.922],
            [0.093, 1.018],
            [0.082, 1.123],
        ],
        28,
    );
    b.ellipsoid(Metal, IRON, f.at(0., height + 0.339, 0.), [0.159; 3], 12);
    let peak = height + 3.517;
    for i in 0..4 {
        let g = f.shifted(0., height + 2.349, 0., i as f32 * FRAC_PI_2);
        b.tri(
            Tile,
            TILE[2],
            g.at(-1.523, 0., 1.523),
            g.at(1.523, 0., 1.523),
            g.at(0., 1.168, 0.),
        );
        for j in 0..8 {
            let v = j as f32 * 0.125;
            b.rod(
                Tile,
                r.pick(TILE),
                g.at(-1.523 * (1. - v), 1.168 * v, 1.523 * (1. - v)),
                g.at(1.523 * (1. - v), 1.168 * v, 1.523 * (1. - v)),
                0.041,
                8,
            );
        }
        b.rod(
            Tile,
            TILE[5],
            g.at(1.523, 0., 1.523),
            g.at(0., 1.168, 0.),
            0.068,
            9,
        );
    }
    b.rod(
        Metal,
        IRON,
        f.at(0., peak, 0.),
        f.at(0., peak + 0.646, 0.),
        0.025,
        7,
    );
    b.ellipsoid(Metal, BRASS, f.at(0., peak + 0.212, 0.), [0.171; 3], 12);
}

pub(super) fn district(b: &mut Batch, r: &mut Rng) {
    inn(b, r);
    loggia(b, r);
    house(b, r, [-5.55, -20.4, 0.46, -12.39], 0., 4.18, false, true);
    house(b, r, [5.50, -11.63, 11.50, -4.92], 0., 4.23, false, true);
    house(b, r, [5.50, -17.8, 11.50, -11.63], 0., 4.074, true, true);
    house(b, r, [5.16, -24., 11.50, -17.8], 1.12, 3.994, false, true);
    house(b, r, [-5.55, -25.5, 0.46, -20.4], 1.12, 4.379, true, false);
    house(b, r, [-6., -30., 1.937, -25.5], 1.12, 4.302, false, false);
    house(b, r, [1.937, -30., 10., -25.5], 1.12, 3.92, false, false);
    // Houses along the west entrance, the opposite side of the square and
    // the outer road. The west-east crossing runs between them at z = 0.
    for (bounds, eave, z) in [
        ([-15., -12.88, -9., -5.7], 4.381, true),
        ([-22., -10.65, -16., -4.18], 4.151, false),
        ([-13., 3., -7., 8.85], 4.663, true),
        ([-6., 4., 0.9, 9.5], 4.125, false),
        ([3.8, 3.8, 10.4, 9.72], 4.475, true),
        ([12.4, -8.25, 18.3, -1.62], 4.372, false),
        ([-13., -23., -6., -16.2], 4.507, true),
    ] {
        house(b, r, bounds, 0., eave, z, false);
    }
    campanile(b, r);
    backstreet::gateway(b, r);
}
