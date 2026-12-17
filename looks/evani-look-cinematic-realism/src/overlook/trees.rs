//! Rooted orchard, evergreen and riparian specimens. The placement stream
//! stays independent of branching. Every prototype is a complete tree in
//! metres, including its fine shoots and individual leaf membranes.
use super::botany::{self, Form, bough, lift, radial};
use super::*;

const BARK: [u32; 4] = [0x48392c, 0x554330, 0x564738, 0x665342];

/// Growth habit controls branch topology and leaf pigment together.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Habit {
    Coppice,
    Holm,
    Olive,
    Fir,
    Orchard,
}

/// Retain the reserved draws of the district's placement stream. Each
/// plant's branches, pigment and detail are then free to grow independently.
pub(super) fn branch_rng(layout: &mut Rng, stride: u32) -> Rng {
    let seed = layout.0;
    for _ in 0..stride {
        layout.unit();
    }
    Rng(seed.rotate_left(11) ^ 0x69fa2c17)
}

#[derive(Clone, Copy, PartialEq)]
enum Species {
    Pear,
    Holm,
    Olive,
    Alder,
    Pine,
    Cypress,
}
impl Species {
    fn palette(self) -> [u32; 3] {
        match self {
            Self::Pear => [0x4c4925, 0x817332, 0xb3924b],
            Self::Holm => [0x2d3e25, 0x56632e, 0x8c8f42],
            Self::Olive => [0x374427, 0x667044, 0x999e6c],
            Self::Alder => [0x374520, 0x62722f, 0x8e9141],
            Self::Pine => [0x243627, 0x44583b, 0x748652],
            Self::Cypress => [0x192a20, 0x354932, 0x546946],
        }
    }

    /// Form, length in metres and the ratio of half-width to length.
    fn blades(self) -> (Form, f32, f32) {
        match self {
            Self::Olive => (Form::Olive, 0.091, 0.131),
            Self::Pear => (Form::Pear, 0.098, 0.258),
            Self::Alder => (Form::Alder, 0.093, 0.304),
            _ => (Form::Holm, 0.105, 0.267),
        }
    }
}

/// The structural flush keeps open, folded leaves on every shoot at all
/// times. The interleaved buds are grown from the very same wood, with
/// identical placement, on approach. No crown is ever swapped or rescaled.
#[derive(Clone, Copy, PartialEq)]
enum Layer {
    Whole,
    Structural,
    Buds,
}

impl Layer {
    fn carries(self, index: usize) -> bool {
        match self {
            Self::Whole => true,
            Self::Structural => index.is_multiple_of(3),
            Self::Buds => !index.is_multiple_of(3),
        }
    }
}

struct Tree {
    layer: Layer,
    at: P,
    height: f32,
    species: Species,
    palette: [u32; 3],
    bark: u32,
    airy: bool,
    age: f32,
}
impl Tree {
    fn new(at: P, height: f32, species: Species, airy: bool, r: &mut Rng) -> Self {
        Self {
            at,
            height,
            species,
            airy,
            bark: r.pick(&BARK),
            palette: species.palette(),
            age: r.range(0.55, 1.),
            layer: Layer::Whole,
        }
    }

    fn color(&self, exposure: f32) -> u32 {
        if self.layer == Layer::Buds {
            return self.palette[if exposure < 0.525 { 0 } else { 2 }];
        }
        self.palette[if exposure < 0.37 {
            0
        } else if exposure < 0.79 {
            1
        } else {
            2
        }]
    }

