//! A landing, four pierced arches and a small bronze bell. The curved
//! intrados and rear spandrels can be seen through the neighbouring openings.
use super::*;

const HALF: f32 = 1.025;
const FLOOR: f32 = 3.972;
const SPRING: f32 = 5.031;
const RADIUS: f32 = 0.539;
const CORNICE: f32 = 5.832;
const EAVE: f32 = 5.989;
const PEAK: f32 = 7.923;
const VERGE: f32 = 1.142;

fn slit(b: &mut Batch, f: Wall, finish: Finish, h: f32) {
    let x = 0.109;
    f.face(b, Glass, GLASS[1], [-x, 0., x, h], -0.138);
    for s in [-1., 1.] {
        let l = x * s;
        f.trim(
            b,
            Rock,
            QUARRY[3],
            [l - 0.035, -0.028, l + 0.035, h + 0.031],
            [-0.143, 0.047],
        );
    }
    for y in [0., h] {
        f.trim(
            b,
            Rock,
            QUARRY[4],
            [-x - 0.067, y - 0.039, x + 0.067, y + 0.035],
            [-0.142, 0.092],
        );
    }
    f.trim(
        b,
        Wood,
        finish.oak,
        [-0.011, 0., 0.011, h],
        [-0.145, -0.097],
    );
}

fn shaft(b: &mut Batch, r: &mut Rng, f: Wall, finish: Finish, front: bool) {
    let side = HALF;
    let (w, sill, height) = if front {
        (0.451, 0.076, 2.033)
    } else {
        (0.109, 1.043, 0.781)
    };
    facade::courses(b, r, f, [-side, -1.45, -w, 0.829]);
    facade::courses(b, r, f, [w, -1.45, side, 0.829]);
    if front {
        facade::courses(b, r, f, [-w, -1.45, w, sill]);
        facade::door(b, r, f.shift(0., sill, 0.), finish, 2. * w, height);
    } else {
        facade::courses(b, r, f, [-w, -1.45, w, 0.829]);
        f.face(b, Plaster, finish.lime, [-w, 0.829, w, sill], 0.);
        slit(b, f.shift(0., sill, 0.), finish, height);
    }
    let head = sill + height;
    f.face(b, Plaster, finish.lime, [-side, 0.829, -w, head], 0.);
    f.face(b, Plaster, finish.lime, [w, 0.829, side, head], 0.);
    f.face(b, Plaster, finish.lime, [-side, head, side, 2.571], 0.);
    f.face(b, Plaster, finish.lime, [-side, 2.571, -0.109, 3.319], 0.);
    f.face(b, Plaster, finish.lime, [0.109, 2.571, side, 3.319], 0.);
    f.face(b, Plaster, finish.lime, [-0.109, 3.155, 0.109, 3.319], 0.);
    slit(b, f.shift(0., 2.571, 0.), finish, 0.584);
    facade::courses(b, r, f, [-side, 3.319, side, 3.81]);
    for s in [-1., 1.] {
        let x = side * s;
        for i in 0..10 {
            let y = 0.83 + i as f32 * 0.248;
            let u = x - s * if i % 2 == 0 { 0.286 } else { 0.194 };
            f.trim(
                b,
                Rock,
                r.pick(QUARRY),
                [x.min(u), y, x.max(u), y + 0.243],
                [-0.004, 0.055],
            );
        }
    }
    for i in -3..=3 {
        let x = i as f32 * 0.282;
        f.trim(
            b,
            Rock,
            r.pick(QUARRY),
            [x - 0.061, 3.574, x + 0.061, 3.818],
            [0.014, 0.143],
        );
        f.trim(
            b,
            Rock,
            QUARRY[3],
            [x - 0.081, 3.729, x + 0.081, 3.798],
            [0.108, 0.158],
        );
    }
}

