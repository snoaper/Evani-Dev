//! Interlocking clay pan and cover tiles. The transverse wave is part of
//! the mesh, including each lower lip, the eave timber and the ridge beads.
use super::masonry::{Face, Finish, IRON, SHADE};
use super::*;
use Mat::*;

struct Pitch {
    base: P,
    x: P,
    up: P,
    normal: P,
    length: f32,
    lower: f32,
    upper: f32,
}

impl Pitch {
    fn new(frame: Face, rise: f32, run: f32, width: f32, crown: f32) -> Self {
        let v = add(mul(UP, rise), mul(frame.z, -run));
        let up = unit(v);
        Self {
            base: frame.p,
            x: frame.x,
            up,
            normal: unit(cross(frame.x, up)),
            length: dot(v, v).sqrt(),
            lower: width,
            upper: crown,
        }
    }
    fn at(&self, x: f32, y: f32, t: f32) -> P {
        add(
            self.base,
            add(mul(self.x, x), add(mul(self.up, y), mul(self.normal, t))),
        )
    }
    fn width(&self, y: f32) -> f32 {
        self.lower + (self.upper - self.lower) * (y / self.length)
    }

    fn course(&self, b: &mut Batch, r: &mut Rng, clay: [u32; 3], row: usize, rows: usize) {
        let gauge = self.length / rows as f32;
        let y = row as f32 * gauge;
        let units = (self.width(y) / 0.247).round().max(1.) as usize;
        for j in 0..units {
            let paint = r.pick(&clay);
            let mesh = b.mesh(Tile, paint);
            let x = j as f32 / units as f32 - 0.5;
            let lip = y - r.range(0.012, 0.023);
            let lift = r.range(0.0, 0.006);
            let first = mesh.vertices.len() as u32;
            // Relative cross-section: two curled edges, a shallow pan and
            // the overlapping roll. The normal follows the cross slope.
            let profile = [
                (0.006, 0.039, -0.41),
                (0.14, 0.018, -0.5),
                (0.33, 0.009, -0.044),
                (0.51, 0.013, 0.25),
                (0.68, 0.041, 0.78),
                (0.81, 0.062, 0.26),
                (0.93, 0.057, -0.45),
                (0.997, 0.037, -0.8),
            ];
            for (s, (u, t, slope)) in profile.into_iter().enumerate() {
                let fraction = x + u / units as f32;
                let horizontal = |at: f32| self.width(at) * fraction;
                let n = unit(add(self.normal, mul(self.x, -slope)));
                let bottom = unit(add(mul(self.up, -1.), mul(n, 0.24)));
                let crown = y + gauge;
                vertex(
                    mesh,
                    self.at(horizontal(lip), lip, t + lift + 0.005),
                    bottom,
                );
                vertex(
                    mesh,
                    self.at(horizontal(lip + 0.005), lip + 0.005, t + lift + 0.027),
                    unit(sub(n, mul(self.up, 0.37))),
                );
                vertex(mesh, self.at(horizontal(crown), crown, t + lift), n);
                if s > 0 {
                    let k = first + s as u32 * 3;
                    mesh.indices.extend([
                        k - 3,
                        k,
                        k - 2,
                        k - 2,
                        k,
                        k + 1,
                        k - 2,
                        k + 1,
                        k - 1,
                        k - 1,
                        k + 1,
                        k + 2,
                    ]);
                }
            }
        }
    }

    fn tile(&self, b: &mut Batch, r: &mut Rng, finish: Finish) {
        let low = self.lower * 0.5;
        let high = self.upper * 0.5;
        b.quad(
            Wood,
            SHADE,
            self.at(-low, 0., 0.),
            self.at(low, 0., 0.),
            self.at(high, self.length, 0.),
            self.at(-high, self.length, 0.),
        );
        let rows = (self.length / 0.258).round().max(2.) as usize;
        for row in 0..rows {
            self.course(b, r, finish.clay, row, rows);
        }
    }
}

fn ridge(b: &mut Batch, r: &mut Rng, finish: Finish, start: P, end: P, radius: f32) {
    let v = sub(end, start);
    let extent = dot(v, v).sqrt();
    let axis = unit(v);
    let n = (extent / 0.36).ceil() as usize;
    let length = extent / n as f32;
    for k in 0..n {
        let base = add(start, mul(axis, k as f32 * length));
        let tint = r.pick(&finish.clay);
        let bead = radius * r.range(1.055, 1.138);
        spindle(
            b.mesh(Tile, tint),
            base,
            axis,
            &[
                (-0.006, bead),
                (0.018, bead),
                (0.029, radius),
                (length - 0.007, radius * 0.943),
                (length + 0.004, radius * 0.89),
            ],
            14,
        );
    }
}

fn stack(b: &mut Batch, f: Face, finish: Finish, rise: f32) {
    let width = 0.56;
    let top = rise + 0.69;
    b.block_yaw(
        Plaster,
        finish.stucco,
        f.pt(0., top * 0.5, 0.),
        [width, top, width],
        0.014,
        0.,
    );
    for (y, r, w) in [
        (top - 0.366, 0.103, 0.59),
        (top - 0.211, 0.117, 0.61),
        (top - 0.067, 0.146, 0.694),
    ] {
        b.block(Rock, finish.stone[0], f.pt(0., y, 0.), [w, r, w], 0.009);
    }
    for side in [-1., 1.] {
        let at = f.pt(0.137 * side, top, 0.);
        spindle(
            b.mesh(Tile, finish.clay[2]),
            at,
            UP,
            &[(0., 0.094), (0.159, 0.079), (0.203, 0.103), (0.228, 0.102)],
            16,
        );
        spindle(
            b.mesh(Dark, SHADE),
            at,
            UP,
            &[(0.227, 0.068), (0.231, 0.073)],
            16,
        );
    }
}

