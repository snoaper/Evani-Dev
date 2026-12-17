//! Interlocking clay pan tiles, with the cover roll biased to one side.
//! The eave datum intersects the outside wall. Gutters, verge boards and
//! flashing follow the actual gradient of each roof.
use super::*;

pub(super) fn gable(b: &mut Batch, r: &mut Rng, f: Wall, finish: Finish, span: f32, rise: f32) {
    let edge = span * 0.5;
    let eye = (rise * 0.187).clamp(0.142, 0.239);
    let shoulder = rise * (1. - eye / edge);
    let sill = rise * 0.207;
    let head = rise * 0.618;
    let lime = finish.lime;
    b.tri(
        Plaster,
        lime,
        f.at(-edge, 0., 0.),
        f.at(-eye, 0., 0.),
        f.at(-eye, shoulder, 0.),
    );
    b.tri(
        Plaster,
        lime,
        f.at(eye, 0., 0.),
        f.at(edge, 0., 0.),
        f.at(eye, shoulder, 0.),
    );
    b.tri(
        Plaster,
        lime,
        f.at(-eye, shoulder, 0.),
        f.at(eye, shoulder, 0.),
        f.at(0., rise, 0.),
    );
    f.face(b, Plaster, lime, [-eye, 0., eye, sill], 0.);
    f.face(b, Plaster, lime, [-eye, head, eye, shoulder], 0.);
    f.face(b, Dark, SHADE, [-eye, sill, eye, head], -0.071);
    for s in [-1., 1.] {
        let x = eye * s;
        f.trim(
            b,
            Wood,
            finish.oak,
            [x - 0.029, sill - 0.038, x + 0.029, head + 0.046],
            [-0.078, 0.036],
        );
        f.brace(
            b,
            finish.oak,
            [s * edge, -0.015],
            [0., rise - 0.015],
            0.086,
            0.034,
        );
        if finish.framed {
            f.brace(
                b,
                finish.oak,
                [s * (eye + 0.065), sill],
                [s * edge * 0.55, rise * 0.397],
                0.069,
                0.026,
            );
        }
    }
    for y in [sill, head] {
        f.trim(
            b,
            Wood,
            finish.oak,
            [-eye - 0.056, y - 0.027, eye + 0.056, y + 0.029],
            [-0.076, 0.054],
        );
    }
    let count = ((head - sill) / 0.09).round() as i32;
    let dy = (head - sill) / count as f32;
    for i in 0..count {
        let y = sill + dy * i as f32;
        let z = r.range(-0.041, -0.028);
        b.quad(
            Wood,
            finish.paint,
            f.at(-eye, y, 0.02),
            f.at(eye, y, 0.02),
            f.at(eye, y + dy * 0.82, z),
            f.at(-eye, y + dy * 0.82, z),
        );
    }
}

struct Pitch {
    edge: f32,
    slope: f32,
    half: f32,
    gauge: f32,
}
impl Pitch {
    fn datum(&self, z: f32) -> f32 {
        (self.half - z) * self.slope
    }

    // Indexed strips carry the upper profile, rolled lip and drip cut.
    // Neighbouring lips lap over the heels of the course below.
    fn pantile(&self, m: &mut Mesh, r: &mut Rng, f: Wall, l: f32, h: f32, z: f32) {
        let base = m.vertices.len() as u32;
        let camber = r.range(0.028, 0.041) * ((h - l) / 0.241).min(1.);
        // Adjacent edges agree, with a different roll on each pan.
        let back = z - self.gauge;
        for (u, height, slope) in [
            (0., 0., 0.16),
            (0.386, 0., 0.),
            (0.64, 0.183, -0.46),
            (0.814, 1., 0.),
            (1., 0., 0.68),
        ] {
            let x = l + (h - l) * u;
            let high = height * camber;
            let front = z + 0.021 + 0.006 * (x * 13.72 + z * 2.7).sin();
            let fall = 0.061 + 0.005 * (x * 21.31 + z).cos();
            let y = self.datum(front);
            let n = f.vector(slope, 1., self.slope - fall / self.gauge);
            vertex(m, f.at(x, y - 0.007, front - 0.002), f.out);
            vertex(
                m,
                f.at(x, y + fall + high, front),
                unit(add(n, mul(f.out, 0.286))),
            );
            vertex(m, f.at(x, self.datum(back) + 0.006 + high, back), unit(n));
        }
        for i in 0..4 {
            let a = base + 3 * i;
            m.indices.extend([
                a,
                a + 3,
                a + 4,
                a,
                a + 4,
                a + 1,
                a + 1,
                a + 4,
                a + 5,
                a + 1,
                a + 5,
                a + 2,
            ]);
        }
    }