fn arch(b: &mut Batch, r: &mut Rng, f: Wall, finish: Finish) {
    let depth = 0.237;
    let inside = HALF - depth;
    let arc = |a: f32, d: f32, z: f32| f.at(d * a.cos(), SPRING + d * a.sin(), z);
    for s in [-1., 1.] {
        let l = s * RADIUS;
        let h = s * HALF;
        let inner = s * inside;
        facade::courses(b, r, f, [l.min(h), FLOOR, l.max(h), CORNICE]);
        // The inside and outside meet at the corners with no dividing wall.
        let (x0, x1) = if s > 0. { (inner, l) } else { (l, inner) };
        b.quad(
            Plaster,
            finish.lime,
            f.at(x0, FLOOR, -depth),
            f.at(x1, FLOOR, -depth),
            f.at(x1, CORNICE, -depth),
            f.at(x0, CORNICE, -depth),
        );
        let (y0, y1) = if s > 0. {
            (SPRING, FLOOR)
        } else {
            (FLOOR, SPRING)
        };
        b.quad(
            Rock,
            QUARRY[1],
            f.at(l, y0, 0.),
            f.at(l, y0, -depth),
            f.at(l, y1, -depth),
            f.at(l, y1, 0.),
        );
        let x = (l + h) * 0.5;
        for y in [FLOOR + 0.113, SPRING - 0.043] {
            f.trim(
                b,
                Rock,
                QUARRY[4],
                [x - 0.269, y - 0.057, x + 0.269, y + 0.049],
                [-0.012, 0.115],
            );
        }
        let x = l + s * 0.058;
        f.trim(
            b,
            Rock,
            QUARRY[2],
            [x - 0.064, FLOOR + 0.162, x + 0.064, SPRING - 0.089],
            [0.015, 0.082],
        );
    }
    for i in 0..17 {
        let a = i as f32 * PI / 17.;
        let t = (i + 1) as f32 * PI / 17.;
        let out = if i == 8 { 0.211 } else { r.range(0.143, 0.171) };
        let col = r.pick(QUARRY);
        let edge = RADIUS + out;
        let z = if i == 8 { 0.131 } else { r.range(0.087, 0.109) };
        let p = arc(a, RADIUS, 0.);
        let q = arc(t, RADIUS, 0.);
        let right = f.at(RADIUS * a.cos(), CORNICE, 0.);
        let left = f.at(RADIUS * t.cos(), CORNICE, 0.);
        b.quad(Plaster, finish.lime, p, right, left, q);
        let rear = |p: P| sub(p, mul(f.out, depth));
        b.quad(
            Plaster,
            finish.lime,
            rear(q),
            rear(left),
            rear(right),
            rear(p),
        );
        b.quad(Rock, QUARRY[1], p, q, rear(q), rear(p));
        // A splayed front voussoir with a narrow lime joint and a deeper
        // keystone. The visible return continues right into the arch.
        let face = [
            arc(a + 0.005, RADIUS - 0.008, z),
            arc(a + 0.005, edge, z),
            arc(t - 0.005, edge, z),
            arc(t - 0.005, RADIUS - 0.008, z),
        ];
        b.quad(Rock, col, face[0], face[1], face[2], face[3]);
        for j in 0..4 {
            let p = face[j];
            let q = face[(j + 1) % 4];
            let u = mul(f.out, -z + 0.002);
            b.quad(Rock, col, add(p, u), add(q, u), q, p);
        }
    }
}

fn bell(b: &mut Batch, f: Wall) {
    // The oak headstock passes through the side piers. The skirt curls
    // inward at its lip to reveal a darker throat and suspended clapper.
    b.beam(
        Wood,
        OAK[1],
        f.at(-0.937, 5.365, 0.),
        f.at(0.937, 5.365, 0.),
        0.18,
        0.173,
    );
    for s in [-1., 1.] {
        b.block(
            Wood,
            OAK[2],
            f.at(0.719 * s, 5.602, 0.),
            [0.101, 0.479, 0.151],
            0.,
        );
        b.beam(
            Wood,
            OAK[2],
            f.at(s * 0.891, 5.067, 0.),
            f.at(s * 0.523, 5.314, 0.),
            0.098,
            0.091,
        );
        b.block(
            Metal,
            IRON,
            f.at(0.116 * s, 5.334, 0.),
            [0.034, 0.267, 0.207],
            0.,
        );
    }
    let centre = f.at(0., 4.299, 0.);
    let section = [
        [0.177, 0.566],
        [0.201, 0.267],
        [0.257, 0.137],
        [0.352, 0.044],
        [0.358, 0.006],
        [0.418, 0.012],
        [0.429, 0.043],
        [0.378, 0.091],
        [0.358, 0.164],
        [0.341, 0.173],
        [0.294, 0.283],
        [0.255, 0.493],
        [0.252, 0.625],
        [0.259, 0.633],
        [0.261, 0.661],
        [0.247, 0.673],
        [0.219, 0.739],
        [0.131, 0.782],
        [0.072, 0.793],
        [0.064, 0.886],
    ];
    b.yaw(Metal, 0x7b6340, lathe(&section, 40), centre, 0.);
    for (d, y) in [(0.352, 0.166), (0.255, 0.652)] {
        b.yaw(
            Metal,
            BRONZE,
            lathe(
                &[
                    [d - 0.005, y - 0.011],
                    [d + 0.011, y],
                    [d - 0.006, y + 0.009],
                ],
                40,
            ),
            centre,
            0.,
        );
    }
    b.rod(
        Metal,
        IRON,
        f.at(0., 4.222, 0.),
        f.at(0., 5.327, 0.),
        0.036,
        12,
    );
    b.ellipsoid(
        Metal,
        BRONZE,
        f.at(0., 4.241, 0.),
        [0.159, 0.177, 0.159],
        14,
    );
    for i in 0..9 {
        let a = TAU * i as f32 / 9.;
        b.ellipsoid(
            Metal,
            BRONZE,
            f.at(0.266 * a.sin(), 4.731, 0.266 * a.cos()),
            [0.029, 0.064, 0.029],
            7,
        );
    }
}

