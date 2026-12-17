//! Packed market trays. The first course sits on the boards. Each piece
//! in the second course settles against its neighbours below.
use super::*;

pub(super) fn blade(b: &mut Batch, root: P, tip: P, width: f32, col: u32) {
    let dir = unit(sub(tip, root));
    let side = unit(cross([0.37, 0.88, 0.21], dir));
    let up = unit(cross(dir, side));
    let mid = lerp(root, tip, 0.437);
    let rim = [
        root,
        sub(mid, mul(side, width)),
        tip,
        add(mid, mul(side, width)),
    ];
    for i in 0..4 {
        let (a, t) = (rim[i], rim[(i + 1) % 4]);
        b.tri(Leaf, col, a, t, add(mid, mul(up, width * 0.38)));
        b.tri(Leaf, col, t, a, sub(mid, mul(up, width * 0.089)));
    }
}

pub(super) fn planter(b: &mut Batch, r: &mut Rng, p: P) {
    b.rod(Dark, SOIL, add(p, [0., -0.032, 0.]), p, 0.177, 16);
    for i in 0..28 {
        let a = i as f32 * 2.39996;
        let ring = r.range(0.055, 0.17);
        let point = |d: f32, h| add(p, [ring * d * a.sin(), h, ring * d * a.cos()]);
        let root = point(0.78, -0.009);
        let end = point(1.33, r.range(0.135, 0.306) - 0.398 * ring);
        b.rod(Leaf, r.pick(HERBS), root, end, 0.0034, 5);
        for j in 0..5 {
            let at = lerp(root, end, j as f32 * 0.178);
            let angle = a + j as f32 * 2.39;
            let tip = add(
                at,
                mul(
                    [angle.sin(), r.range(-0.49, 0.87), angle.cos()],
                    r.range(0.061, 0.121),
                ),
            );
            blade(b, at, tip, 0.022, r.pick(HERBS));
        }
        if i % 3 != 0 {
            let col = r.pick(BLOOMS);
            for j in 0..6 {
                let t = a + TAU * j as f32 / 6.;
                let petal = [t.sin() * 0.027, r.range(0.003, 0.021), t.cos() * 0.027];
                blade(b, end, add(end, petal), 0.012, col);
            }
            b.ellipsoid(Paint, BLOOMS[2], end, [0.019, 0.014, 0.019], 8);
        }
    }
}

fn crate_boards(b: &mut Batch, f: Frame, high: bool) {
    let back = if high { 0.146 } else { 0.118 };
    for k in -2..=2 {
        f.timber(
            b,
            OAK[(k + 2) as usize],
            [0., 0.009, k as f32 * 0.075],
            [0.447, 0.018, 0.073],
        );
    }
    for s in [-1., 1.] {
        let x = 0.224 * s;
        for t in [-1., 1.] {
            f.timber(
                b,
                OAK[4],
                [x, back * 0.5, 0.178 * t],
                [0.018, back + 0.006, 0.019],
            );
            for h in [0.027, 0.061] {
                b.rod(
                    Metal,
                    IRON,
                    f.at(x, h, 0.194 * t),
                    f.at(x, h, 0.201 * t),
                    0.0045,
                    6,
                );
            }
        }
        // End handles leave a real opening between the blocks and the bar.
        f.timber(b, OAK[1], [x, 0.033, 0.], [0.013, 0.064, 0.341]);
        for t in [-1., 1.] {
            f.timber(
                b,
                OAK[0],
                [x, 0.073 + 0.5 * (back - 0.095), 0.123 * t],
                [0.013, back - 0.095, 0.098],
            );
        }
        f.timber(b, OAK[1], [x, back - 0.009, 0.], [0.014, 0.018, 0.34]);
        for i in 0..2 {
            let col = if i == 0 { OAK[2] } else { OAK[4] };
            f.timber(
                b,
                col,
                [0., 0.018 + i as f32 * 0.038, 0.192 * s],
                [0.462, 0.032, 0.012],
            );
        }
    }
    f.timber(
        b,
        OAK[0],
        [0., 0.079 + (back - 0.079) * 0.5, -0.192],
        [0.462, back - 0.079, 0.012],
    );
}

