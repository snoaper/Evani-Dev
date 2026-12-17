//! Surveyed facades. Local +Z is the front. Bays are actual openings cut
//! out of wall panels, with a reveal, inset casement or door, and joinery.
use super::*;
use Mat::*;

pub(super) const SHADE: u32 = 0x33281e;
pub(super) const IRON: u32 = 0x423e38;
const BRASS: u32 = 0xa5834d;
const PANE: u32 = 0x394b4d;
const LANTERN: u32 = 0xe6bc77;

#[derive(Clone, Copy)]
pub(super) struct Finish {
    pub stucco: u32,
    pub stone: [u32; 2],
    pub oak: u32,
    pub shutters: u32,
    pub clay: [u32; 3],
    framed: bool,
    louvres: bool,
}

impl Finish {
    pub(super) fn pick(n: usize) -> Self {
        let stucco = [0xe6d4ad, 0xd3a884, 0xdbc598, 0xd8c6b5, 0xd3af7c, 0xccb799][n % 6];
        let oak = [0x604334, 0x513b2c, 0x75553c][n % 3];
        let shutters = [0x355345, 0x4a6155, 0x753f2e, 0x435758, 0x4c5539, 0x6e5439][n % 6];
        let clay = [
            [0x88442c, 0xa35336, 0xae6a49],
            [0x72483a, 0x854d39, 0x9a6850],
            [0x9f4d36, 0xad6247, 0xc17a51],
            [0x595053, 0x6b5b54, 0x836951],
        ][n % 4];
        let stone = if n % 2 == 1 {
            [0x817366, 0xa79880]
        } else {
            [0x978571, 0xbaa489]
        };
        Self {
            stucco,
            oak,
            shutters,
            clay,
            stone,
            framed: n == 2 || n == 5,
            louvres: n % 3 != 1,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Face {
    pub p: P,
    pub x: P,
    pub z: P,
}
impl Face {
    pub(super) fn front() -> Self {
        Self {
            p: [0.; 3],
            x: EAST,
            z: SOUTH,
        }
    }
    pub(super) fn next(self) -> Self {
        Self {
            p: self.p,
            x: mul(self.z, -1.),
            z: self.x,
        }
    }
    pub(super) fn opposite(self) -> Self {
        self.next().next()
    }
    pub(super) fn pt(self, x: f32, y: f32, z: f32) -> P {
        add(self.p, add(mul(self.x, x), add(mul(UP, y), mul(self.z, z))))
    }
    pub(super) fn shift(self, x: f32, y: f32, z: f32) -> Self {
        Self {
            p: self.pt(x, y, z),
            ..self
        }
    }
    pub(super) fn panel(self, b: &mut Batch, m: Mat, col: u32, rect: [f32; 4], z: f32) {
        let [l, a, r, h] = rect;
        if r - l < 0.0001 || h - a < 0.0001 {
            return;
        }
        b.quad(
            m,
            col,
            self.pt(l, a, z),
            self.pt(r, a, z),
            self.pt(r, h, z),
            self.pt(l, h, z),
        );
    }
    /// Chamfered relief set into a backing wall. Its unexposed back is
    /// omitted. The inset follows the actual projection of the material.
    pub(super) fn trim(self, b: &mut Batch, m: Mat, col: u32, rect: [f32; 4], depth: [f32; 2]) {
        let [l, a, r, h] = rect;
        let [base, front] = depth;
        let lip = (0.12 * (r - l).min(h - a))
            .min((front - base) * 0.43)
            .min(0.012);
        if lip <= 0. {
            return;
        }
        let mesh = b.mesh(m, col);
        let id = mesh.vertices.len() as u32;
        for (x, y, i, j) in [
            (l, a, -1., -1.),
            (r, a, 1., -1.),
            (r, h, 1., 1.),
            (l, h, -1., 1.),
        ] {
            let side = unit(add(mul(self.x, i), mul(UP, j)));
            vertex(mesh, self.pt(x, y, base), side);
            vertex(
                mesh,
                self.pt(x, y, front - lip),
                unit(add(side, mul(self.z, 0.41))),
            );
            vertex(
                mesh,
                self.pt(x - i * lip, y - j * lip, front),
                unit(add(self.z, mul(side, 0.14))),
            );
        }
        for k in 0..4 {
            let a = id + k * 3;
            let c = id + (k + 1) % 4 * 3;
            mesh.indices.extend([
                a,
                c,
                a + 1,
                a + 1,
                c,
                c + 1,
                a + 1,
                c + 1,
                a + 2,
                a + 2,
                c + 1,
                c + 2,
            ]);
        }
        mesh.indices
            .extend([id + 2, id + 5, id + 8, id + 2, id + 8, id + 11]);
    }
    fn recess(self, b: &mut Batch, m: Mat, col: u32, width: f32, height: f32, z: f32) {
        let w = width * 0.5;
        let rim = [(-w, 0.), (w, 0.), (w, height), (-w, height)];
        for j in 0..4 {
            let (x, y) = rim[j];
            let (u, v) = rim[(j + 1) % 4];
            b.quad(
                m,
                col,
                self.pt(x, y, 0.),
                self.pt(u, v, 0.),
                self.pt(u, v, z),
                self.pt(x, y, z),
            );
        }
    }
}

fn ashlar(b: &mut Batch, r: &mut Rng, f: Face, finish: Finish, left: f32, right: f32) {
    f.panel(b, Rock, finish.stone[0], [left, -0.48, right, 0.57], 0.);
    for j in 0..3 {
        let mut x = left;
        let y = -0.247 + j as f32 * 0.27;
        while x < right - 0.045 {
            let end = (x + r.range(0.311, 0.693)).min(right);
            let col = r.pick(&finish.stone);
            f.trim(
                b,
                Rock,
                col,
                [x + 0.006, y + 0.007, end - 0.006, y + 0.26],
                [-0.002, r.range(0.023, 0.056)],
            );
            x = end;
        }
    }
}

fn shutter(b: &mut Batch, f: Face, finish: Finish, w: f32, h: f32) {
    f.panel(b, Dark, SHADE, [-w * 0.5, 0., w * 0.5, h], 0.017);
    let wood = finish.shutters;
    for side in [-1., 1.] {
        let x = side * (w * 0.5 - 0.027);
        f.trim(
            b,
            Paint,
            wood,
            [x - 0.027, 0., x + 0.027, h],
            [0.012, 0.078],
        );
    }
    for y in [0., h - 0.069] {
        f.trim(
            b,
            Paint,
            wood,
            [0.055 - w * 0.5, y, w * 0.5 - 0.055, y + 0.069],
            [0.014, 0.077],
        );
    }
    let count = if finish.louvres { 13 } else { 4 };
    let inset = w * 0.5 - 0.053;
    for j in 0..count {
        let (a, t) = (j as f32 / count as f32, (j + 1) as f32 / count as f32);
        if finish.louvres {
            let y = 0.07 + a * (h - 0.141);
            let high = 0.07 + t * (h - 0.141);
            b.quad(
                Paint,
                wood,
                f.pt(-inset, y, 0.063),
                f.pt(inset, y, 0.063),
                f.pt(inset, high, 0.021),
                f.pt(-inset, high, 0.021),
            );
            b.quad(
                Paint,
                wood,
                f.pt(-inset, y - 0.009, 0.062),
                f.pt(inset, y - 0.009, 0.062),
                f.pt(inset, y, 0.063),
                f.pt(-inset, y, 0.063),
            );
        } else {
            let l = -inset + 2. * inset * a + 0.003;
            let r = -inset + 2. * inset * t - 0.003;
            f.trim(b, Paint, wood, [l, 0.07, r, h - 0.07], [0.018, 0.051]);
        }
    }
    for y in [0.19, h - 0.19] {
        f.trim(
            b,
            Metal,
            IRON,
            [-w * 0.52, y - 0.019, w * 0.52, y + 0.019],
            [0.064, 0.089],
        );
        for s in [-1., 1.] {
            spindle(
                b.mesh(Metal, IRON),
                f.pt(s * w * 0.37, y, 0.088),
                f.z,
                &[(0., 0.009), (0.008, 0.007)],
                6,
            );
        }
    }
}

fn casement(b: &mut Batch, r: &mut Rng, f: Face, finish: Finish, w: f32, h: f32, open: bool) {
    let edge = w * 0.5;
    f.recess(b, Plaster, finish.stucco, w, h, -0.132);
    f.panel(b, Glass, PANE, [-edge, 0., edge, h], -0.132);
    for s in [-1., 1.] {
        let x = s * (edge - 0.034);
        f.trim(
            b,
            Wood,
            finish.oak,
            [x - 0.034, 0., x + 0.034, h],
            [-0.129, -0.046],
        );
        let x = s * (edge + 0.055);
        f.trim(
            b,
            Rock,
            finish.stone[1],
            [x - 0.054, -0.018, x + 0.054, h + 0.005],
            [-0.002, 0.045],
        );
        if open {
            shutter(
                b,
                f.shift(s * (edge + 0.133 + w * 0.19), 0.018, 0.001),
                finish,
                w * 0.38,
                h - 0.036,
            );
        }
    }
    for y in [0.032, h - 0.032] {
        f.trim(
            b,
            Wood,
            finish.oak,
            [0.069 - edge, y - 0.032, edge - 0.069, y + 0.032],
            [-0.123, -0.045],
        );
    }
    f.trim(
        b,
        Wood,
        finish.oak,
        [-0.027, 0.05, 0.027, h - 0.05],
        [-0.12, -0.026],
    );
    for y in [h * 0.36, h * 0.708] {
        for s in [-1., 1.] {
            let x = s * (edge - 0.04) * 0.5;
            f.trim(
                b,
                Wood,
                finish.oak,
                [x - edge * 0.39, y - 0.019, x + edge * 0.39, y + 0.019],
                [-0.126, -0.043],
            );
        }
    }
    let stone = r.pick(&finish.stone);
    f.trim(
        b,
        Rock,
        stone,
        [-edge - 0.163, -0.109, edge + 0.163, -0.003],
        [-0.037, 0.163],
    );
    f.trim(
        b,
        Rock,
        finish.stone[1],
        [-edge - 0.177, -0.043, edge + 0.177, -0.009],
        [0.156, 0.18],
    );
    f.trim(
        b,
        if finish.framed { Wood } else { Rock },
        if finish.framed { finish.oak } else { stone },
        [-edge - 0.129, h + 0.005, edge + 0.129, h + 0.142],
        [-0.012, 0.078],
    );
}

fn entry(b: &mut Batch, r: &mut Rng, f: Face, finish: Finish, w: f32, h: f32) {
    let edge = w * 0.5;
    f.recess(b, Rock, finish.stone[0], w, h, -0.071);
    f.panel(b, Dark, SHADE, [-edge, 0., edge, h], -0.071);
    for j in 0..9 {
        let l = j as f32 * w / 9. - edge;
        f.trim(
            b,
            Wood,
            finish.oak,
            [l + 0.004, 0.009, l + w / 9. - 0.004, h - 0.006],
            [-0.069, -0.011],
        );
    }
    for s in [-1., 1.] {
        let x = s * (edge + 0.092);
        for j in 0..7 {
            let y = j as f32 * h / 7.;
            let color = r.pick(&finish.stone);
            f.trim(
                b,
                Rock,
                color,
                [x - 0.086, y + 0.004, x + 0.086, y + h / 7. - 0.004],
                [-0.015, r.range(0.065, 0.091)],
            );
        }
        let x = s * (edge - 0.077);
        f.trim(
            b,
            Wood,
            finish.oak,
            [x - 0.046, 0.021, x + 0.046, h - 0.021],
            [-0.046, 0.],
        );
    }
    for y in [0.19, h - 0.238] {
        f.trim(
            b,
            Wood,
            finish.oak,
            [-edge + 0.108, y - 0.051, edge - 0.108, y + 0.051],
            [-0.012, 0.018],
        );
        f.trim(
            b,
            Metal,
            IRON,
            [-edge + 0.018, y - 0.023, -0.061, y + 0.023],
            [0.013, 0.031],
        );
        for x in [-edge + 0.092, -0.14] {
            spindle(
                b.mesh(Metal, BRASS),
                f.pt(x, y, 0.031),
                f.z,
                &[(0., 0.013), (0.01, 0.01)],
                7,
            );
        }
    }
    let latch = f.pt(edge - 0.171, 0.934, 0.012);
    f.trim(
        b,
        Metal,
        IRON,
        [edge - 0.217, 0.806, edge - 0.123, 1.027],
        [-0.02, 0.014],
    );
    spindle(
        b.mesh(Metal, BRASS),
        latch,
        f.z,
        &[(0., 0.027), (0.039, 0.017), (0.057, 0.042), (0.079, 0.033)],
        12,
    );
    f.trim(
        b,
        Rock,
        finish.stone[0],
        [-edge - 0.248, h, edge + 0.248, h + 0.202],
        [-0.032, 0.12],
    );
    f.trim(
        b,
        Rock,
        finish.stone[1],
        [-0.118, h - 0.026, 0.118, h + 0.27],
        [0.091, 0.153],
    );
    f.trim(
        b,
        Rock,
        finish.stone[1],
        [-edge - 0.25, -0.209, edge + 0.25, 0.],
        [-0.073, 0.341],
    );
    f.trim(
        b,
        Rock,
        finish.stone[0],
        [-edge - 0.33, -0.256, edge + 0.33, -0.063],
        [0.291, 0.544],
    );
}

fn lamp(b: &mut Batch, f: Face) {
    f.trim(
        b,
        Metal,
        IRON,
        [-0.058, -0.09, 0.058, 0.12],
        [-0.016, 0.064],
    );
    b.beam(
        Metal,
        IRON,
        f.pt(0., 0.037, 0.059),
        f.pt(0., 0.037, 0.29),
        0.025,
        0.025,
    );
    let base = f.pt(0., -0.312, 0.274);
    spindle(
        b.mesh(Metal, IRON),
        base,
        UP,
        &[(0., 0.013), (0.042, 0.089), (0.062, 0.091)],
        6,
    );
    spindle(
        b.mesh(Light, LANTERN),
        base,
        UP,
        &[(0.059, 0.074), (0.236, 0.095)],
        6,
    );
    spindle(
        b.mesh(Metal, IRON),
        base,
        UP,
        &[
            (0.224, 0.106),
            (0.249, 0.111),
            (0.31, 0.032),
            (0.355, 0.016),
        ],
        6,
    );
    for i in 0..6 {
        let a = i as f32 * TAU / 6.;
        let u = [a.cos(), 0., a.sin()];
        let p = add(add(base, mul(u, 0.073)), mul(UP, 0.054));
        let q = add(add(base, mul(u, 0.095)), mul(UP, 0.235));
        b.beam(Metal, IRON, p, q, 0.009, 0.009);
    }
}

struct Elevation {
    span: f32,
    eaves: f32,
    levels: usize,
    entry: bool,
    clock: bool,
    tower: bool,
}

fn face(b: &mut Batch, r: &mut Rng, f: Face, finish: Finish, plan: Elevation) {
    let Elevation {
        span,
        eaves,
        levels,
        entry: has_door,
        clock: has_dial,
        tower,
    } = plan;
    let half = span * 0.5;
    let storey = eaves / levels as f32;
    let bays = if tower {
        1
    } else if has_door || span > 6. {
        3
    } else {
        2
    };
    let width = span / bays as f32;
    let door_w = if tower { 1.37 } else { 1.18 };
    let sill = 0.118;
    if has_door {
        ashlar(b, r, f, finish, -half, -0.5 * door_w);
        ashlar(b, r, f, finish, 0.5 * door_w, half);
        f.panel(
            b,
            Rock,
            finish.stone[0],
            [-0.5 * door_w, -0.48, 0.5 * door_w, sill],
            0.,
        );
    } else {
        ashlar(b, r, f, finish, -half, half);
    }
    for level in 0..levels {
        let low = if level == 0 {
            0.57
        } else {
            storey * level as f32
        };
        let high = (level + 1) as f32 * storey;
        if level == 1 && has_dial {
            f.panel(b, Plaster, finish.stucco, [-half, low, half, high], 0.);
            dial(b, f.shift(0., low + 0.514 * storey, 0.));
            continue;
        }
        let has_shutters = !tower && (level == 0 || r.unit() > 0.24);
        for j in 0..bays {
            let l = -half + j as f32 * width;
            let x = l + width * 0.5;
            let door = level == 0 && has_door && j == bays / 2;
            let bottom = if door {
                sill
            } else {
                storey * level as f32 + 0.852
            };
            let open = if door {
                door_w
            } else if tower {
                0.64
            } else if bays == 2 {
                1.004
            } else {
                0.865
            };
            let height = if door {
                2.097
            } else {
                1.317_f32.min(high - bottom - 0.321)
            };
            let left = x - 0.5 * open;
            let right = x + 0.5 * open;
            let cap = bottom + height;
            let fanlight = door && tower;
            let lintel = if fanlight { cap + 0.391 } else { high };
            if fanlight {
                let top = high - 0.155;
                let frame = f.shift(x, lintel, 0.);
                casement(b, r, frame, finish, open, top - lintel, false);
                f.panel(b, Plaster, finish.stucco, [left, top, right, high], 0.);
            }
            for rect in [
                [l, low, left, high],
                [right, low, l + width, high],
                [left, cap, right, lintel],
                [left, low, right, bottom],
            ] {
                f.panel(b, Plaster, finish.stucco, rect, 0.);
            }
            let at = f.shift(x, bottom, 0.);
            if door {
                entry(b, r, at, finish, open, height);
                lamp(b, f.shift(0.94, 1.96, 0.));
            } else {
                casement(b, r, at, finish, open, height, has_shutters);
                if level == 1 && r.unit() < 0.46 {
                    rail(b, f.shift(x, bottom - 0.021, 0.), open + 0.139);
                }
            }
            if finish.framed && j != 0 {
                f.trim(
                    b,
                    Wood,
                    finish.oak,
                    [l - 0.058, low + 0.006, l + 0.058, high - 0.009],
                    [-0.009, 0.094],
                );
            }
        }
        if level != 0 {
            let m = if finish.framed { Wood } else { Rock };
            let color = if finish.framed {
                finish.oak
            } else {
                finish.stone[1]
            };
            f.trim(
                b,
                m,
                color,
                [-half, low - 0.072, half, low + 0.063],
                [-0.004, 0.107],
            );
        }
    }
    for side in [-1., 1.] {
        if finish.framed {
            let x = side * (half - 0.085);
            f.trim(
                b,
                Wood,
                finish.oak,
                [x - 0.079, 0.55, x + 0.079, eaves],
                [-0.018, 0.085],
            );
        } else {
            let count = ((eaves - 0.57) / 0.31).round() as usize;
            let pitch = (eaves - 0.57) / count as f32;
            for j in 0..count {
                let w = if j % 2 == 0 { 0.183 } else { 0.266 };
                let x = side * (half - w * 0.5);
                let y = 0.57 + j as f32 * pitch;
                f.trim(
                    b,
                    Rock,
                    r.pick(&finish.stone),
                    [x - w * 0.5, y + 0.006, x + w * 0.5, y + pitch - 0.005],
                    [-0.017, 0.045],
                );
            }
        }
    }
}

fn rail(b: &mut Batch, f: Face, span: f32) {
    let w = span * 0.5;
    for side in [-1., 1.] {
        b.beam(
            Metal,
            IRON,
            f.pt(side * w, 0.58, 0.019),
            f.pt(side * w, 0.58, 0.264),
            0.032,
            0.031,
        );
    }
    for y in [0.062, 0.523, 0.598] {
        b.beam(
            Metal,
            IRON,
            f.pt(-w - 0.015, y, 0.263),
            f.pt(w + 0.015, y, 0.263),
            0.026,
            0.024,
        );
    }
    for i in 0..=8 {
        let x = w * (i as f32 / 4. - 1.);
        spindle(
            b.mesh(Metal, IRON),
            f.pt(x, 0., 0.263),
            UP,
            &[
                (-0.01, 0.011),
                (0.081, 0.011),
                (0.13, 0.022),
                (0.171, 0.008),
                (0.445, 0.008),
                (0.492, 0.018),
                (0.53, 0.009),
                (0.602, 0.009),
            ],
            6,
        );
    }
}

pub(super) fn cottage(seed: u32, kind: usize) -> Batch {
    let mut b = Batch::new();
    let mut r = Rng(seed);
    let finish = Finish::pick(kind);
    let [width, depth] = COTTAGE;
    let eaves = [3.09, 3.54, 5.51, 5.86, 5.13, 5.37][kind];
    let levels = if kind < 2 { 1 } else { 2 };
    let front = Face::front();
    let mut edge = front;
    for i in 0..4 {
        let (w, d) = if i % 2 == 0 {
            (width, depth)
        } else {
            (depth, width)
        };
        face(
            &mut b,
            &mut r,
            edge.shift(0., 0., d * 0.5),
            finish,
            Elevation {
                span: w,
                eaves,
                levels,
                entry: i == 0,
                clock: false,
                tower: false,
            },
        );
        edge = edge.next();
    }
    let (roof, w, d) = if kind % 3 == 1 {
        (front.next(), depth, width)
    } else {
        (front, width, depth)
    };
    let rise = d * [0.273, 0.332, 0.295, 0.359, 0.251, 0.308][kind];
    roofs::gable(&mut b, &mut r, roof, finish, [w, eaves, d], rise);
    if kind == 1 || kind == 4 {
        roofs::porch(&mut b, &mut r, front.shift(0., 2.57, depth * 0.5), finish);
    }
    b
}

fn dial(b: &mut Batch, f: Face) {
    spindle(
        b.mesh(Metal, IRON),
        f.p,
        f.z,
        &[(-0.027, 0.954), (0.079, 0.956), (0.104, 0.921)],
        48,
    );
    spindle(
        b.mesh(Plaster, 0xe4d4a9),
        f.p,
        f.z,
        &[(0.092, 0.849), (0.127, 0.829)],
        48,
    );
    for j in 0..12 {
        let a = TAU * j as f32 / 12.;
        let (s, c) = a.sin_cos();
        let k = if j % 3 == 0 { 0.602 } else { 0.702 };
        b.beam(
            Metal,
            IRON,
            f.pt(k * s, k * c, 0.145),
            f.pt(0.787 * s, 0.787 * c, 0.145),
            0.046,
            0.047,
        );
    }
    for (x, y, z) in [(-0.42, 0.24, 0.164), (0.586, 0.182, 0.19)] {
        b.beam(
            Metal,
            IRON,
            f.pt(-x * 0.13, -y * 0.13, z),
            f.pt(x, y, z),
            0.052,
            0.042,
        );
    }
    spindle(
        b.mesh(Metal, BRASS),
        f.p,
        f.z,
        &[(0.158, 0.082), (0.241, 0.069)],
        14,
    );
}

/// A true vaulted opening with a deep inner face. The four openings share
/// the same spring height and leave an uninterrupted space around the bell.
fn arch(b: &mut Batch, r: &mut Rng, f: Face, finish: Finish, spring: f32, cornice: f32) {
    let radius = 1.13;
    let thickness = 2. - radius;
    let arc = |i: usize, outer: f32, z: f32| {
        let a = i as f32 * PI / 22.;
        f.pt(
            -(radius + outer) * a.cos(),
            spring + (radius + outer) * a.sin(),
            z,
        )
    };
    let surface = |i: usize, z: f32| {
        let a = i as f32 * PI / 22.;
        f.pt(-radius * a.cos(), cornice, z)
    };
    for i in 0..22 {
        let next = i + 1;
        b.quad(
            Plaster,
            finish.stucco,
            arc(i, 0., 0.),
            arc(next, 0., 0.),
            surface(next, 0.),
            surface(i, 0.),
        );
        b.quad(
            Plaster,
            finish.stucco,
            arc(next, 0., -thickness),
            arc(i, 0., -thickness),
            surface(i, -thickness),
            surface(next, -thickness),
        );
        b.quad(
            Rock,
            finish.stone[0],
            arc(next, 0., 0.),
            arc(i, 0., 0.),
            arc(i, 0., -thickness),
            arc(next, 0., -thickness),
        );
        let color = r.pick(&finish.stone);
        let width = if i == 10 || i == 11 { 0.291 } else { 0.198 };
        b.quad(
            Rock,
            color,
            arc(i, 0., 0.081),
            arc(next, 0., 0.081),
            arc(next, width, 0.081),
            arc(i, width, 0.081),
        );
        b.quad(
            Rock,
            color,
            arc(i, width, 0.081),
            arc(next, width, 0.081),
            arc(next, width, 0.),
            arc(i, width, 0.),
        );
        b.quad(
            Rock,
            color,
            arc(next, 0., 0.081),
            arc(i, 0., 0.081),
            arc(i, 0., 0.),
            arc(next, 0., 0.),
        );
    }
}

pub(super) fn tower(seed: u32, kind: u32) -> Batch {
    let mut b = Batch::new();
    let mut r = Rng(seed);
    let finish = Finish::pick(if kind == 0 { 0 } else { 3 });
    let deck = if kind == 0 { 6.24 } else { 6.89 };
    let spring = deck + 1.48;
    let cornice = spring + 1.53;
    let mut f = Face::front();
    for i in 0..4 {
        let wall = f.shift(0., 0., 2.);
        face(
            &mut b,
            &mut r,
            wall,
            finish,
            Elevation {
                span: CAMPANILE,
                eaves: deck,
                levels: 2,
                entry: i == 0,
                clock: kind == 1 && i % 2 == 0,
                tower: true,
            },
        );
        arch(&mut b, &mut r, wall, finish, spring, cornice);
        for (y, width, high) in [
            (deck - 0.21, 0.071, 0.12),
            (deck - 0.085, 0.14, 0.137),
            (cornice - 0.087, 0.084, 0.109),
            (cornice + 0.03, 0.146, 0.119),
        ] {
            wall.trim(
                &mut b,
                Rock,
                finish.stone[1],
                [-2. - width, y, 2. + width, y + high],
                [-0.018, width],
            );
        }
        f = f.next();
    }
    for x in [-1.565, 1.565] {
        for z in [-1.565, 1.565] {
            b.block(
                Plaster,
                finish.stucco,
                [x, (deck + cornice) * 0.5, z],
                [0.87, cornice - deck, 0.87],
                0.017,
            );
            for y in [deck + 0.127, spring - 0.107] {
                b.block(Rock, finish.stone[0], [x, y, z], [0.97, 0.153, 0.97], 0.018);
            }
        }
    }
    b.block(
        Rock,
        finish.stone[0],
        [0., deck - 0.029, 0.],
        [3.97, 0.137, 3.97],
        0.,
    );
    b.beam(
        Wood,
        finish.oak,
        [-1.21, cornice - 0.39, 0.],
        [1.21, cornice - 0.39, 0.],
        0.181,
        0.202,
    );
    let bell = deck + 0.798;
    spindle(
        b.mesh(Metal, IRON),
        [0., bell, 0.],
        UP,
        &[
            (-0.248, 0.045),
            (-0.178, 0.086),
            (-0.11, 0.037),
            (cornice - bell - 0.32, 0.043),
        ],
        16,
    );
    spindle(
        b.mesh(Metal, BRASS),
        [0., bell, 0.],
        UP,
        &[
            (0., 0.698),
            (0.058, 0.719),
            (0.112, 0.691),
            (0.196, 0.563),
            (0.36, 0.487),
            (0.84, 0.376),
            (0.986, 0.353),
            (1.075, 0.306),
            (1.107, 0.097),
        ],
        40,
    );
    roofs::spire(
        &mut b,
        &mut r,
        finish,
        cornice + 0.142,
        if kind == 0 { 2.69 } else { 3.71 },
    );
    b
}
