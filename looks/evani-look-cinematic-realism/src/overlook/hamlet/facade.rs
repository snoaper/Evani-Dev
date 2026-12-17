//! The shell is cut around each casement. The door, light wells, returns
//! and plinth are adjoining surfaces rather than layers on a solid box.
use super::*;

pub(super) struct Storeys {
    pub width: f32,
    pub height: f32,
    pub plinth: f32,
    pub footing: f32,
    pub entry: bool,
}

/// One stone occupies its whole cell. The boundary meets its neighbours on
/// the mortar plane. The chipped shoulder projects beyond that plane. The
/// thirteen indexed vertices serve the bed, exposed face and all four joints.
fn rubble(mesh: &mut Mesh, r: &mut Rng, f: Wall, rect: [f32; 4]) {
    let [l, a, h, d] = rect;
    let centre = f.at((h + l) * 0.5, (a + d) * 0.5, r.range(0.034, 0.051));
    let first = mesh.vertices.len() as u32;
    vertex(mesh, centre, f.out);
    let chip = ((h - l).min(d - a) * 0.16).min(0.041);
    for (x, y, s, t) in [
        (l, a, -1., -1.),
        (h, a, 1., -1.),
        (h, d, 1., 1.),
        (l, d, -1., 1.),
    ] {
        let side = f.vector(s, t, 0.);
        vertex(mesh, f.at(x, y, 0.), unit(add(side, mul(f.out, 0.71))));
        let u = r.range(0.63, 1.55) * chip;
        let v = r.range(0.15, 0.43) * chip;
        let mut shoulder = |dx: f32, dy: f32| {
            let p = f.at(x - s * dx, y - t * dy, r.range(0.016, 0.038));
            let n = f.vector(s * dy / chip, t * dx / chip, 2.4);
            vertex(mesh, p, unit(n));
        };
        if s == t {
            shoulder(v, u);
            shoulder(u, v);
        } else {
            shoulder(u, v);
            shoulder(v, u);
        }
    }
    for j in 0..4 {
        let k = first + 1 + 3 * j;
        let next = first + 1 + 3 * ((j + 1) % 4);
        mesh.indices.extend([
            k,
            next,
            next + 1,
            k,
            next + 1,
            k + 2,
            k,
            k + 2,
            k + 1,
            first,
            k + 1,
            k + 2,
            first,
            k + 2,
            next + 1,
        ]);
    }
}

/// Below the door the retaining stones are larger and laid in deeper lifts.
/// A running bond staggers the joints even on the narrowest end wall.
pub(super) fn courses(b: &mut Batch, r: &mut Rng, f: Wall, rect: [f32; 4]) {
    let [left, low, right, top] = rect;
    let mut bottom = low;
    while bottom < top {
        let scale = if bottom < -0.33 { 1.55 } else { 1. };
        let row = if top - bottom < 0.325 * scale {
            top
        } else {
            bottom + r.range(0.173, 0.259) * scale
        };
        let mut l = left;
        while l < right {
            let h = if right - l < 0.627 * scale {
                right
            } else {
                l + r.range(0.281, 0.509) * scale
            };
            let mesh = b.mesh(Rock, r.pick(QUARRY));
            rubble(mesh, r, f, [l, bottom, h, row]);
            l = h;
        }
        bottom = row;
    }
}

fn reveal(b: &mut Batch, f: Wall, w: f32, h: f32, depth: f32) {
    for s in [-1., 1.] {
        let x = w * 0.5 * s;
        let y = if s > 0. { h } else { 0. };
        let t = h - y;
        b.quad(
            Rock,
            QUARRY[0],
            f.at(x, y, 0.),
            f.at(x, y, -depth),
            f.at(x, t, -depth),
            f.at(x, t, 0.),
        );
        b.quad(
            Rock,
            QUARRY[0],
            f.at(x, y, 0.),
            f.at(-x, y, 0.),
            f.at(-x, y, -depth),
            f.at(x, y, -depth),
        );
    }
}