    fn flush(&self, b: &mut Batch, r: &mut Rng, from: P, to: P, exposure: f32, count: usize) {
        let shoot = sub(to, from);
        let t = unit(shoot);
        let u = unit(cross(if t[1].abs() > 0.93 { EAST } else { UP }, t));
        let v = cross(t, u);
        let rotation = r.range(-PI, PI);
        let (form, size, aspect) = self.species.blades();
        let maturity = self.height.min(1.).sqrt().max(0.56);
        let size = size * r.range(0.84, 1.08) * maturity;
        for i in 0..count {
            let f = (i as f32 + r.range(0.27, 0.97)) / count as f32;
            let oil = self.species == Species::Olive;
            // Decussate olive pairs, spiral alternate phyllotaxis elsewhere.
            let (f, angle) = if oil {
                let cotyledon = (i / 2) as f32;
                (
                    f32::min(0.98, (cotyledon + 0.69) / count.div_ceil(2) as f32),
                    rotation + cotyledon * PI * 0.5 + (i % 2) as f32 * PI,
                )
            } else {
                (f, rotation + i as f32 * 2.39996)
            };
            let angle = angle + r.range(-0.175, 0.175);
            let radial = add(mul(u, angle.cos()), mul(v, angle.sin()));
            let twig = lerp(from, to, f);
            let forward = 0.37 + 0.65 * f + r.range(-0.15, 0.19);
            let axis = unit(lift(add(mul(t, forward), radial), r.range(-0.56, 0.14)));
            let len = size * r.range(0.75, 1.16);
            let end = add(twig, mul(axis, len));
            let roll = add(
                UP,
                add(mul(u, r.range(-0.76, 0.68)), mul(v, r.range(-0.65, 0.65))),
            );
            let wide = mul(unit(cross(axis, roll)), len * aspect * r.range(0.79, 1.23));
            let bow = mul(unit(cross(wide, axis)), len * r.range(0.051, 0.194));
            let curl = add(bow, mul(wide, r.range(-0.26, 0.26)));
            let value =
                exposure + f * 0.169 + r.range(-0.312, 0.242) + 0.155 * axis[1] - 0.121 * axis[0];
            let phase = r.range(-PI, PI);
            if !self.layer.carries(i) {
                continue;
            }
            let col = self.color(value);
            botany::leaf(b.mesh(Mat::Leaf, col), twig, end, curl, wide, form, phase);
        }
    }

    /// Several short extensions fork from a woody lateral. Petioles meet
    /// the actual wood; blade size is independent of branch length.
    fn spray(&self, b: &mut Batch, r: &mut Rng, base: P, tip: P, level: f32) {
        let h = self.height;
        let v = unit(sub(tip, base));
        let side = unit(cross(v, if v[1].abs() < 0.9 { UP } else { NORTH }));
        let up = cross(side, v);
        let phase = r.range(-PI, PI);
        let n = if self.airy || self.species == Species::Olive {
            4
        } else {
            3
        };
        let m = if h < 1. {
            5
        } else if h > 3.5 {
            8
        } else {
            7
        };
        for k in 0..n {
            let position = (k as f32 + 0.66) / n as f32;
            let start = lerp(base, tip, position);
            let angle = phase + k as f32 * 2.39 + r.range(-0.23, 0.23);
            let spread = add(mul(side, angle.cos()), mul(up, angle.sin()));
            let w = unit(lift(
                add(spread, mul(v, r.range(0.51, 1.57))),
                r.range(-0.16, 0.48),
            ));
            let len = r.range(0.118, 0.244) * mix(0.54, 1., ease(0.32, 2.7, h));
            let end = add(start, mul(w, len));
            let radius = len * 0.0126;
            stem(
                b.mesh(Mat::Wood, self.bark),
                start,
                end,
                radius,
                radius * 0.31,
                5,
            );
            let tone = level + r.range(-0.11, 0.094);
            self.flush(b, r, start, end, tone, m);
        }
    }