fn spire(b: &mut Batch, r: &mut Rng, f: Wall) {
    let point = |u: f32, v: f32, offset: f32| {
        let w = VERGE * (1. - v);
        f.at(w * u, EAVE + (PEAK - EAVE) * v + offset, w)
    };
    let rows = 12;
    for row in 0..rows {
        let v = row as f32 / rows as f32;
        let t = (row + 1) as f32 / rows as f32;
        let cols = rows - row;
        for j in 0..cols {
            let u = 2. * j as f32 / cols as f32 - 1.;
            let w = 2. * (j + 1) as f32 / cols as f32 - 1.;
            let y = r.range(0.029, 0.049);
            let col = r.pick(&KILN[..3]);
            let p = point(u, v, y);
            let q = point(w, v, y);
            let a = point(u, v, -0.003);
            let d = point(w, v, -0.003);
            b.quad(Tile, col, a, d, q, p);
            if row + 1 == rows {
                b.tri(Tile, col, p, q, point(0., 1., 0.));
            } else {
                b.quad(Tile, col, p, q, point(w, t, 0.), point(u, t, 0.));
            }
        }
        let p = point(1., v, -0.001);
        let q = point(1., t, 0.);
        b.rod(Tile, KILN[1], p, q, 0.055, 10);
    }
}

pub(super) fn build(b: &mut Batch, seed: u32, at: Wall) {
    let finish = Finish::choose(&mut stream(seed, 31));
    let mut face = at;
    for i in 0..4 {
        let wall = face.shift(0., 0., HALF);
        let mut r = stream(seed, 35 + i);
        shaft(b, &mut r, wall, finish, i == 0);
        arch(b, &mut r, wall, finish);
        spire(b, &mut r, face);
        face = face.next();
    }
    for (a, d, w, col) in [
        (3.794, 3.878, 2.26, QUARRY[1]),
        (3.876, FLOOR, 2.348, QUARRY[4]),
        (CORNICE - 0.017, 5.908, 2.249, QUARRY[2]),
        (5.906, EAVE, 2.296, QUARRY[4]),
    ] {
        b.block(Rock, col, at.at(0., (a + d) * 0.5, 0.), [w, d - a, w], 0.);
    }
    bell(b, at);
    b.rod(
        Metal,
        IRON,
        at.at(0., PEAK - 0.12, 0.),
        at.at(0., 8.506, 0.),
        0.018,
        10,
    );
    b.ellipsoid(
        Metal,
        BRONZE,
        at.at(0., 8.084, 0.),
        [0.162, 0.184, 0.162],
        14,
    );
    let pennant = at
        .shift(0., 8.324, 0.)
        .turn(stream(seed, 48).range(-0.55, 0.55));
    let points = [
        pennant.at(-0.032, -0.062, 0.),
        pennant.at(0.33, -0.073, -0.031),
        pennant.at(0.214, 0.011, -0.049),
        pennant.at(0.343, 0.102, -0.017),
        pennant.at(-0.032, 0.121, 0.),
    ];
    for [i, k, t] in [[0, 1, 2], [0, 2, 4], [2, 3, 4]] {
        b.tri(Metal, BRONZE, points[i], points[k], points[t]);
        b.tri(Metal, BRONZE, points[t], points[k], points[i]);
    }
}