fn shutter(b: &mut Batch, f: Wall, finish: Finish, w: f32, h: f32, sign: f32) {
    let centre = sign * w * 0.5;
    let frame = f.shift(centre, 0., 0.);
    let col = finish.paint;
    let half = w * 0.5;
    b.quad(
        Wood,
        finish.oak,
        frame.at(-half, 0., -0.012),
        frame.at(-half, h, -0.012),
        frame.at(half, h, -0.012),
        frame.at(half, 0., -0.012),
    );
    for x in [-half, half - 0.038] {
        frame.trim(b, Wood, col, [x, 0., x + 0.038, h], [-0.012, 0.025]);
    }
    let inside = half - 0.038;
    if finish.louvres {
        let count = (h / 0.093).round() as i32;
        let pitch = h / count as f32;
        for i in 0..count {
            let y = i as f32 * pitch;
            let v = y + pitch;
            b.quad(
                Wood,
                col,
                frame.at(-inside, y, 0.019),
                frame.at(inside, y, 0.019),
                frame.at(inside, v, -0.009),
                frame.at(-inside, v, -0.009),
            );
            b.quad(
                Wood,
                finish.oak,
                frame.at(-inside, y, -0.009),
                frame.at(inside, y, -0.009),
                frame.at(inside, y, 0.019),
                frame.at(-inside, y, 0.019),
            );
        }
    } else {
        for j in 0..3 {
            let u = inside * 2. / 3.;
            let l = -inside + j as f32 * u;
            frame.trim(b, Wood, col, [l, 0., l + u, h], [-0.012, 0.013]);
        }
        frame.brace(
            b,
            col,
            [-inside * sign, 0.183 * h],
            [inside * sign, 0.816 * h],
            0.043,
            0.021,
        );
    }
    for y in [h * 0.142, h * 0.859] {
        frame.trim(
            b,
            Wood,
            col,
            [-half, y - 0.034, half, y + 0.034],
            [0.009, 0.044],
        );
        frame.trim(
            b,
            Metal,
            IRON,
            [
                -w * 0.36 - sign * w * 0.128,
                y - 0.013,
                w * 0.36 - sign * w * 0.128,
                y + 0.013,
            ],
            [0.041, 0.051],
        );
        b.rod(
            Metal,
            IRON,
            f.at(0., y - 0.058, 0.022),
            f.at(0., y + 0.058, 0.022),
            0.013,
            7,
        );
    }
}

fn window(b: &mut Batch, r: &mut Rng, f: Wall, finish: Finish, w: f32, h: f32, shutters: bool) {
    let x = w * 0.5;
    let wood = finish.oak;
    reveal(b, f, w, h, 0.098);
    let rows = if h > 0.827 { 3 } else { 2 };
    let pitch = h / rows as f32;
    // The pair of opening lights have separate panes, a meeting rail,
    // a projecting drip mould and a stone sill with a sloping nose.
    for i in 0..rows {
        let y = i as f32 * pitch;
        for l in [-x, 0.] {
            f.face(b, Glass, r.pick(GLASS), [l, y, l + x, y + pitch], -0.098);
        }
        if i != 0 {
            f.trim(
                b,
                Wood,
                wood,
                [-x, y - 0.012, x, y + 0.012],
                [-0.094, -0.046],
            );
        }
    }
    f.trim(b, Wood, wood, [-0.021, 0., 0.021, h], [-0.098, -0.035]);
    for s in [-1., 1.] {
        let x = s * x;
        f.trim(b, Wood, wood, [x - 0.037, 0., x + 0.037, h], [-0.09, 0.04]);
        if shutters {
            let angle = -s * r.range(0.073, 0.443);
            let pivot = f.shift(x + s * 0.053, 0., 0.048).turn(angle);
            shutter(b, pivot, finish, x.abs() * 0.962, h, s);
        }
    }
    f.trim(
        b,
        Wood,
        wood,
        [-x - 0.037, h - 0.027, x + 0.037, h + 0.057],
        [-0.074, 0.042],
    );
    f.trim(
        b,
        Wood,
        wood,
        [-x - 0.039, -0.021, x + 0.039, 0.032],
        [-0.077, 0.046],
    );
    let col = r.pick(&QUARRY[1..]);
    f.trim(
        b,
        Rock,
        col,
        [-x - 0.095, -0.103, x + 0.095, -0.021],
        [-0.004, 0.145],
    );
    f.trim(
        b,
        Rock,
        col,
        [-x - 0.097, h + 0.057, x + 0.097, h + 0.129],
        [-0.006, 0.095],
    );
}