    fn limb(&self, b: &mut Batch, r: &mut Rng, from: P, to: P, radius: f32) {
        let h = self.height;
        let heading = unit([to[0] - from[0], 0., to[2] - from[2]]);
        let lateral = cross(heading, UP);
        let low = lift(
            add(
                lerp(from, to, 0.28),
                mul(lateral, r.range(-0.04, 0.055) * h),
            ),
            h * 0.044,
        );
        let elbow = lift(
            add(
                lerp(from, to, 0.64),
                mul(heading, r.range(-0.093, 0.058) * h),
            ),
            h * r.range(-0.02, 0.042),
        );
        let line = [from, low, elbow, to];
        let knots = [
            (from, radius),
            (low, radius * 0.81),
            (elbow, radius * 0.49),
            (to, radius * 0.15),
        ];
        bough(b.mesh(Mat::Wood, self.bark), &knots, 9, r.range(0., TAU));
        let arms = if h < 1. {
            3
        } else if h < 2.1 {
            4
        } else if h < 3.6 {
            5
        } else {
            6
        };
        let rotation = r.range(-PI, PI);
        for j in 0..arms {
            let f = (j as f32 + r.range(0.4, 1.)) / arms as f32;
            let (k, t) = if f < 0.42 {
                (1, f / 0.42)
            } else {
                (2, (f - 0.42) / 0.58)
            };
            let origin = lerp(line[k], line[k + 1], t);
            let side = if j % 2 == 0 { 1. } else { -1. };
            let spread = mul(lateral, h * side * r.range(0.07, 0.16));
            let reach = mul(heading, h * r.range(0.015, 0.121));
            let rise = if self.species == Species::Olive {
                r.range(-0.045, 0.103)
            } else {
                r.range(0.028, 0.116)
            };
            let end = lift(add(origin, add(reach, spread)), h * rise);
            let mid = lift(
                add(lerp(origin, end, 0.53), mul(spread, 0.18)),
                r.range(-0.04, 0.031) * h,
            );
            let root_width = radius * r.range(0.19, 0.35);
            bough(
                b.mesh(Mat::Wood, self.bark),
                &[
                    (origin, root_width),
                    (mid, root_width * 0.58),
                    (end, h * 0.0016),
                ],
                6,
                rotation + j as f32,
            );
            let density = if h < 1. {
                2
            } else if h > 3.5 || self.airy {
                4
            } else {
                3
            };
            for m in 0..density {
                let t = (m as f32 + r.range(0.39, 0.95)) / density as f32;
                let start = if t < 0.31 {
                    lerp(origin, mid, t / 0.31)
                } else {
                    lerp(mid, end, (t - 0.31) / 0.69)
                };
                let angle = rotation + m as f32 * 2.39 + j as f32 * 1.71;
                let axis = radial(angle);
                let extent = h * r.range(0.052, 0.105);
                let direction = add(mul(axis, extent), mul(reach, r.range(0.14, 0.57)));
                let draw = r.range(-0.039, 0.109) * h;
                let top = lift(add(start, direction), draw);
                stem(
                    b.mesh(Mat::Wood, self.bark),
                    start,
                    top,
                    0.0029 * h,
                    0.0012 * h,
                    5,
                );
                let level = 0.23 + 0.39 * (top[1] - self.at[1]) / h - 0.081 * axis[0]
                    + r.range(-0.15, 0.08);
                self.spray(b, r, start, top, level);
            }
        }
    }

