//! Two farmsteads overlooking the eastern switchbacks. The buildings sit
//! on deep stone plinths cut into their respective hillside.
use super::*;

const FARMS: [(f32, f32, f32); 2] = [(105.5, -18.4, 0.44), (115.6, 34.8, -0.72)];
const TIMBER: u32 = 0x59432f;
const TILE: [u32; 4] = [0x78422d, 0x904f37, 0x995c42, 0x874c32];

pub(super) fn farmyard(x: f32, z: f32) -> bool {
    FARMS
        .iter()
        .any(|&(u, v, _)| (x - u).abs() < 10.5 && (z - v).abs() < 12.6)
}

#[derive(Clone, Copy)]
struct Plot {
    p: P,
    angle: f32,
}
impl Plot {
    fn at(self, x: f32, y: f32, z: f32) -> P {
        let (s, c) = self.angle.sin_cos();
        add(self.p, [x * c + z * s, y, z * c - x * s])
    }
    fn block(self, b: &mut Batch, m: Mat, col: u32, [x, y, z]: P, size: P) {
        b.block_yaw(m, col, self.at(x, y, z), size, 0., self.angle);
    }
}

fn shutter(b: &mut Batch, f: Plot, x: f32, y: f32, z: f32) {
    let sign = z.signum();
    let col = 0x424736;
    f.block(b, Mat::Glass, 0x444846, [x, y, z], [0.84, 1.04, 0.058]);
    for dx in [-0.456, 0., 0.456] {
        f.block(
            b,
            Mat::Wood,
            TIMBER,
            [x + dx, y, z + 0.036 * sign],
            [0.056, 1.14, 0.074],
        );
    }
    for dy in [-0.54, 0., 0.54] {
        f.block(
            b,
            Mat::Wood,
            TIMBER,
            [x, y + dy, z + 0.037 * sign],
            [0.91, 0.064, 0.076],
        );
    }
    for side in [-1., 1.] {
        f.block(
            b,
            Mat::Wood,
            col,
            [x + side * 0.682, y, z + 0.05 * sign],
            [0.397, 1.14, 0.09],
        );
        for j in 0..6 {
            f.block(
                b,
                Mat::Wood,
                0x53583d,
                [
                    x + side * 0.682,
                    y - 0.44 + j as f32 * 0.176,
                    z + 0.103 * sign,
                ],
                [0.35, 0.064, 0.037],
            );
        }
    }
    f.block(
        b,
        Mat::Rock,
        0xad977a,
        [x, y - 0.61, z + 0.097 * sign],
        [1.08, 0.105, 0.245],
    );
}

fn roof(b: &mut Batch, r: &mut Rng, f: Plot, w: f32, d: f32, eave: f32, rise: f32) {
    let outer = w + 0.38;
    let end = d + 0.48;
    let peak = eave + rise;
    for side in [-1., 1.] {
        let x = side * outer;
        let z = side * end;
        let far = f.at(x, eave - 0.083, z);
        let near = f.at(-x, eave - 0.083, z);
        b.quad(
            Mat::Tile,
            TILE[0],
            near,
            far,
            f.at(x, peak, 0.),
            f.at(-x, peak, 0.),
        );
        b.beam(Mat::Wood, TIMBER, near, far, 0.174, 0.19);
        let count = (2. * outer / 0.179).ceil() as usize;
        let step = 2. * outer / count as f32;
        // Convex pantile crowns overlap the joints of the darker bed.
        for j in 0..count {
            let at = -outer + step * (j as f32 + 0.5);
            let col = r.pick(&TILE);
            for k in 0..3 {
                let profile = |n: usize, distance: f32| {
                    let a = n as f32 / 3. * std::f32::consts::PI;
                    f.at(
                        at + step * 0.34 * a.cos() * side,
                        peak - (rise + 0.083) * distance + 0.075 * a.sin() + 0.014,
                        distance * z,
                    )
                };
                b.quad(
                    Mat::Tile,
                    col,
                    profile(k + 1, 1.),
                    profile(k, 1.),
                    profile(k, 0.),
                    profile(k + 1, 0.),
                );
            }
        }
        for j in 0..10 {
            let x = (j as f32 / 9. - 0.5) * w * 2.;
            b.beam(
                Mat::Wood,
                TIMBER,
                f.at(x, eave + 0.012, side * (d - 0.1)),
                f.at(x, eave - 0.19, z),
                0.084,
                0.104,
            );
        }
    }
    trees::limb(
        b,
        Mat::Tile,
        TILE[2],
        &[
            (f.at(-outer, peak + 0.039, 0.), 0.106),
            (f.at(outer, peak + 0.039, 0.), 0.106),
        ],
        9,
    );
}