/// A wrought ring and small convex strike plate on the upper door boards.
fn knocker(b: &mut Batch, f: Wall) {
    let centre = f.at(0., 0.033, -0.076);
    let rim = [
        f.at(0., -0.09, -0.096),
        f.at(0.054, 0.023, -0.096),
        f.at(0., 0.119, -0.096),
        f.at(-0.054, 0.023, -0.096),
    ];
    for j in 0..4 {
        b.tri(Metal, IRON, rim[j], rim[(j + 1) % 4], centre);
    }
    b.ellipsoid(
        Metal,
        BRONZE,
        f.at(0., 0.054, -0.064),
        [0.047, 0.052, 0.076],
        10,
    );
    let mesh = b.mesh(Metal, BRONZE);
    let base = mesh.vertices.len() as u32;
    for i in 0..20 {
        let (s, c) = (i as f32 * TAU / 20.).sin_cos();
        for j in 0..6 {
            let (z, q) = (j as f32 * TAU / 6.).sin_cos();
            let d = 0.056 + 0.009 * q;
            vertex(
                mesh,
                f.at(c * d, s * d, -0.045 + 0.009 * z),
                f.vector(c * q, s * q, z),
            );
            let k = base + i * 6;
            let l = base + ((i + 1) % 20) * 6;
            let t = (j + 1) % 6;
            mesh.indices
                .extend([k + j, l + j, l + t, k + j, l + t, k + t]);
        }
    }
}

/// A tapered herb box on a pair of angle brackets. The stems emerge from
/// the potting soil and each pair of leaves turns relative to the last.
fn herb_box(b: &mut Batch, r: &mut Rng, f: Wall, w: f32) {
    let half = w * 0.52;
    let col = r.pick(&KILN[1..]);
    let lip = 0.209;
    let low = 0.175;
    for s in [-1., 1.] {
        let x = half * s;
        let inside = x * 0.921;
        let p = [
            f.at(x, 0., 0.031),
            f.at(x, 0., lip),
            f.at(inside, -0.158, low),
            f.at(inside, -0.158, 0.031),
        ];
        if s > 0. {
            b.quad(Tile, col, p[0], p[1], p[2], p[3]);
        } else {
            b.quad(Tile, col, p[3], p[2], p[1], p[0]);
        }
        b.beam(
            Metal,
            IRON,
            f.at(inside * 0.784, -0.294, 0.018),
            f.at(inside * 0.784, -0.131, low),
            0.032,
            0.023,
        );
    }
    let bottom = half * 0.921;
    b.quad(
        Tile,
        col,
        f.at(-bottom, -0.158, low),
        f.at(bottom, -0.158, low),
        f.at(half, 0., lip),
        f.at(-half, 0., lip),
    );
    b.quad(
        Tile,
        col,
        f.at(-bottom, -0.158, 0.031),
        f.at(bottom, -0.158, 0.031),
        f.at(bottom, -0.158, low),
        f.at(-bottom, -0.158, low),
    );
    b.quad(
        Dark,
        SHADE,
        f.at(-half, 0., lip),
        f.at(half, 0., lip),
        f.at(half, 0., 0.031),
        f.at(-half, 0., 0.031),
    );
    f.trim(
        b,
        Tile,
        col,
        [-half - 0.011, -0.034, half + 0.011, 0.016],
        [0.174, 0.222],
    );
    for i in 0..12 {
        let x = r.range(-0.87, 0.87) * half;
        let p = f.at(x, 0., r.range(0.151, 0.19));
        let q = f.at(
            x + r.range(-0.063, 0.063),
            r.range(0.136, 0.297),
            r.range(0.191, 0.224),
        );
        b.rod(Leaf, 0x515d35, p, q, 0.003, 4);
        for j in 0..6 {
            let at = lerp(p, q, (j as f32 + 0.47) / 6.);
            let theta = i as f32 * 2.399 + j as f32 * 1.651;
            let end = add(
                at,
                f.vector(
                    0.092 * theta.sin(),
                    r.range(-0.046, 0.043),
                    0.054 * theta.cos(),
                ),
            );
            let across = mul(unit(cross(sub(end, at), [0., 1., 0.])), 0.018);
            let centre = lerp(at, end, 0.398);
            let vein = add(centre, [0., 0.009, 0.]);
            let col = r.pick(&[0x515d35, 0x656e45, 0x828455]);
            for sign in [-1., 1.] {
                let edge = add(centre, mul(across, sign));
                b.tri(Leaf, col, at, edge, vein);
                b.tri(Leaf, col, vein, edge, end);
                b.tri(Leaf, col, at, vein, edge);
                b.tri(Leaf, col, vein, end, edge);
            }
        }
    }
}

