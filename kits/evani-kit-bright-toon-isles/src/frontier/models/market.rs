//! Garden walls and stalls at the sides of each house's private approach.
//! Local +Z points into the street. Geometry and collision use the same
//! anchors and rectangular plinths. The centre remains a pedestrian route.
use super::{Kind, MeshId, MeshLibrary, Models, P, Parts, Role as R, Site, transform};
use evani_world_engram::style::{beam, place};

const HALF_X: f32 = 0.625;
const HALF_Z: f32 = 0.3125;

#[derive(Clone, Copy)]
struct Bay {
    x: f32,
    z: f32,
    shop: usize,
    quarter: i8,
}

fn bays(s: &Site, blocks: bool) -> [Bay; 3] {
    let v = s.variant.rotate_left(11).wrapping_mul(0xb529_7a4d);
    let offset = if blocks { 0.6875 } else { 0.9375 };
    let side = s.width * 0.5 - s.scale * offset;
    let z = s.depth * 0.5 + s.scale * 0.4375;
    let sign = if v & 8 == 0 { 1. } else { -1. };
    let stall = match v % 5 {
        0 => 2,
        1 => 3,
        2 => 4,
        _ => 0,
    };
    let garden = if ((v >> 5) & 1) == 0 { 1 } else { 5 };
    [
        Bay {
            x: sign * side,
            z,
            shop: stall,
            quarter: 0,
        },
        Bay {
            x: -sign * side,
            z,
            shop: garden,
            quarter: 0,
        },
        // A garden wall returns along one side. Keep the end of the
        // narrowest block plot well inside its level terrace.
        Bay {
            x: sign * (s.width * 0.5 + s.scale * 0.4375),
            z: if blocks {
                0.
            } else {
                (((v >> 17) & 7) as f32 - 3.5) * 0.319 * s.scale
            },
            shop: if v & 0x200 == 0 { 5 } else { 2 },
            quarter: if sign > 0. { 1 } else { -1 },
        },
    ]
}

pub(in crate::frontier) fn hit(s: &Site, blocks: bool, x: f64, z: f64, pad: f32) -> bool {
    if s.kind != Kind::House {
        return false;
    }
    let (a, b) = ((x - s.x) as f32, (z - s.z) as f32);
    let (sn, cs) = s.yaw.sin_cos();
    let (u, w) = (a * cs - b * sn, a * sn + b * cs);
    bays(s, blocks).iter().any(|bay| {
        let (rx, rz) = if bay.quarter == 0 {
            (HALF_X, HALF_Z)
        } else {
            (HALF_Z, HALF_X)
        };
        let dx = ((u - bay.x).abs() - rx * s.scale).max(0.);
        let dz = ((w - bay.z).abs() - rz * s.scale).max(0.);
        dx * dx + dz * dz <= pad.max(0.).powi(2)
    })
}

impl Models {
    pub(super) fn fit_out(&mut self, lib: &mut MeshLibrary) -> Result<(), String> {
        if self.market.is_empty() {
            for kind in 0..6 {
                let stock = Stall::new(&self.style).build(kind);
                self.market
                    .push(self.bake(lib, stock, [1.; 3], [2. * HALF_X, 2. * HALF_Z])?);
            }
        }
        Ok(())
    }

    pub(super) fn frontage(&self, parts: &mut Parts, s: &Site, pos: P) {
        if s.kind != Kind::House {
            return;
        }
        let (sn, cs) = s.yaw.sin_cos();
        for Bay {
            x,
            z,
            shop,
            quarter,
        } in bays(s, self.blocks)
        {
            let at = [pos[0] + x * cs + z * sn, pos[1], pos[2] + z * cs - x * sn];
            let start = parts.len();
            parts.extend_from_slice(&self.market[shop].parts);
            transform(
                &mut parts[start..],
                at,
                s.yaw + f32::from(quarter) * std::f32::consts::FRAC_PI_2,
                s.scale,
            );
            for p in &mut parts[start..] {
                p.scale[1] = self.rise(s);
            }
        }
    }
}

struct Stall<'a> {
    style: &'a str,
    pieces: Parts,
    stripe: R,
    trim: R,
    leaf: R,
    fruit: R,
    wood: R,
    block: bool,
    mist: bool,
}

impl<'a> Stall<'a> {
    fn new(style: &'a str) -> Self {
        let mist = style == "WK22";
        let (stripe, trim, leaf, fruit) = match style {
            "WK04" => (R::Roof, R::Trim, R::Leaf, R::Accent),
            "WK14" => (R::Roof, R::Glass, R::Leaf, R::Accent),
            "WK08" => (R::Cloth, R::Trim, R::Ground, R::Skin),
            "WK22" => (R::Ink, R::Wood, R::Leaf, R::Glass),
            _ => (R::Accent, R::Trim, R::Leaf, R::Accent),
        };
        Self {
            style,
            pieces: vec![],
            stripe,
            trim,
            leaf,
            fruit,
            wood: if mist { R::Ink } else { R::Wood },
            block: style == "WK08",
            mist,
        }
    }