    fn broadleaf(&self, b: &mut Batch, r: &mut Rng) {
        let p = self.at;
        let h = self.height;
        let radius = h * mix(0.018, 0.038, self.age) * if self.airy { 0.72 } else { 1. };
        let phase = r.range(-PI, PI);
        let bend = radial(phase);
        let side = cross(bend, UP);
        let split = if self.airy {
            0.152
        } else {
            match self.species {
                Species::Olive => 0.22,
                Species::Alder => 0.12,
                Species::Holm => 0.287,
                _ => 0.322,
            }
        };
        let ground = lift(p, h * 0.018);
        let shoulder = lift(
            add(p, mul(bend, r.range(0.01, 0.047) * h)),
            h * split * 0.65,
        );
        let fork = lift(add(p, mul(bend, r.range(0.012, 0.061) * h)), h * split);
        let tip = lift(add(fork, mul(side, h * 0.061)), h * 0.124);
        let foot = b.mesh(Mat::Wood, self.bark);
        botany::roots(foot, r, p, radius);
        bough(
            foot,
            &[
                (lift(p, -0.16 * h), radius * 1.38),
                (ground, radius * 1.21),
                (lerp(ground, shoulder, 0.42), radius * 0.98),
                (shoulder, radius * 0.84),
                (fork, radius * 0.904),
                (tip, radius * 0.51),
            ],
            17,
            phase,
        );
        // Long, twisting bark ridges gather on the buttress and disappear
        // into the upper fork. Their angular intervals are deliberately uneven.
        for j in 0..8 {
            let a = phase + j as f32 * 2.39;
            let ridge =
                |point: P, rot: f32, offset: f32| add(point, mul(radial(rot), radius * offset));
            bough(
                foot,
                &[
                    (ridge(ground, a, 1.12), radius * 0.13),
                    (
                        ridge(lerp(ground, shoulder, 0.42), a + 0.16, 0.95),
                        radius * 0.12,
                    ),
                    (ridge(shoulder, a + 0.29, 0.81), radius * 0.096),
                    (ridge(fork, a + 0.24, 0.81), radius * 0.042),
                ],
                5,
                a,
            );
        }
        if self.airy {
            for [x, y, z] in [
                [-0.395, 0.606, 0.09],
                [-0.22, 0.83, -0.196],
                [-0.034, 0.94, 0.078],
                [0.26, 0.768, -0.131],
                [0.408, 0.532, 0.11],
            ] {
                let end = add(p, mul([x, y, z], h));
                let base = lerp(shoulder, fork, r.unit());
                self.limb(b, r, base, end, h * 0.0147);
            }
            return;
        }
        let (spread, vertical) = match self.species {
            Species::Olive => (0.341, -0.027),
            Species::Pear => (0.22, 0.075),
            Species::Alder => (0.375, -0.076),
            _ => (0.285, 0.019),
        };
        let leaders = if h < 1. {
            4
        } else if h < 2.1 {
            5
        } else if h > 3.6 {
            7
        } else {
            6
        };
        for j in 0..leaders {
            let at = if j == 0 {
                tip
            } else if j % 2 == 0 {
                lerp(fork, tip, r.unit())
            } else {
                lerp(shoulder, fork, r.unit())
            };
            let angle = phase + j as f32 * 2.39 + r.range(-0.32, 0.38);
            let reach = if j == 0 {
                0.062
            } else {
                spread * r.range(0.61, 1.08)
            };
            let high = if j == 0 {
                0.829
            } else {
                r.range(0.483, 0.76) + vertical
            };
            let drift = mul(bend, h * (0.03 + 0.07 * (1. - self.age)));
            let end = lift(add(add(p, drift), mul(radial(angle), h * reach)), h * high);
            let thick = radius * r.range(0.365, 0.57);
            self.limb(b, r, at, end, thick);
        }
    }

    fn needles(&self, b: &mut Batch, r: &mut Rng, from: P, to: P, maturity: f32) {
        let t = unit(sub(to, from));
        let wing = unit(cross(t, if t[1].abs() > 0.93 { NORTH } else { UP }));
        let up = cross(wing, t);
        let phase = r.range(-PI, PI);
        let cypress = self.species == Species::Cypress;
        let size = self.height.min(1.3).sqrt();
        let count = if cypress { 9 } else { 7 };
        for j in 0..count {
            let f = (j as f32 + r.range(0.13, 0.82)) / count as f32;
            let a = phase + 2.39 * j as f32 + r.range(-0.2, 0.24);
            let spoke = add(mul(wing, a.cos()), mul(up, a.sin()));
            let length = size * r.range(0.048, 0.098);
            let start = lerp(from, to, f);
            let heading = unit(lift(add(mul(t, r.range(0.72, 1.42)), spoke), 0.29));
            let end = add(start, mul(heading, length));
            let width = length * if cypress { 0.142 } else { 0.077 };
            let side = mul(unit(cross(heading, spoke)), width);
            let spine = lift(lerp(start, end, 0.46), length * 0.098);
            let fold = add(mul(side, 0.63), mul(wing, 0.15 * width));
            let edge = lerp(spine, end, 0.59);
            let color = self.color(maturity + r.range(-0.24, 0.26) + f * 0.17);
            if !self.layer.carries(j) {
                continue;
            }
            ribbon(
                b.mesh(Mat::Leaf, color),
                &[
                    (sub(start, mul(side, 0.15)), add(start, mul(side, 0.15))),
                    (sub(spine, side), add(spine, side)),
                    (sub(edge, fold), add(edge, fold)),
                ],
                end,
            );
        }
    }