pub(super) fn door(b: &mut Batch, r: &mut Rng, f: Wall, finish: Finish, w: f32, h: f32) {
    let x = w * 0.5;
    reveal(b, f, w, h, 0.128);
    let col = finish.oak;
    // The opening is filled with tongued vertical boards in a deep frame.
    for i in 0..8 {
        let l = i as f32 * w / 8. - x;
        f.trim(
            b,
            Wood,
            r.pick(&OAK[1..4]),
            [l, 0., l + w / 8., h],
            [-0.128, -0.098],
        );
    }
    for side in [-1., 1.] {
        let x = x * side;
        f.trim(b, Wood, col, [x - 0.046, 0., x + 0.046, h], [-0.123, 0.042]);
        let y = (0.5 + 0.322 * side) * h;
        f.trim(
            b,
            Wood,
            col,
            [-w * 0.45, y - 0.056, w * 0.45, y + 0.056],
            [-0.101, -0.071],
        );
        f.trim(
            b,
            Metal,
            IRON,
            [-w * 0.438, y - 0.023, w * 0.181, y + 0.023],
            [-0.072, -0.056],
        );
        for i in 0..4 {
            b.ellipsoid(
                Metal,
                IRON,
                f.at(w * (-0.367 + i as f32 * 0.163), y, -0.055),
                [0.023, 0.023, 0.013],
                7,
            );
        }
    }
    f.trim(
        b,
        Wood,
        OAK[1],
        [-x - 0.125, h - 0.026, x + 0.125, h + 0.114],
        [-0.069, 0.093],
    );
    f.trim(
        b,
        Rock,
        r.pick(QUARRY),
        [-x - 0.138, -0.076, x + 0.138, 0.006],
        [-0.124, 0.208],
    );
    f.trim(
        b,
        Metal,
        IRON,
        [x - 0.189, h * 0.476, x - 0.113, h * 0.546],
        [-0.099, -0.078],
    );
    knocker(b, f.shift(0., h * 0.668, 0.));
    let knob = f.at(x - 0.151, h * 0.51, -0.059);
    b.ellipsoid(Metal, BRONZE, knob, [0.066, 0.066, 0.071], 11);
}