/// A shallow willow hamper. Alternating courses bend in and out of the
/// uprights. The rounded corners leave room for the open handholds.
fn wicker(b: &mut Batch, f: Frame) {
    const N: usize = 48;
    let rim = |i: usize, y: f32, offset: f32| {
        let a = TAU * (i % N) as f32 / N as f32;
        let curve = |s: f32| s.signum() * s.abs().sqrt();
        let k = 0.963 + 0.42 * y;
        f.at(
            (0.232 * k + offset) * curve(a.sin()),
            y,
            (0.193 * k + offset) * curve(a.cos()),
        )
    };
    for i in 0..N {
        let j = i + 1;
        b.tri(
            Wood,
            UMBER,
            f.at(0., 0.016, 0.),
            rim(i, 0.016, 0.),
            rim(j, 0.016, 0.),
        );
        b.tri(
            Wood,
            OAK[1],
            f.at(0., 0.002, 0.),
            rim(j, 0.002, 0.),
            rim(i, 0.002, 0.),
        );
        for row in 0..7 {
            let h = row as f32 * 0.013 + 0.001;
            let a = if (i + row) % 4 < 2 { 0.0023 } else { -0.0023 };
            let t = if (j + row) % 4 < 2 { 0.0023 } else { -0.0023 };
            let col = [0xbb884a, 0x96663b, 0xc4985a][row % 3];
            b.quad(
                Wood,
                col,
                rim(i, h, a),
                rim(j, h, t),
                rim(j, h + 0.0124, t),
                rim(i, h + 0.0124, a),
            );
            b.quad(
                Wood,
                OAK[4],
                rim(j, h, t - 0.005),
                rim(i, h, a - 0.005),
                rim(i, h + 0.0124, a - 0.005),
                rim(j, h + 0.0124, t - 0.005),
            );
        }
        if i % 2 == 0 {
            b.rod(
                Wood,
                0x96663b,
                rim(i, 0.002, 0.),
                rim(i, 0.096, 0.),
                0.004,
                6,
            );
        }
    }
    // Sweep each hoop as one piece with separated ends hidden by a handle.
    for y in [0.012, 0.093] {
        let mut path: Vec<_> = (1..N).map(|i| (rim(i, y, 0.), 0.0065)).collect();
        path.insert(0, (add(rim(0, y, 0.), [0.001, 0., 0.]), 0.0065));
        path.push((add(rim(0, y, 0.), [-0.001, 0., 0.]), 0.0065));
        b.tube(Wood, 0xbb884a, &path, 6);
    }
    for s in [-1., 1.] {
        let x = s * 0.228;
        b.tube(
            Wood,
            0xc4985a,
            &[
                (f.at(x, 0.058, -0.068), 0.006),
                (f.at(x, 0.137, -0.062), 0.007),
                (f.at(x, 0.157, 0.), 0.007),
                (f.at(x, 0.137, 0.062), 0.007),
                (f.at(x, 0.058, 0.068), 0.006),
            ],
            6,
        );
    }
}

#[derive(Clone, Copy, Default)]
struct Fruit {
    x: f32,
    z: f32,
    base: f32,
    radius: f32,
    height: f32,
}
impl Fruit {
    fn on(self, other: Self, kind: usize) -> f32 {
        let d = (self.x - other.x).hypot(self.z - other.z);
        let r = d / (self.radius + other.radius);
        if r >= 1. {
            return 0.;
        }
        let seat = if kind == 2 { 0.37 } else { 0.48 };
        other.base + seat * other.height - 0.5 * self.height
            + (1. - r * r).sqrt() * 0.48 * (self.height + other.height)
    }