    fn slope(&self, b: &mut Batch, r: &mut Rng, f: Wall, length: f32, finish: Finish) {
        let half = length * 0.5;
        let e = self.edge;
        let lip = self.datum(e);
        let peak = self.datum(0.);
        // The underside is a separate timber sarking layer, visible under
        // the eave and at the gable.
        b.quad(
            Wood,
            OAK[1],
            f.at(-half, lip - 0.028, e),
            f.at(-half, peak - 0.028, 0.),
            f.at(half, peak - 0.028, 0.),
            f.at(half, lip - 0.028, e),
        );
        f.shift(0., 0., e).trim(
            b,
            Wood,
            finish.oak,
            [-half, lip - 0.104, half, lip + 0.007],
            [-0.058, 0.001],
        );
        let rafters = (length / 0.532).ceil() as i32;
        for k in 0..=rafters {
            let end = k == 0 || k == rafters;
            let x = (k as f32 / rafters as f32 - 0.5) * (length - 0.076);
            let tail = f.at(x, lip - 0.044, e - 0.039);
            let z = if end { 0. } else { self.half - 0.108 };
            let root = f.at(x, self.datum(z) - 0.055, z);
            b.beam(
                Wood,
                r.pick(OAK),
                tail,
                root,
                0.075,
                if end { 0.161 } else { 0.083 },
            );
        }
        let count = (length / 0.242).round() as i32;
        let tile = length / count as f32;
        let rows = (e / self.gauge).round() as i32;
        for j in 0..rows {
            let offset = if j % 2 == 0 { 0. } else { 0.491 };
            let z = e - j as f32 * self.gauge;
            for k in 0..count + j % 2 {
                let x = (k as f32 - offset) * tile - half;
                let l = x.max(-half);
                let h = (x + tile).min(half);
                let m = b.mesh(Tile, finish.fired(r));
                self.pantile(m, r, f, l, h, z);
            }
        }
        for s in [-1., 1.] {
            let x = s * (half + 0.014);
            // The higher outside board closes the last tile against the wind.
            b.beam(
                Wood,
                OAK[2],
                f.at(x, lip - 0.005, e + 0.015),
                f.at(x, peak + 0.006, 0.),
                0.035,
                0.119,
            );
        }
    }
}

fn ridge(b: &mut Batch, r: &mut Rng, f: Wall, length: f32, finish: Finish) {
    let n = (length / 0.364).round() as i32;
    let step = length / n as f32;
    for j in 0..n {
        let x = -length * 0.5 + j as f32 * step;
        let mesh = b.mesh(Tile, finish.fired(r));
        let base = mesh.vertices.len() as u32;
        for i in 0..=8 {
            let t = PI * i as f32 / 8.;
            let (s, c) = t.sin_cos();
            let normal = f.vector(0., s, c);
            vertex(mesh, f.at(x, s * 0.108, c * 0.108), normal);
            vertex(mesh, f.at(x + step, s * 0.094, c * 0.094), normal);
            if i > 0 {
                let p = base + 2 * i;
                mesh.indices.extend([p - 2, p - 1, p + 1, p - 2, p + 1, p]);
            }
        }
        let edge = mesh.vertices.len() as u32;
        for i in 0..=8 {
            let (s, c) = (PI * i as f32 / 8.).sin_cos();
            let normal = mul(f.right, -1.);
            vertex(mesh, f.at(x, s * 0.108, c * 0.108), normal);
            let d = if j == 0 { 0. } else { 0.094 };
            if j != 0 {
                vertex(mesh, f.at(x, s * d, c * d), normal);
                if i > 0 {
                    let p = edge + 2 * i;
                    mesh.indices.extend([p - 2, p, p + 1, p - 2, p + 1, p - 1]);
                }
            } else if i >= 2 {
                mesh.indices.extend([edge, edge + i - 1, edge + i]);
            }
        }
        if j == n - 1 {
            let end = mesh.vertices.len() as u32;
            for i in 0..=8 {
                let (s, c) = (PI * i as f32 / 8.).sin_cos();
                vertex(mesh, f.at(x + step, s * 0.094, c * 0.094), f.right);
                if i >= 2 {
                    mesh.indices.extend([end, end + i, end + i - 1]);
                }
            }
        }
    }
}