    fn put(&mut self, mesh: MeshId, material: R, mut p: P, mut span: P, tone: f32) {
        let shape = if self.block {
            for i in 0..3 {
                let n = (span[i] * 16.).round().max(1.);
                let a = (p[i] * 16. - 0.5 * n).round();
                span[i] = n / 16.;
                p[i] = (a + n * 0.5) / 16.;
            }
            MeshId::CUBE
        } else {
            mesh
        };
        place(&mut self.pieces, shape, material, p, span, tone);
    }
    fn board(&mut self, m: R, p: P, span: P) {
        self.put(MeshId::BEVEL_CUBE, m, p, span, 1.);
    }
    fn bead(&mut self, m: R, p: P, span: P, tone: f32) {
        self.put(MeshId::LOW_SPHERE, m, p, span, tone);
    }
    fn stalk(&mut self, role: R, p: P, q: P, w: f32) {
        if self.block {
            let h = q[1] - p[1];
            self.board(role, [p[0], p[1] + h * 0.5, p[2]], [w, h.abs(), w]);
        } else {
            beam(&mut self.pieces, role, p, q, w, w);
        }
    }
    fn build(mut self, kind: usize) -> Parts {
        let goods = matches!(kind, 0 | 3);
        let timber = if goods { self.wood } else { R::Rock };
        let h = if goods { 0.75 } else { 0.4375 };
        self.board(
            timber,
            [0., h * 0.5 - 0.125, 0.],
            [2. * HALF_X, h + 0.25, 2. * HALF_Z],
        );
        let face = if goods { R::Wood } else { self.trim };
        if !self.block {
            for j in -4i32..=4 {
                self.put(
                    MeshId::BEVEL_CUBE,
                    face,
                    [j as f32 * 0.131, h * 0.49, 0.307],
                    [0.124, h - 0.088, 0.046],
                    0.84 + 0.113 * (j + 5).rem_euclid(4) as f32,
                );
            }
        }
        self.board(self.trim, [0., h + 0.03125, 0.], [1.25, 0.0625, 0.625]);
        if goods {
            self.produce(h + 0.0625, kind == 3);
        } else {
            self.bed(h + 0.0625, kind == 2);
        }
        match kind {
            0 | 3 => self.canopy(kind == 3),
            1 | 4 => self.lamp(h + 0.0625, kind == 4),
            2 => self.topiary(h + 0.0625),
            _ => self.trellis(h + 0.0625),
        }
        if self.style == "WK01" {
            toon(&mut self.pieces);
        }
        self.pieces
    }

    fn produce(&mut self, h: f32, books: bool) {
        for side in [-1., 1.] {
            self.board(
                self.wood,
                [0., h + 0.061, side * 0.28],
                [1.248, 0.126, 0.064],
            );
        }
        for i in -1i32..=1 {
            let x = i as f32 * 0.375;
            let dye = match i {
                -1 => self.fruit,
                0 => self.leaf,
                _ => {
                    if self.mist {
                        R::Glow
                    } else {
                        R::Trim
                    }
                }
            };
            self.board(self.wood, [x - 0.194, h + 0.059, 0.], [0.051, 0.112, 0.476]);
            if books || self.mist {
                for k in -1..=1 {
                    let u = x + k as f32 * 0.106;
                    let height = 0.311 + 0.067 * ((k + i + 3) % 3) as f32;
                    if self.mist {
                        self.put(
                            MeshId::CYLINDER,
                            dye,
                            [u, h + height * 0.5, 0.043],
                            [0.103, height, 0.107],
                            0.46,
                        );
                        self.put(
                            MeshId::CYLINDER,
                            self.wood,
                            [u, h + height + 0.027, 0.043],
                            [0.042, 0.079, 0.041],
                            1.,
                        );
                    } else {
                        self.board(dye, [u, h + height * 0.5, 0.], [0.097, height, 0.339]);
                        self.board(
                            self.trim,
                            [u, h + height - 0.066, 0.173],
                            [0.092, 0.026, 0.013],
                        );
                    }
                }
            } else {
                for row in 0..2 {
                    for side in [-1., 1.] {
                        self.bead(
                            dye,
                            [x + side * 0.086, h + 0.081, row as f32 * 0.183 - 0.089],
                            [0.173, 0.182, 0.177],
                            0.85 + 0.29 * row as f32,
                        );
                    }
                }
                self.bead(dye, [x, h + 0.211, 0.], [0.184, 0.186, 0.18], 1.22);
                self.bead(
                    self.leaf,
                    [x + 0.044, h + 0.312, 0.],
                    [0.134, 0.041, 0.077],
                    1.04,
                );
            }
        }
    }