    /// The meridians vary for apples, oranges, pears, plums and onions.
    /// Stems settle into the dimple rather than balancing above it.
    fn draw(self, b: &mut Batch, f: Frame, kind: usize, col: u32, spin: f32) -> P {
        const N: usize = 12;
        let profile = [
            [0.49, 0.82, 0.98, 1., 0.895, 0.56],
            [0.43, 0.79, 0.98, 0.97, 0.78, 0.43],
            [0.62, 0.95, 1., 0.73, 0.43, 0.32],
            [0.41, 0.79, 0.97, 0.96, 0.76, 0.39],
            [0.46, 0.83, 1., 0.94, 0.66, 0.25],
        ][kind];
        let h = self.height;
        let r = self.radius;
        let tip = if kind == 0 { 0.893 } else { 0.997 };
        let at = |x: f32, y: f32, z: f32| {
            f.at(
                self.x + r * (x + 0.12 * y * spin.cos()),
                self.base + h * y,
                self.z + r * (z + 0.09 * y * spin.sin()),
            )
        };
        let mut points = [[0.; 3]; 6 * N + 2];
        points[0] = at(0., 0., 0.);
        for (row, (scale, y)) in profile
            .into_iter()
            .zip([0.061, 0.21, 0.412, 0.637, 0.809, 0.947])
            .enumerate()
        {
            for j in 0..N {
                let a = TAU * j as f32 / N as f32;
                let axis = if kind == 3 { 2. } else { 5. };
                let rib = scale * (1. + 0.039 * (axis * a + spin).sin());
                points[1 + row * N + j] = at(rib * a.sin(), y, rib * a.cos());
            }
        }
        let last = points.len() - 1;
        points[last] = at(0., tip, 0.);
        let mesh = b.mesh(Paint, col);
        let offset = mesh.vertices.len() as u32;
        let mut normals = [[0.; 3]; 6 * N + 2];
        let mut stitch = |a: usize, d: usize, e: usize| {
            let n = cross(sub(points[d], points[a]), sub(points[e], points[a]));
            for idx in [a, d, e] {
                normals[idx] = add(normals[idx], n);
                mesh.indices.push(offset + idx as u32);
            }
        };
        for j in 0..N {
            let a = 1 + j;
            let next = 1 + (j + 1) % N;
            stitch(0, next, a);
            for k in 0..5 {
                let (i, t) = (a + k * N, next + k * N);
                stitch(i, t, t + N);
                stitch(i, t + N, i + N);
            }
            stitch(a + 5 * N, next + 5 * N, last);
        }
        for ([x, y, z], normal) in points.into_iter().zip(normals) {
            let [u, v, w] = unit(normal);
            mesh.vertices.push([x, y, z, u, v, w]);
        }
        let root = points[last];
        let stem = add(
            root,
            [
                0.009 * spin.cos(),
                if kind == 4 { 0.022 } else { 0.015 },
                0.009 * spin.sin(),
            ],
        );
        if !matches!(kind, 1 | 3) {
            b.rod(
                Wood,
                if kind == 4 { OAK[4] } else { UMBER },
                root,
                stem,
                0.0027,
                5,
            );
        }
        if matches!(kind, 1 | 3) { root } else { stem }
    }
}

pub(super) fn tray(b: &mut Batch, r: &mut Rng, f: Frame, fruit: usize) {
    let kind = fruit % 5;
    let basket = matches!(kind, 2 | 4);
    if basket {
        wicker(b, f);
    } else {
        crate_boards(b, f, kind != 0);
    }
    let palette: &[u32] = match kind {
        0 => &[0xcb4321, 0xb92721, 0x8e2018],
        1 => &[0xf5a534, 0xda7623, 0xc65319],
        2 => &[0x88a23c, 0xb2b233, 0x718239],
        3 => &[0x6e3a58, 0x502e47, 0x893844],
        _ => &[0xc69852, 0xd7ae65, 0xf0cd88],
    };
    let mut lower = [Fruit::default(); 20];
    // Keep detail variation independent from the shared garden stream.
    let mut twist = Rng(r.0 ^ 0x52edaace);
    for layer in 0..2 {
        for i in 0..(5 - layer) {
            for j in 0..(4 - layer) {
                if layer == 1 && r.unit() < 0.19 {
                    continue;
                }
                let x = (i as f32 - 2. + layer as f32 * 0.5) * 0.083 + r.range(-0.003, 0.003);
                let z = (j as f32 - 1.5 + layer as f32 * 0.5) * 0.084 + r.range(-0.003, 0.003);
                let spin = twist.range(0., TAU) + r.range(-0.09, 0.09);
                let radius = r.range(0.0397, 0.0441);
                let col = r.pick(palette);
                let height = radius * [1.78, 1.94, 2.38, 2.04, 1.98][kind];
                let mut q = Fruit {
                    x,
                    z,
                    radius,
                    height,
                    base: if basket { 0.016 } else { 0.018 },
                };
                if layer == 0 {
                    lower[i * 4 + j] = q;
                } else {
                    q.base = lower
                        .iter()
                        .map(|&other| q.on(other, kind))
                        .fold(q.base, f32::max);
                }
                let tip = q.draw(b, f, kind, col, spin);
                if r.unit() < 0.24 {
                    let end = add(tip, [r.range(-0.045, 0.041), 0.017, 0.026]);
                    blade(b, tip, end, 0.012, r.pick(HERBS));
                }
            }
        }
    }
}