    fn evergreen(&self, b: &mut Batch, r: &mut Rng) {
        let (p, h) = (self.at, self.height);
        let slender = self.species == Species::Cypress;
        let heading = radial(r.range(0., TAU));
        let tilt = mul(heading, r.range(0.013, 0.078) * h);
        let width = h * if slender {
            r.range(0.061, 0.083)
        } else {
            r.range(0.153, 0.205)
        };
        let lower = if slender {
            r.range(0.075, 0.145)
        } else {
            r.range(0.156, 0.291)
        };
        let axis = |t: f32| lift(add(p, mul(tilt, t * t)), h * t);
        let timber = b.mesh(Mat::Wood, self.bark);
        let thickness = h * if slender { 0.022 } else { 0.033 };
        botany::roots(timber, r, p, thickness);
        bough(
            timber,
            &[
                (axis(-0.13), thickness * 1.45),
                (axis(0.), thickness * 1.31),
                (axis(0.074), thickness),
                (axis(0.32), thickness * 0.79),
                (axis(0.62), thickness * 0.56),
                (axis(0.81), thickness * 0.35),
                (axis(1.), 0.002),
            ],
            12,
            r.range(-PI, PI),
        );
        let whorls = if h > 3. { 13 } else { 10 };
        let rotation = r.range(0., TAU);
        for j in 0..whorls {
            let f = j as f32 / whorls as f32;
            let y = lower + f * (0.96 - lower);
            let count = if slender { 7 } else { 6 };
            for i in 0..count {
                let t = y + r.range(-0.023, 0.022);
                let angle = rotation
                    + j as f32 * 2.39
                    + TAU * i as f32 / count as f32
                    + r.range(-0.22, 0.19);
                let side = radial(angle);
                let across = cross(side, UP);
                let base = axis(t);
                let taper = if slender {
                    (1. - f.powi(3)).sqrt()
                } else {
                    1. - 0.84 * f
                };
                let radius = width * r.range(0.68, 1.24) * taper;
                let end = lift(
                    add(base, mul(side, radius)),
                    if slender {
                        0.132 * h
                    } else {
                        h * r.range(-0.057, 0.036)
                    },
                );
                let elbow = lift(lerp(base, end, 0.51), -0.034 * h);
                let crotch = 0.0065 * (1. - 0.49 * f) * h;
                bough(
                    b.mesh(Mat::Wood, self.bark),
                    &[(base, crotch), (elbow, crotch * 0.56), (end, crotch * 0.18)],
                    5,
                    angle,
                );
                for k in 0..7 {
                    let pos = (k as f32 + 0.9) / 7.;
                    let root = if pos < 0.5 {
                        lerp(base, elbow, 2. * pos)
                    } else {
                        lerp(elbow, end, pos * 2. - 1.)
                    };
                    let spread = if k % 2 == 0 { 1. } else { -1. };
                    let reach = add(
                        mul(side, 0.09 * radius),
                        mul(across, spread * radius * r.range(0.128, 0.463)),
                    );
                    let twig = lift(
                        add(root, reach),
                        h * if slender {
                            r.range(0.035, 0.073)
                        } else {
                            r.range(-0.022, 0.047)
                        },
                    );
                    let shade = 0.11 + 0.41 * f + 0.21 * pos;
                    stem(
                        b.mesh(Mat::Wood, self.bark),
                        root,
                        twig,
                        crotch * 0.28,
                        crotch * 0.068,
                        4,
                    );
                    self.needles(b, r, root, twig, shade);
                    let tip = lift(
                        add(twig, mul(side, 0.063 * h * taper)),
                        h * r.range(0.009, 0.033),
                    );
                    stem(
                        b.mesh(Mat::Leaf, self.palette[1]),
                        twig,
                        tip,
                        0.0016,
                        0.00052,
                        4,
                    );
                    self.needles(b, r, twig, tip, shade + 0.104);
                }
            }
        }
        self.needles(b, r, axis(0.92), axis(1.), 0.67);
    }

    fn grow(self, b: &mut Batch, r: &mut Rng) {
        if matches!(self.species, Species::Cypress | Species::Pine) {
            self.evergreen(b, r);
        } else {
            self.broadleaf(b, r);
        }
    }
}