pub(super) fn wall(b: &mut Batch, r: &mut Rng, f: Wall, finish: Finish, plan: Storeys) {
    let Storeys {
        width,
        height,
        plinth,
        footing,
        entry,
    } = plan;
    let bays = if width > 4.45 && r.unit() < 0.83 {
        3
    } else {
        2
    };
    let pitch = width / bays as f32;
    let left = -width * 0.5;
    let door_bay = if r.unit() < 0.38 { 0 } else { bays - 1 };
    let door_centre = left + (door_bay as f32 + 0.5) * pitch;
    let door_w = r.range(0.874, 0.963);
    let door_h = r.range(1.893, 2.004);
    let plaster = finish.lime;
    if entry {
        let a = door_centre - door_w * 0.5;
        let d = a + door_w;
        courses(b, r, f, [left, -footing, a, plinth]);
        courses(b, r, f, [d, -footing, -left, plinth]);
        courses(b, r, f, [a, -footing, d, 0.076]);
        door(
            b,
            r,
            f.shift(door_centre, 0.076, 0.),
            finish,
            door_w,
            door_h,
        );
    } else {
        courses(b, r, f, [left, -footing, -left, plinth]);
    }
    let levels = if height >= 4.21 { 2 } else { 1 };
    let floor = (height * 0.527).max(2.292);
    let light_w = (pitch * 0.414).clamp(0.596, 0.762);
    let sill = plinth + r.range(0.26, 0.37);
    let second = sill * 0.793;
    let loft = levels == 1 && height > 3.32;
    for storey in 0..levels {
        let bottom = if storey == 0 { plinth } else { floor };
        let top = if storey == 0 && levels == 2 {
            floor
        } else {
            height
        };
        for i in 0..bays {
            let a = left + pitch * i as f32;
            let d = a + pitch;
            let x = (a + d) * 0.5;
            let passage = entry && storey == 0 && i == door_bay;
            let y = if passage {
                bottom
            } else if storey == 0 {
                sill
            } else {
                floor + second
            };
            let w = if passage { door_w } else { light_w };
            let lintel = if passage {
                door_h + 0.076
            } else {
                (y + r.range(0.83, 1.143)).min(top - 0.221)
            };
            if !passage {
                f.face(b, Plaster, plaster, [a, bottom, d, y], 0.);
                let shutters = (i + storey) % 2 == 0 || r.unit() > 0.31;
                window(b, r, f.shift(x, y, 0.), finish, w, lintel - y, shutters);
            }
            f.face(b, Plaster, plaster, [a, y, x - w * 0.5, lintel], 0.);
            f.face(b, Plaster, plaster, [x + w * 0.5, y, d, lintel], 0.);
            if loft {
                let v = height - 0.812;
                let u = height - 0.413;
                let l = light_w * 0.446;
                f.face(b, Plaster, plaster, [a, lintel, d, v], 0.);
                f.face(b, Plaster, plaster, [a, v, x - l, u], 0.);
                f.face(b, Plaster, plaster, [x + l, v, d, u], 0.);
                f.face(b, Plaster, plaster, [a, u, d, top], 0.);
                window(b, r, f.shift(x, v, 0.), finish, 2. * l, u - v, false);
            } else {
                f.face(b, Plaster, plaster, [a, lintel, d, top], 0.);
            }
        }
    }
    if entry && (finish.framed || finish.louvres) {
        let other = if door_bay == 0 { 1 } else { 0 };
        let x = left + pitch * (other as f32 + 0.5);
        herb_box(b, r, f.shift(x, sill - 0.086, 0.), light_w);
    }
    if finish.framed {
        for i in 0..=bays {
            let x = left + pitch * i as f32;
            let l = (x - 0.052).max(left);
            let h = (x + 0.052).min(-left);
            f.trim(
                b,
                Wood,
                finish.oak,
                [l, plinth, h, height - 0.067],
                [-0.017, 0.055],
            );
        }
        if levels == 2 {
            f.trim(
                b,
                Wood,
                finish.oak,
                [left, floor - 0.067, -left, floor + 0.067],
                [-0.019, 0.063],
            );
            for s in [-1., 1.] {
                let x = (width * 0.5 - 0.078) * s;
                f.brace(
                    b,
                    finish.oak,
                    [x, floor + 0.45],
                    [x - s * 0.426, floor + 0.056],
                    0.075,
                    0.029,
                );
            }
        }
    } else {
        // Alternating long- and short-faced corner stones on limewashed homes.
        for s in [-1., 1.] {
            let n = ((height - plinth) / 0.274).round() as i32;
            let dy = (height - plinth) / n as f32;
            for j in 0..n {
                let y = plinth + dy * j as f32;
                let x = -left * s;
                let inner = x - s * if j % 2 == 0 { 0.228 } else { 0.139 };
                rubble(
                    b.mesh(Rock, r.pick(QUARRY)),
                    r,
                    f,
                    [x.min(inner), y, x.max(inner), y + dy],
                );
            }
        }
    }
    f.trim(
        b,
        Wood,
        finish.oak,
        [left, height - 0.109, -left, height],
        [-0.041, 0.056],
    );
}