fn building(b: &mut Batch, r: &mut Rng, f: Plot, house: bool) {
    let (w, d, eave, loft) = if house {
        (3.82, 2.77, 4.92, 1.54)
    } else {
        (2.84, 2.23, 3.47, 1.29)
    };
    let render = if house { 0xccb68e } else { 0xae9974 };
    f.block(
        b,
        Mat::Rock,
        0x756d5a,
        [0., -2., 0.],
        [2. * w + 0.23, 4.96, 2. * d + 0.22],
    );
    f.block(
        b,
        Mat::Plaster,
        render,
        [0., eave * 0.5, 0.],
        [2. * w, eave, 2. * d],
    );
    for side in [-1., 1.] {
        let x = side * w;
        b.tri(
            Mat::Plaster,
            render,
            f.at(x, eave, side * d),
            f.at(x, eave, -side * d),
            f.at(x, eave + loft, 0.),
        );
        for z in [d, -d] {
            for j in 0..(eave / 0.32) as usize {
                let width = if j % 2 == 0 { 0.39 } else { 0.24 };
                let col = r.pick(&[0x9a8b72, 0xaa957a, 0xb5a182]);
                f.block(
                    b,
                    Mat::Rock,
                    col,
                    [
                        x - side * 0.08,
                        j as f32 * 0.32 + 0.15,
                        z - z.signum() * 0.088,
                    ],
                    [width, 0.298, 0.56 - width * 0.57],
                );
            }
        }
        if house {
            for dx in [-2.32, 0., 2.32] {
                shutter(b, f, dx, 3.52, side * d);
            }
            for dx in [-2.32, 2.32] {
                shutter(b, f, dx, 1.59, side * d);
            }
        } else {
            for dx in [-1.77, 1.77] {
                shutter(b, f, dx, 1.72, side * d);
            }
        }
        for j in 0..10 {
            let c = if j % 2 == 0 { TIMBER } else { BARK };
            f.block(
                b,
                Mat::Wood,
                c,
                [(j as f32 - 4.5) * 0.119, 1.22, side * (d + 0.09)],
                [0.117, 2.16, 0.079],
            );
        }
        f.block(
            b,
            Mat::Wood,
            0x4c3928,
            [0., 2.39, side * (d + 0.12)],
            [1.49, 0.193, 0.168],
        );
        f.block(
            b,
            Mat::Rock,
            0x918675,
            [0., 0.17, side * (d + 0.36)],
            [1.49, 0.37, 0.76],
        );
    }
    roof(b, r, f, w, d, eave, loft);
    if house {
        f.block(
            b,
            Mat::Plaster,
            0xc0ad95,
            [1.45, eave + 1.28, -1.03],
            [0.48, 2.29, 0.59],
        );
        f.block(
            b,
            Mat::Tile,
            TILE[1],
            [1.45, eave + 2.49, -1.03],
            [0.64, 0.15, 0.72],
        );
    }
}

pub(super) fn farms(b: &mut Batch, r: &mut Rng, ground: &dyn Fn(f32, f32) -> f32) {
    for (x, z, angle) in FARMS {
        let farm = Plot {
            p: [x, ground(x, z) - 0.07, z],
            angle,
        };
        building(b, r, farm, true);
        let [bx, _, bz] = farm.at(1.71, 0., 8.12);
        building(
            b,
            r,
            Plot {
                p: [bx, ground(bx, bz) - 0.1, bz],
                angle: angle + 0.19,
            },
            false,
        );
        for k in 0..4 {
            let [u, _, v] = farm.at(-6.34 - k as f32 * 0.19, 0., k as f32 * 4. - 3.46);
            let h = r.range(3.21, 5.63);
            trees::plant(
                b,
                r,
                [u, ground(u, v) - 0.14, v],
                h,
                trees::Species::Orchard,
            );
        }
    }
}