pub(super) fn gable(b: &mut Batch, r: &mut Rng, f: Face, finish: Finish, dims: P, rise: f32) {
    let [width, eaves, depth] = dims;
    let pitch = rise / (0.5 * depth);
    let run = depth * 0.5 + 0.205;
    let lip = eaves - 0.205 * pitch + 0.016;
    let peak = eaves + rise + 0.016;
    let length = width + 0.361;
    for side in [f, f.opposite()] {
        let frame = side.shift(0., lip, run);
        let slope = Pitch::new(frame, peak - lip, run, length, length);
        slope.tile(b, r, finish);
        frame.trim(
            b,
            Wood,
            finish.oak,
            [-0.5 * length, -0.137, 0.5 * length, 0.019],
            [-0.074, 0.006],
        );
        for sign in [-1., 1.] {
            let x = 0.5 * sign * (length - 0.034);
            b.beam(
                Wood,
                finish.oak,
                frame.pt(x, -0.047, -0.027),
                side.pt(x, peak - 0.055, 0.),
                0.069,
                0.142,
            );
        }
        let count = (width / 0.463).ceil() as usize;
        for i in 0..=count {
            let x = width * (i as f32 / count as f32 - 0.5);
            b.beam(
                Wood,
                SHADE,
                frame.pt(x, -0.092, -0.048),
                frame.pt(x, 0.079, -0.34),
                0.081,
                0.106,
            );
        }
        let gutter = frame.shift(-length * 0.5, -0.097, 0.033);
        spindle(
            b.mesh(Metal, IRON),
            gutter.p,
            gutter.x,
            &[(0., 0.049), (length, 0.049)],
            10,
        );
        let pipe = frame.shift(width * 0.5 - 0.181, 0., -0.127);
        spindle(
            b.mesh(Metal, IRON),
            pipe.p,
            UP,
            &[(-lip + 0.073, 0.038), (-0.13, 0.038)],
            10,
        );
        b.beam(
            Metal,
            IRON,
            pipe.pt(0., -0.16, 0.),
            pipe.pt(0., -0.097, 0.168),
            0.075,
            0.07,
        );
        let wall = side.next().shift(0., eaves, width * 0.5);
        b.tri(
            Plaster,
            finish.stucco,
            wall.pt(-depth * 0.5, 0., 0.),
            wall.pt(depth * 0.5, 0., 0.),
            wall.pt(0., rise + 0.028, 0.),
        );
        wall.trim(
            b,
            Wood,
            finish.oak,
            [-depth * 0.5, -0.033, depth * 0.5, 0.106],
            [-0.011, 0.067],
        );
        for sign in [-1., 1.] {
            b.beam(
                Wood,
                finish.oak,
                wall.pt(0., rise - 0.039, 0.033),
                wall.pt(sign * (depth * 0.5 - 0.05), 0.014, 0.033),
                0.08,
                0.118,
            );
        }
        let vent = wall.shift(0., rise * 0.43, 0.);
        vent.trim(
            b,
            Rock,
            finish.stone[1],
            [-0.289, -0.343, 0.289, 0.34],
            [-0.01, 0.053],
        );
        vent.panel(b, Dark, SHADE, [-0.213, -0.253, 0.213, 0.255], 0.055);
        for j in 0..6 {
            let y = -0.216 + 0.079 * j as f32;
            vent.trim(
                b,
                Paint,
                finish.shutters,
                [-0.209, y, 0.209, y + 0.046],
                [0.051, 0.081],
            );
        }
    }
    ridge(
        b,
        r,
        finish,
        f.pt(-length * 0.5, peak + 0.036, 0.),
        f.pt(length * 0.5, peak + 0.036, 0.),
        0.105,
    );
    let side = if r.unit() < 0.5 { -1. } else { 1. };
    stack(b, f.shift(width * 0.286 * side, eaves, 0.74), finish, rise);
}

pub(super) fn porch(b: &mut Batch, r: &mut Rng, f: Face, finish: Finish) {
    let edge = f.shift(0., 0.043, 0.741);
    Pitch::new(edge, 0.282, 0.794, 2.053, 2.053).tile(b, r, finish);
    edge.trim(
        b,
        Wood,
        finish.oak,
        [-1.032, -0.085, 1.032, 0.017],
        [-0.079, 0.01],
    );
    for s in [-1., 1.] {
        let x = 0.853 * s;
        b.beam(
            Wood,
            finish.oak,
            f.pt(x, 0.24, 0.),
            edge.pt(x, -0.022, -0.017),
            0.094,
            0.131,
        );
        b.beam(
            Wood,
            finish.oak,
            f.pt(x, -0.412, 0.061),
            edge.pt(x, 0.027, -0.168),
            0.069,
            0.092,
        );
    }
}

pub(super) fn spire(b: &mut Batch, r: &mut Rng, finish: Finish, base: f32, rise: f32) {
    let mut side = Face::front();
    let run = 2.192;
    let apex = side.pt(0., base + rise, 0.);
    for _ in 0..4 {
        let frame = side.shift(0., base, run);
        Pitch::new(frame, rise, run, 2. * run, 0.078).tile(b, r, finish);
        frame.trim(
            b,
            Wood,
            finish.oak,
            [-run, -0.099, run, 0.029],
            [-0.093, 0.005],
        );
        ridge(b, r, finish, frame.pt(-run, 0.038, 0.), apex, 0.074);
        side = side.next();
    }
    spindle(
        b.mesh(Metal, 0xa5834d),
        apex,
        UP,
        &[
            (-0.14, 0.138),
            (0.132, 0.105),
            (0.201, 0.147),
            (0.344, 0.152),
            (0.441, 0.047),
            (0.737, 0.014),
        ],
        21,
    );
}