/// Place fruit trees and conifers at the registered collision points. Mature
/// trees grow more branches and more leaves; leaves themselves stay small.
/// Plant sizes choose age classes, never camera distance or direction.
fn planting(layout: &mut Rng, p: P, height: f32, columnar: bool) -> Planting {
    let r = &mut branch_rng(layout, if columnar { 139 } else { 281 });
    let h = height * r.range(0.75, 1.1);
    let kind = if h < 0.98 {
        Species::Alder
    } else if columnar && r.unit() < 0.86 {
        if r.unit() < 0.63 {
            Species::Cypress
        } else {
            Species::Pine
        }
    } else {
        let variety = r.unit();
        if variety < 0.42 {
            Species::Olive
        } else if variety < 0.70 {
            Species::Pear
        } else {
            Species::Holm
        }
    };
    let (size, standard) = if h < 0.98 {
        (0, 0.64)
    } else if h < 2.1 {
        (1, 1.53)
    } else if h < 3.65 {
        (2, 2.88)
    } else {
        (3, 4.62)
    };
    // A genetic variant determines branch topology. Each individual also
    // receives independent proportions, lean direction and pigment.
    let variety = if size == 0 {
        r.range(0., 3.) as u32
    } else {
        r.range(0., 2.) as u32
    };
    let id = 0x4100_0000u32 | (kind as u32) << 8 | size << 4 | variety;
    let rotation = r.range(-PI, PI);
    let sy = h / standard;
    let scale = [sy * r.range(0.84, 1.118), sy, sy * r.range(0.86, 1.106)];
    let tint = r.pick(&[
        0xfffaf0, 0xdedbc8, 0xe5edce, 0xf3eace, 0xf4f5ee, 0xe3e9e3, 0xffedcd, 0xe9f1dc,
    ]);
    Planting {
        id,
        kind,
        standard,
        p,
        rotation,
        scale,
        tint,
    }
}

#[derive(Clone, Copy)]
struct Planting {
    id: u32,
    kind: Species,
    standard: f32,
    p: P,
    rotation: f32,
    scale: P,
    tint: u32,
}

fn prototype(b: &mut Batch, id: u32, h: f32, species: Species, layer: Layer) {
    let mut genes = Rng(botany::hash(id));
    let mut tree = Tree::new([0.; 3], h, species, false, &mut genes);
    tree.layer = layer;
    tree.grow(b, &mut genes);
}

pub(super) fn copse(b: &mut Batch, layout: &mut Rng, p: P, height: f32, columnar: bool) {
    let tree = planting(layout, p, height, columnar);
    let Planting {
        id,
        kind,
        standard,
        p,
        rotation,
        scale,
        tint,
    } = tree;
    b.grove(id, p, rotation, scale, tint, |local| {
        let layer = if kind == Species::Alder {
            Layer::Whole
        } else {
            Layer::Structural
        };
        prototype(local, id, standard, kind, layer);
    });
}

/// Perennial locations with shared additional leaf meshes. The growth does
/// not depend on looking in any particular direction. Its two age cohorts
/// enter at staggered world distances determined by the specimen.
pub(super) struct Canopy {
    library: std::collections::BTreeMap<u32, Parts>,
    placements: Vec<(MeshInstance, f32)>,
}
impl Canopy {
    pub(super) fn grow(lib: &mut MeshLibrary) -> Result<Self, String> {
        let mut library = std::collections::BTreeMap::new();
        for kind in [
            Species::Olive,
            Species::Pear,
            Species::Holm,
            Species::Pine,
            Species::Cypress,
        ] {
            for (age, standard) in [(1, 1.53), (2, 2.88), (3, 4.62)] {
                for variety in 0..2 {
                    let id = 0x4100_0000u32 | (kind as u32) << 8 | age << 4 | variety;
                    let mut sprigs = Batch::new();
                    prototype(&mut sprigs, id, standard, kind, Layer::Buds);
                    let mut buds = Batch::new();
                    for i in [0, 2] {
                        let col = kind.palette()[i];
                        let mesh = std::mem::take(sprigs.mesh(Mat::Leaf, col));
                        *buds.mesh(Mat::Leaf, col) = mesh;
                    }
                    library.insert(id, buds.install(lib)?);
                }
            }
        }
        Ok(Self {
            library,
            placements: Vec::new(),
        })
    }

    pub(super) fn survey(&mut self, plan: &Country) {
        self.placements.clear();
        valley::plantings(plan, &mut Vec::new(), |rng, p, height, site| {
            let valley::Site::Grove(columnar) = site else {
                // Named trees already carry all age cohorts on every branch.
                let _ = branch_rng(rng, 2639);
                return;
            };
            let tree = planting(rng, p, height, columnar);
            let Some(parts) = self.library.get(&tree.id) else {
                return;
            };
            let tint = rgb(tree.tint);
            let rotation = evani_render::math::quat_axis_angle(UP, tree.rotation);
            let reach = 32. + height * 3.1 + tree.rotation * 1.7;
            for (i, &model) in parts.iter().enumerate() {
                let part = MeshInstance {
                    position: tree.p,
                    scale: tree.scale,
                    rotation,
                    color: std::array::from_fn(|j| model.color[j] * tint[j]),
                    ..model
                };
                self.placements.push((part, reach + 9. * i as f32));
            }
        });
    }