    fn canopy(&mut self, books: bool) {
        let y = if books { 2.63 } else { 2.395 };
        let rail = y - 0.21;
        for side in [-1., 1.] {
            let x = 0.539 * side;
            self.stalk(self.wood, [x, 0.73, -0.202], [x, y, -0.202], 0.076);
            self.board(self.trim, [x, y - 0.017, -0.202], [0.145, 0.131, 0.143]);
            if !self.block {
                self.stalk(self.wood, [x, y - 0.608, -0.202], [x, rail, 0.399], 0.044);
                self.stalk(self.wood, [x, y, -0.202], [x, rail, 0.399], 0.048);
            }
        }
        self.board(self.wood, [0., y - 0.029, -0.21], [1.431, 0.079, 0.082]);
        self.board(self.wood, [0., rail - 0.029, 0.387], [1.427, 0.078, 0.076]);
        for i in -4i32..=4 {
            let x = i as f32 * 0.166;
            let m = if i % 2 == 0 || self.mist {
                self.stripe
            } else {
                R::Wall
            };
            let point = |t: f32| {
                [
                    x,
                    y + 0.043 - 0.21 * t - 0.062 * (std::f32::consts::PI * t).sin(),
                    -0.311 + 0.812 * t,
                ]
            };
            for j in 0..4 {
                let a = point(j as f32 / 4.);
                let b = point((j + 1) as f32 / 4.);
                if self.block {
                    self.board(
                        m,
                        [
                            i as f32 * 0.1875,
                            2.4375 - j as f32 / 16. + if books { 0.25 } else { 0. },
                            j as f32 * 0.25 - 0.1875,
                        ],
                        [0.1875, 0.125, 0.25],
                    );
                } else {
                    beam(&mut self.pieces, m, a, b, 0.165, 0.066);
                }
            }
            let drop = if self.mist {
                0.144 + 0.066 * (x * 9.).sin()
            } else {
                0.123
            };
            if self.block {
                self.board(
                    m,
                    [
                        i as f32 * 0.1875,
                        2.1875 + if books { 0.25 } else { 0. },
                        0.625,
                    ],
                    [0.1875, 0.125, 0.125],
                );
            } else {
                self.bead(m, [x, rail - 0.023, 0.489], [0.18, drop * 2., 0.105], 1.);
            }
        }
    }

    fn bed(&mut self, h: f32, compact: bool) {
        for j in -3i32..=3 {
            let x = j as f32 * 0.164;
            let t = (j as f32 * 2.39).sin();
            let y = h + 0.187 + if compact { 0. } else { 0.109 * t };
            self.bead(
                self.leaf,
                [x, h + 0.109, 0.046],
                [0.267, 0.304, 0.359],
                0.864 + 0.167 * t,
            );
            if self.block {
                self.board(self.leaf, [x, h + 0.25, 0.032], [0.0625, 0.25, 0.0625]);
                self.board(
                    if j % 2 == 0 { R::Accent } else { R::Skin },
                    [x, h + 0.438, 0.032],
                    [0.125; 3],
                );
                continue;
            }
            self.stalk(self.leaf, [x, h, 0.], [x, y + 0.111, 0.164], 0.023);
            let flower = if self.style == "WK04" && j % 2 == 0 {
                R::Cloth
            } else {
                self.fruit
            };
            for k in 0..5 {
                let (s, c) = (k as f32 * 1.257 + t).sin_cos();
                self.bead(
                    flower,
                    [x + c * 0.061, y + 0.111 + s * 0.06, 0.164],
                    [0.091, 0.096, 0.077],
                    1.16 + 0.173 * t,
                );
            }
            self.bead(self.trim, [x, y + 0.111, 0.211], [0.068; 3], 1.164);
        }
    }

    fn lamp(&mut self, h: f32, tall: bool) {
        let x = if tall { 0.25 } else { 0. };
        let y = if tall { 2.125 } else { 1.75 };
        self.stalk(self.wood, [x, h, -0.095], [x, y, -0.095], 0.126);
        self.board(self.trim, [x, y - 0.058, -0.094], [0.256, 0.122, 0.248]);
        self.board(self.wood, [x, y + 0.028, -0.094], [0.417, 0.079, 0.423]);
        self.put(
            if self.style == "WK01" {
                MeshId::SPHERE
            } else {
                MeshId::BEVEL_CUBE
            },
            R::Glow,
            [x, y + 0.256, -0.094],
            [0.323, 0.396, 0.327],
            1.1,
        );
        for side in [-1., 1.] {
            for sign in [-1., 1.] {
                self.board(
                    self.wood,
                    [x + 0.154 * side, y + 0.252, -0.094 + sign * 0.154],
                    [0.035, 0.403, 0.037],
                );
            }
        }
        self.board(self.wood, [x, y + 0.471, -0.094], [0.457, 0.078, 0.45]);
        self.put(
            MeshId::CONE,
            self.stripe,
            [x, y + 0.608, -0.094],
            [0.486, 0.224, 0.48],
            0.767,
        );
        self.bead(
            self.trim,
            [x, y + 0.736, -0.094],
            [0.106, 0.111, 0.109],
            1.09,
        );
    }