fn chimney(b: &mut Batch, r: &mut Rng, f: Wall, finish: Finish, slope: f32, peak: f32) {
    let twin = r.unit() < 0.35;
    let half = if twin { 0.259 } else { 0.191 };
    let across = 0.162;
    let top = peak + r.range(0.304, 0.501);
    let height = |z: f32| peak - slope * z;
    let pos = r.range(0.322, 0.553);
    let base = height(pos + across) - 0.051;
    let stack = f.shift(0., 0., pos);
    let mut wall = stack;
    for i in 0..4 {
        let (w, d) = if i % 2 == 0 {
            (half, across)
        } else {
            (across, half)
        };
        let side = wall.shift(0., 0., d);
        side.face(b, Plaster, finish.lime, [-w, base, w, top], 0.);
        let flashing = |x: f32, z: f32, delta: f32| {
            let q = side.at(x, 0., z);
            add(q, [0., height(dot(sub(q, f.origin), f.out)) + delta, 0.])
        };
        b.quad(
            Metal,
            IRON,
            flashing(-w - 0.035, 0.039, 0.096),
            flashing(w + 0.035, 0.039, 0.096),
            flashing(w, 0.002, 0.166),
            flashing(-w, 0.002, 0.166),
        );
        b.quad(
            Metal,
            IRON,
            flashing(-w - 0.035, 0.039, -0.002),
            flashing(w + 0.035, 0.039, -0.002),
            flashing(w + 0.035, 0.039, 0.096),
            flashing(-w - 0.035, 0.039, 0.096),
        );
        for k in 0..3 {
            let y = top - 0.081 * (k + 1) as f32;
            side.trim(
                b,
                Tile,
                finish.fired(r),
                [-w - 0.013, y, w + 0.013, y + 0.078],
                [-0.002, 0.021],
            );
        }
        wall = wall.next();
    }
    let yaw = stack.out[0].atan2(stack.out[2]);
    b.block_yaw(
        Rock,
        QUARRY[2],
        stack.at(0., top + 0.032, 0.),
        [2. * half + 0.093, 0.074, 2. * across + 0.093],
        0.,
        yaw,
    );
    let count = if twin { 2 } else { 1 };
    for i in 0..count {
        let x = (i as f32 - (count - 1) as f32 * 0.5) * 0.242;
        let pot = stack.at(x, top + 0.064, 0.);
        let profile = [
            [0.107, 0.],
            [0.093, 0.138],
            [0.096, 0.163],
            [0.109, 0.168],
            [0.109, 0.205],
            [0.082, 0.212],
            [0.079, 0.184],
            [0.077, 0.009],
        ];
        b.yaw(Tile, finish.fired(r), lathe(&profile, 14), pot, 0.);
        b.rod(
            Dark,
            SHADE,
            add(pot, [0., 0.012, 0.]),
            add(pot, [0., 0.019, 0.]),
            0.079,
            12,
        );
    }
}

/// A rolled zinc channel follows the pitch's drip line. A double elbow
/// brings the downpipe back under the eave to its masonry anchor straps.
fn rainwater(b: &mut Batch, f: Wall, length: f32, roof: &Pitch, h: f32) {
    let end = length * 0.5 - 0.047;
    let y = roof.datum(roof.edge) - 0.025;
    let z = roof.edge + 0.019;
    for (radius, sign) in [(0.048, 1.), (0.042, -1.)] {
        let mesh = b.mesh(Metal, IRON);
        let base = mesh.vertices.len() as u32;
        for i in 0..=9 {
            let (v, u) = (PI * i as f32 / 9.).sin_cos();
            let n = f.vector(0., -v * sign, -u * sign);
            for s in [-1., 1.] {
                vertex(mesh, f.at(end * s, y - v * radius, z - u * radius), n);
            }
            if i > 0 {
                let p = base + 2 * i;
                if sign > 0. {
                    mesh.indices.extend([p - 2, p - 1, p + 1, p - 2, p + 1, p]);
                } else {
                    mesh.indices.extend([p - 2, p + 1, p - 1, p - 2, p, p + 1]);
                }
            }
        }
        b.rod(
            Metal,
            IRON,
            f.at(-end, y, z - radius * sign),
            f.at(end, y, z - radius * sign),
            0.006,
            6,
        );
    }
    let x = end - 0.237;
    let drain = f.shift(x, -h, roof.half);
    let top = h + y;
    let joints = [
        drain.at(0., top - 0.033, 0.218),
        drain.at(0., top - 0.161, 0.218),
        drain.at(0., top - 0.323, 0.103),
        drain.at(0., 0.299, 0.103),
        drain.at(0., 0.184, 0.191),
    ];
    for pair in joints.windows(2) {
        b.rod(Metal, IRON, pair[0], pair[1], 0.032, 10);
    }
    for p in &joints[1..4] {
        b.ellipsoid(Metal, IRON, *p, [0.074, 0.083, 0.074], 10);
    }
    for y in [0.446, top - 0.462] {
        drain.trim(
            b,
            Metal,
            IRON,
            [-0.022, y - 0.016, 0.022, y + 0.016],
            [-0.005, 0.079],
        );
        b.rod(
            Metal,
            IRON,
            drain.at(0., y - 0.018, 0.103),
            drain.at(0., y + 0.018, 0.103),
            0.041,
            12,
        );
    }
}

pub(super) fn build(b: &mut Batch, r: &mut Rng, f: Wall, finish: Finish, dimensions: P, rise: f32) {
    let [length, h, span] = dimensions;
    let edge = span * 0.5 + 0.202;
    let length = length + 0.397;
    let slope = 2. * rise / span;
    let rows = (edge.hypot(slope * edge) / 0.282).round();
    let roof = Pitch {
        edge,
        slope,
        half: span * 0.5,
        gauge: edge / rows,
    };
    let back = f.next().next();
    roof.slope(b, r, f, length, finish);
    roof.slope(b, r, back, length, finish);
    if finish.framed {
        rainwater(b, f, length, &roof, h);
        rainwater(b, back, length, &roof, h);
    }
    ridge(b, r, f.shift(0., rise + 0.045, 0.), length, finish);
    let side = if r.unit() < 0.5 { f } else { back };
    let stack = side.shift(length * r.range(0.138, 0.317), 0., 0.);
    chimney(b, r, stack, finish, slope, rise);
}