    pub(super) fn around(&self, out: &mut Parts, origin: P, player: P) {
        let local = sub(player, origin);
        for &(mut part, reach) in &self.placements {
            let delta = sub(local, part.position);
            if dot(delta, delta) < reach * reach {
                part.position = add(origin, part.position);
                out.push(part);
            }
        }
    }
}

/// Plant at a local ground point in metres. Call inside [Batch::grove] to
/// reuse the same detailed specimen as often as needed. Its four surfaces
/// are one bark material and three leaf pigments.
pub fn sapling(b: &mut Batch, layout: &mut Rng, p: P, h: f32, habit: Habit) {
    if !h.is_finite() || h <= 0. || !p.iter().all(|v| v.is_finite()) {
        return;
    }
    let cultivated = matches!(habit, Habit::Coppice | Habit::Holm | Habit::Olive);
    let r = &mut branch_rng(layout, if cultivated { 45872 } else { 2639 });
    let species = match habit {
        Habit::Olive => Species::Olive,
        Habit::Coppice => Species::Pear,
        Habit::Fir => Species::Pine,
        Habit::Orchard if r.unit() < 0.54 => Species::Olive,
        Habit::Orchard if r.unit() < 0.70 => Species::Pear,
        _ => Species::Holm,
    };
    Tree::new(p, h, species, habit == Habit::Coppice, r).grow(b, r);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn leaf_faces(kind: Species, layer: Layer) -> BTreeSet<[[u32; 3]; 3]> {
        let mut batch = Batch::new();
        let id = 0x4100_0020 | ((kind as u32) << 8);
        prototype(&mut batch, id, 2.88, kind, layer);
        let mut faces = BTreeSet::new();
        for (i, col) in kind.palette().into_iter().enumerate() {
            if layer == Layer::Buds && i == 1 {
                continue;
            }
            let mesh = batch.mesh(Mat::Leaf, col);
            for &tri in mesh.indices.as_chunks::<3>().0 {
                let mut key = tri.map(|k| {
                    let v = mesh.vertices[k as usize];
                    [v[0].to_bits(), v[1].to_bits(), v[2].to_bits()]
                });
                key.sort_unstable();
                assert!(faces.insert(key), "mirrored or repeated leaf face");
            }
        }
        faces
    }

    #[test]
    fn opening_buds_reconstruct_exact_tree_without_duplicate_leaf_faces() {
        for kind in [
            Species::Olive,
            Species::Pear,
            Species::Holm,
            Species::Pine,
            Species::Cypress,
        ] {
            let permanent = leaf_faces(kind, Layer::Structural);
            let buds = leaf_faces(kind, Layer::Buds);
            let complete = leaf_faces(kind, Layer::Whole);
            assert!(!permanent.is_empty() && !buds.is_empty());
            assert!(permanent.is_disjoint(&buds));
            assert_eq!(permanent.len() + buds.len(), complete.len());
            assert!(permanent.is_subset(&complete) && buds.is_subset(&complete));
        }
    }

    #[test]
    fn repeated_root_positions_share_geometry_with_independent_yaw() {
        let mut b = Batch::new();
        let mut r = Rng(913874);
        for i in 0..180 {
            copse(&mut b, &mut r, [i as f32 * 3.25, 0., 0.], 3.05, false);
        }
        let mut lib = MeshLibrary::default();
        let parts = b.install(&mut lib).unwrap();
        assert!(lib.live_count() < parts.len() / 10);
        let mut placements = BTreeSet::new();
        for p in &parts {
            assert!(p.rotation.iter().chain(&p.scale).all(|x| x.is_finite()));
            if p.material == Mat::Wood.slot() {
                placements.insert(p.position[0].to_bits());
            }
        }
        assert_eq!(placements.len(), 180);
    }
}