    fn topiary(&mut self, h: f32) {
        self.stalk(self.wood, [0., h, -0.052], [0., 1.383, -0.052], 0.128);
        for i in 0..8 {
            let (s, c) = (i as f32 * 2.39).sin_cos();
            let r = 0.281 - i as f32 * 0.021;
            let y = 1.224 + i as f32 * 0.079;
            self.bead(
                self.leaf,
                [c * r, y, -0.047 + s * r * 0.6],
                [0.608, 0.586, 0.513],
                0.904 + 0.291 * c,
            );
            self.bead(
                self.fruit,
                [c * (r + 0.159), y + 0.069, s * (r + 0.135) * 0.63],
                [0.14; 3],
                1.176,
            );
        }
    }

    fn trellis(&mut self, h: f32) {
        for s in [-1., 1.] {
            self.stalk(
                self.wood,
                [s * 0.505, h, -0.198],
                [s * 0.505, 1.686, -0.198],
                0.083,
            );
        }
        for k in 0..3 {
            self.board(
                self.wood,
                [0., 0.888 + k as f32 * 0.348, -0.198],
                [1.209, 0.081, 0.078],
            );
        }
        for j in -4i32..=4 {
            let x = j as f32 * 0.126;
            let length = 2 + (j + 6) % 4;
            for k in 0..length {
                let y = 1.64 - k as f32 * 0.128;
                self.bead(
                    if k + 1 == length {
                        self.fruit
                    } else {
                        self.leaf
                    },
                    [x + 0.022 * (k as f32).sin(), y, -0.103],
                    [0.18, 0.192, 0.201],
                    1.082 - 0.061 * k as f32,
                );
            }
        }
    }
}

pub(super) fn toon(parts: &mut Parts) {
    // WK01's named finishes use their own slot ordering.
    for p in parts {
        p.material = [4, 3, 5, 0, 2, 11, 8, 7, 12, 10, 1, 13, 9, 0, 15, 6][p.material as usize];
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn market_bays_keep_doors_open_and_follow_the_parcel_turn() {
        for blocks in [false, true] {
            for variant in (0u32..256).map(|k| k.wrapping_mul(0x9e3779b9)) {
                let yaw = if blocks {
                    (variant % 4) as f32 * std::f32::consts::FRAC_PI_2
                } else {
                    (variant % 997) as f32 * 0.023
                };
                let (sn, cs) = yaw.sin_cos();
                let scale = if blocks {
                    1.
                } else {
                    0.79 + 0.402 * ((variant % 256) as f32 / 255.)
                };
                let site = Site {
                    x: 718_429.5,
                    z: -184_337.5,
                    y: 1.,
                    yaw,
                    kind: Kind::House,
                    variant,
                    scale,
                    width: if blocks { 5. } else { 6.4 * scale },
                    depth: if blocks { 3.375 } else { 5.8 * scale },
                    radius: 5.,
                    street: Some([0., 0.]),
                };
                let blocked = |x: f32, z: f32, pad| {
                    hit(
                        &site,
                        blocks,
                        site.x + f64::from(x * cs + z * sn),
                        site.z + f64::from(z * cs - x * sn),
                        pad,
                    )
                };
                for bay in bays(&site, blocks) {
                    assert!(blocked(bay.x, bay.z, 0.));
                    let reach = if bay.quarter == 0 { HALF_Z } else { HALF_X };
                    assert!(blocked(bay.x, bay.z + reach * scale - 0.01, 0.));
                    assert!(!blocked(bay.x, bay.z + reach * scale + 0.01, 0.));
                }
                for n in 0..15 {
                    assert!(!blocked(0., site.depth * 0.5 + n as f32 * 0.125, 0.745));
                }
            }
        }
    }

    #[test]
    fn block_market_and_roof_corners_are_whole_fine_cells() {
        for stock in (0..6)
            .map(|n| Stall::new("WK08").build(n))
            .chain((0..2).map(|n| super::super::roofs::build("WK08", 5.625, n)))
        {
            for part in stock {
                assert_eq!(part.mesh, MeshId::CUBE);
                for i in 0..3 {
                    for sign in [-0.5, 0.5] {
                        let corner = (part.position[i] + sign * part.scale[i]) * 16.;
                        assert_eq!(corner, corner.round());
                    }
                }
            }
        }
    }
}
