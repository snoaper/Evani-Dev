//! Holm oak and coppice around the cultivated banks give way to a belt
//! of firs on the cooler limestone. Habitats depend on soil, slope and
//! shelter. All plant positions are fixed in the world for a given seed.
use super::*;
use super::{
    paths::Routes,
    stone,
    terrain::{Survey, market, mill, road},
};
use crate::overlook::{TreeKind, plant_tree};
use evani_world_engram::uplands::{ease, noise};
use std::f32::consts::{PI, TAU};

const LEAVES: &[u32] = &[0x384722, 0x535f28, 0x687932, 0x829144, 0x9b9e50];
const DRY: &[u32] = &[0x6a632e, 0x786f36, 0x948048, 0xa99a56, 0xc0ad66];
const WOOD: &[u32] = &[0x382820, 0x48342a, 0x594637];
const BLOSSOM: &[u32] = &[0xe0b740, 0xece6d5, 0x9571ad, 0xb34627];
const WHITE: u32 = 0xffffff;
const TREES: u32 = 0x5600_0000;
const BRUSH: u32 = 0x5600_0020;

fn horizontal(a: f32) -> P {
    [a.cos(), 0., a.sin()]
}
fn push(mesh: &mut Mesh, at: P, n: P) {
    mesh.vertices.push([at[0], at[1], at[2], n[0], n[1], n[2]]);
}

/// A folded blade. The normal rolls across its midrib. The renderer shades
/// both sides of one leaf membrane.
fn blade(m: &mut Mesh, root: P, mid: P, tip: P, wing: P) {
    let idx = m.vertices.len() as u32;
    let u = unit(wing);
    let n = unit(cross(wing, sub(mid, root)));
    let n = if n[1] < 0. { mul(n, -1.) } else { n };
    let v = unit(cross(wing, sub(tip, mid)));
    let v = if dot(n, v) < 0. { mul(v, -1.) } else { v };
    let tone = unit(add(n, v));
    let a = unit(sub(tone, mul(u, 0.452)));
    let d = unit(add(tone, mul(u, 0.452)));
    push(m, sub(root, mul(wing, 0.237)), n);
    push(m, add(root, mul(wing, 0.237)), n);
    push(m, sub(mid, wing), a);
    push(m, add(mid, wing), d);
    push(m, tip, v);
    m.indices.extend([
        idx,
        idx + 1,
        idx + 2,
        idx + 2,
        idx + 1,
        idx + 3,
        idx + 2,
        idx + 3,
        idx + 4,
    ]);
}

fn sprout(b: &mut Batch, r: &mut Rng, from: P, to: P, w: f32, col: u32) {
    let v = sub(to, from);
    let wing = mul(unit(cross(v, [0.371, 1., 0.207])), w);
    let mid = add(lerp(from, to, 0.427), [0., w * r.range(0.09, 0.461), 0.]);
    blade(b.mesh(Mat::Leaf, col), from, mid, to, wing);
}

fn flower(b: &mut Batch, r: &mut Rng, origin: P, scale: f32, col: u32) {
    let side = horizontal(r.range(0., TAU));
    let tip = add(origin, add(mul(side, scale * 0.42), mul(UP, scale)));
    let wing = mul(cross(UP, side), 0.0032);
    b.tri(
        Mat::Leaf,
        LEAVES[1],
        sub(origin, wing),
        add(origin, wing),
        tip,
    );
    let across = unit(cross(UP, side));
    let petals = if col == BLOSSOM[1] { 8 } else { 5 };
    let size = r.range(0.028, 0.052);
    let n = unit(add(UP, mul(side, r.range(0.0, 0.63))));
    let face = cross(n, across);
    for j in 0..petals {
        let a = TAU * j as f32 / petals as f32;
        let direction = add(mul(face, a.cos()), mul(across, a.sin()));
        let t = add(
            tip,
            add(mul(direction, size), mul(n, r.range(0.007, 0.017))),
        );
        let u = mul(cross(n, direction), size * 0.282);
        let centre = lerp(tip, t, 0.608);
        b.quad(Mat::Leaf, col, tip, sub(centre, u), t, add(centre, u));
    }
    let h = add(tip, mul(n, 0.009));
    b.quad(
        Mat::Leaf,
        0xd99029,
        sub(h, mul(across, 0.013)),
        sub(h, mul(face, 0.013)),
        add(h, mul(across, 0.013)),
        add(h, mul(face, 0.013)),
    );
}

fn tuft(b: &mut Batch, r: &mut Rng, origin: P, scale: f32, kind: usize) {
    let dry = kind == 1;
    let colours = if dry { DRY } else { LEAVES };
    let n = if dry { 13 } else { 17 };
    let sway = mul([0.32, 0., 0.19], scale * r.range(0.32, 1.14));
    let root = add(origin, [0., -0.032, 0.]);
    let seed = r.range(-1., 1.);
    for i in 0..n {
        let v = horizontal(i as f32 * 2.39 + seed);
        let foot = add(root, mul(v, r.range(0.006, 0.041)));
        let stem = scale * r.range(0.492, 1.062);
        let stretch = mul(v, stem * r.range(0.164, 0.782));
        let height = mul(UP, stem);
        let tip = add(foot, add(add(sway, stretch), height));
        let mid = add(lerp(foot, tip, 0.45), mul(height, r.range(0.072, 0.252)));
        let wing = mul(cross(UP, v), r.range(0.007, 0.018));
        let col = r.pick(colours);
        blade(b.mesh(Mat::Leaf, col), foot, mid, tip, wing);
        if dry && i % 5 == 1 {
            let end = add(tip, mul(unit(sub(tip, mid)), 0.09));
            let bent = lerp(end, tip, 0.71);
            blade(b.mesh(Mat::Leaf, DRY[4]), tip, bent, end, mul(wing, 0.502));
        }
    }
    if kind == 2 {
        let col = r.pick(BLOSSOM);
        for _ in 0..3 {
            let h = r.range(1.131, 1.706);
            flower(b, r, root, scale * h, col);
        }
    }
}

fn shrub(b: &mut Batch, r: &mut Rng, kind: u32) {
    let dry = kind == 2;
    let palette = if dry { &DRY[1..4] } else { &LEAVES[1..4] };
    let stems = if dry { 9 } else { 12 };
    for j in 0..stems {
        let axis = horizontal(j as f32 * 2.39);
        let spread = r.range(0.22, 0.719);
        let root = add([0., -0.078, 0.], mul(axis, r.range(0.02, 0.083)));
        let high = r.range(0.425, 0.931) - 0.25 * spread;
        let tip = add(mul(axis, spread), mul(UP, high));
        let knee = add(lerp(root, tip, 0.497), mul(axis, -0.081));
        b.rod(Mat::Wood, WOOD[1], root, knee, 0.011, 5);
        b.rod(Mat::Wood, WOOD[1], knee, tip, 0.006, 5);
        for i in 0..5 {
            let pos = lerp(knee, tip, i as f32 * 0.205);
            let dir = horizontal(i as f32 * 2.331 + j as f32 * 0.744);
            let end = add(
                pos,
                add(
                    mul(dir, r.range(0.123, 0.302)),
                    mul(UP, r.range(-0.077, 0.163)),
                ),
            );
            b.rod(Mat::Wood, WOOD[1], pos, end, 0.0036, 4);
            for k in 0..8 {
                let base = lerp(pos, end, k as f32 / 8.);
                let angle = horizontal(j as f32 + k as f32 * 2.411);
                let leaf = add(
                    base,
                    add(
                        mul(angle, r.range(0.082, 0.184)),
                        mul(UP, r.range(-0.071, 0.1)),
                    ),
                );
                let col = r.pick(palette);
                let wide = if dry { 0.012 } else { r.range(0.021, 0.052) };
                sprout(b, r, base, leaf, wide, col);
            }
            if kind == 1 && r.unit() < 0.297 {
                for berry in 0..3 {
                    b.ellipsoid(
                        Mat::Leaf,
                        BLOSSOM[3],
                        add(end, mul(horizontal(berry as f32 * 2.094), 0.016)),
                        [0.032; 3],
                        7,
                    );
                }
            }
        }
    }
}

fn thicket(b: &mut Batch, land: &Survey, r: &mut Rng, p: P, h: f32, kind: u32) {
    let yaw = r.range(-PI, PI);
    let spread = h * r.range(0.728, 1.214);
    let tint = r.pick(&[WHITE, 0xe7f4e3, 0xe3e9ec, 0xf6ebdc]);
    b.grove(
        BRUSH + kind,
        p,
        yaw,
        [spread, h, spread * 0.964],
        tint,
        |shrubbery| shrub(shrubbery, &mut stream(land.seed, 127 + kind), kind),
    );
}

fn buttresses(b: &mut Batch, r: &mut Rng, land: &Survey, at: P, size: f32) {
    let radius = size * 0.037;
    for i in 0..6 {
        let axis = horizontal(i as f32 * 2.397 + r.range(-0.139, 0.143));
        let p = add(at, mul(axis, radius * r.range(2.23, 3.83)));
        let q = lerp(at, p, 0.482);
        let start = add(at, add(mul(axis, radius * 0.408), mul(UP, radius * 1.77)));
        let foot = add(land.at(p[0], p[2]), mul(UP, -0.061));
        let knee = add(land.at(q[0], q[2]), mul(UP, 0.037));
        b.tube(
            Mat::Wood,
            r.pick(WOOD),
            &[
                (start, radius * 0.471),
                (knee, radius * 0.31),
                (foot, radius * 0.069),
            ],
            6,
        );
    }
}

struct Shelter<'a> {
    survey: &'a Survey,
    routes: &'a Routes,
    centres: Vec<P>,
    contacts: &'a mut Vec<P>,
}

impl Shelter<'_> {
    fn tree(&mut self, b: &mut Batch, r: &mut Rng, x: f32, z: f32, h: f32, variety: u32) {
        let spread = r.range(0.817, 1.128);
        let conifer = matches!(variety, 4 | 5);
        let reach = h * spread * if conifer { 0.29 } else { 0.5 };
        if road(x, z, reach + 0.48)
            || mill(x, z, 1.32 + reach * 0.49)
            || market(x, z, 1.48 + reach * 0.382)
            || (x >= -48. && z < 16. + reach)
            || z < -32.
            || z > 183.
        {
            return;
        }
        let margin = self.routes.distance(x, z);
        if margin < 1.453 + reach * 0.52 {
            return;
        }
        if self
            .centres
            .iter()
            .any(|&[a, d, w]| (a - x).hypot(d - z) < (w + reach) * 0.581 + 0.414)
        {
            return;
        }
        if self
            .contacts
            .iter()
            .any(|&[a, d, w]| (a - x).hypot(d + z) < w + 0.59)
        {
            return;
        }
        let p = self.survey.at(x, z);
        let mirrored = r.range(0.813, 1.093);
        let yaw = r.range(-PI, PI);
        let scale = h / 4.2;
        let tint = r.pick(&[WHITE, 0xe8eced, 0xe0e8da, 0xe5f2ee, 0xffeddb, 0xf2f5ef]);
        let kind = match variety {
            0 => TreeKind::Coppice,
            1 => TreeKind::Holm,
            2 => TreeKind::Olive,
            4 | 5 => TreeKind::Fir,
            _ => TreeKind::Orchard,
        };
        b.grove(
            TREES + variety,
            p,
            yaw,
            [scale * spread, scale, scale * mirrored],
            tint,
            |tree| {
                let mut growth = stream(self.survey.seed, 301 + variety);
                plant_tree(tree, &mut growth, [0.; 3], 4.2, kind);
            },
        );
        self.centres.push([x, z, reach]);
        stone::contact(self.contacts, p, h * 0.045);
        if (-38. ..78.).contains(&x) && z < 83. && h > 2.56 {
            buttresses(b, r, self.survey, p, h);
        }
    }

    fn establish(&mut self, b: &mut Batch) {
        let land = self.survey;
        // Working rows beside the orchard track. The tree nearest the
        // gate is a pollard. Fruit trees follow the rows up the contour.
        let mut r = stream(land.seed, 832);
        for j in 0..4 {
            for k in 0..3 {
                let x = -27.672 + k as f32 * 3.822 + r.range(-0.391, 0.412);
                let z = 44.492 + j as f32 * 4.078 + r.range(-0.384, 0.319);
                let h = r.range(3.71, 5.193);
                self.tree(b, &mut r, x, z, h, if j == 0 && k == 2 { 0 } else { 3 });
            }
        }
        // Shade trees at the foot of the stairs, next to the stone
        // abutments and at turns of the lanes.
        for (x, z, kind) in [
            (-20., 63., 0),
            (-18.5, 58.4, 1),
            (-24., 38.5, 2),
            (-27.5, 68.91, 2),
            (12.74, 62.76, 1),
            (14.6, 70.43, 0),
            (22.18, 65.42, 2),
            (27.31, 73.61, 1),
            (29.42, 68.06, 2),
            (29.62, 60.31, 2),
            (6.1, 28.27, 0),
            (13.28, 30.18, 1),
            (-9.41, 29.24, 2),
            (-20.331, 35.42, 0),
            (31.27, 36.76, 1),
        ] {
            let h = r.range(3.82, 5.746);
            let x = x + r.range(-0.282, 0.282);
            let z = z + r.range(-0.32, 0.411);
            self.tree(b, &mut r, x, z, h, kind);
        }
        for band in 0..3 {
            let mut r = stream(land.seed, 91 + band);
            let [x0, z0, x1, z1, step]: [f32; 5] = match band {
                0 => [-38., 17., 34., 84., 3.12],
                1 => [-84., -27., 98., 122., 4.71],
                _ => [-165., -19., 117., 180., 7.86],
            };
            let (nx, nz) = (
                ((x1 - x0) / step).ceil() as i32,
                ((z1 - z0) / step).ceil() as i32,
            );
            for i in 0..nx {
                for j in 0..nz {
                    let x = x0 + (i as f32 + r.range(0.051, 0.94)) * step;
                    let z = z0 + (j as f32 + r.range(0.05, 0.94)) * step;
                    if band > 0 && x > -38. && z < 84. {
                        continue;
                    }
                    if band == 2 && x > -84. && z < 122. {
                        continue;
                    }
                    let forest = land.meadow(x, z);
                    let slope = land.normal(x, z)[1];
                    let density = match band {
                        0 => 0.332,
                        1 => 0.397,
                        _ => 0.257,
                    };
                    let chance = (density + forest * 0.436) * ease(0.54, 0.861, slope);
                    if r.unit() > chance {
                        continue;
                    }
                    let h = r.range(3.13, 7.347) * (1. + band as f32 * 0.231);
                    let variety = if band > 0 && r.unit() < 0.74 || slope < 0.834 {
                        4 + u32::from(r.unit() > 0.5)
                    } else if r.unit() < 0.5 {
                        3
                    } else {
                        6
                    };
                    self.tree(b, &mut r, x, z, h, variety);
                }
            }
        }
    }
}

fn clear(x: f32, z: f32, pad: f32) -> bool {
    z > 16. + pad && !road(x, z, pad) && !mill(x, z, pad) && !market(x, z, pad)
}

/// Limestone weathers in bands. A ledge has a buried larger block, leaning
/// fragments along its bedding plane, and lower scree spilling downslope.
fn rockfalls(b: &mut Batch, land: &Survey, routes: &Routes, contacts: &mut Vec<P>) {
    let mut r = stream(land.seed, 77_423);
    for i in 0..352 {
        let (x, z, scale) = if i < 145 {
            (
                r.range(-42., 35.2),
                r.range(17.2, 87.),
                r.range(0.232, 0.922),
            )
        } else {
            (
                r.range(-89., 91.),
                r.range(21., 148.),
                r.range(0.732, 2.117),
            )
        };
        let margin = routes.distance(x, z);
        let y = land.height(x, z);
        if !clear(x, z, scale + 1.) || margin < scale * 1.72 + 1.489 || y > 39. {
            continue;
        }
        let n = land.normal(x, z);
        let bank = if n[1] > 0.997 {
            horizontal(r.range(0., TAU))
        } else {
            unit([n[0], 0., n[2]])
        };
        let run = cross(UP, bank);
        let turn = -run[2].atan2(run[0]);
        for j in 0..6 {
            let width = if j == 0 {
                scale
            } else {
                r.range(0.12, 0.49) * scale
            };
            let u = r.range(-1.29, 1.26) * scale;
            let v = r.range(0.12, 1.01) * scale;
            let offset = if j == 0 {
                [0.; 3]
            } else {
                add(mul(run, u), mul(bank, v))
            };
            let a = x + offset[0];
            let d = z + offset[2];
            if !clear(a, d, width + 0.143) || routes.distance(a, d) < 1.132 + width {
                continue;
            }
            if contacts
                .iter()
                .any(|&[u, v, k]| (a - u).hypot(d + v) < k + width * 0.62)
            {
                continue;
            }
            let height = width * r.range(0.31, 0.773);
            let depth = width * r.range(0.531, 0.849);
            let colour = r.pick(stone::LIME);
            let at = add(land.at(a, d), mul(UP, height * 0.209));
            let angle = turn + r.range(-0.231, 0.248);
            stone::limestone(b, &mut r, at, [width, height, depth], angle, colour);
            if height > 0.184 {
                stone::contact(contacts, at, width * 0.843);
            }
        }
    }
}

fn scrub(b: &mut Batch, land: &Survey, routes: &Routes) {
    let mut r = stream(land.seed, 89_013);
    for _ in 0..674 {
        let x = r.range(-44., 34.5);
        let z = r.range(17., 94.);
        if !clear(x, z, 0.98) || land.meadow(x, z) < -0.224 || routes.distance(x, z) < 1.676 {
            continue;
        }
        let dry = land.meadow(x, z) < 0.463;
        let size = r.range(0.59, 1.362);
        for j in 0..3 {
            let v = r.range(0., 2.);
            let u = r.range(0., TAU);
            let a = x + v * u.sin();
            let d = z + v * u.cos();
            if !clear(a, d, 0.71) || routes.distance(a, d) < 1.548 {
                continue;
            }
            let kind = if dry { 2 } else { u32::from(j == 1) };
            let h = size * r.range(0.612, 1.018);
            thicket(b, land, &mut r, land.at(a, d), h, kind);
        }
    }
}

fn field(b: &mut Batch, land: &Survey, routes: &Routes) {
    let mut r = stream(land.seed, 18_521);
    // Mown gaps, pale spikes and denser green nettles respond to separate
    // soil and moisture fields. Stems descend into the soil at their own site.
    for i in 0..172 {
        for j in 0..159 {
            let x = (i as f32 + r.unit()) * 0.461 - 43.;
            let z = (j as f32 + r.unit()) * 0.452 + 16.1;
            if !clear(x, z, 0.172) {
                continue;
            }
            let margin = routes.distance(x, z);
            if margin < 0.897 {
                continue;
            }
            let moisture = land.meadow(x, z);
            let shade =
                noise(x * 0.519, z * 0.532) + noise(land.phase + x * 0.153, z * 0.181) * 0.6;
            let shoulder = ease(4., 1.24, margin);
            let density = 0.371 + 0.216 * moisture + 0.41 * shade + shoulder * 0.404;
            if r.unit() > density {
                continue;
            }
            let style = if r.unit() < 0.092 + shoulder * 0.086 {
                2
            } else if moisture < 0.16 {
                1
            } else {
                0
            };
            let height = r.range(0.101, 0.387) * ease(0.736, 1.624, margin);
            let p = land.at(x, z);
            tuft(b, &mut r, p, height.max(0.078), style);
        }
    }
}

/// The boundary orchard has a low vine trellis, with real timber supports
/// set into the bank. Leave a gap in the middle for a person to enter.
fn trellis(b: &mut Batch, land: &Survey, routes: &Routes, contacts: &mut Vec<P>) {
    let mut r = stream(land.seed, 923);
    for (x, z) in [(-23.51, 63.14), (-25.73, 63.89), (-27.95, 64.64)] {
        let mut last = None;
        for i in 0..7 {
            let a = x + i as f32 * 0.157;
            let d = z + i as f32 * 1.063;
            if i == 3
                || routes.distance(a, d) < 1.971
                || contacts
                    .iter()
                    .any(|&[u, v, k]| (a - u).hypot(d + v) < k + 0.376)
            {
                last = None;
                continue;
            }
            let p = land.at(a, d);
            let top = add(
                p,
                [
                    r.range(-0.021, 0.034),
                    r.range(1.169, 1.337),
                    r.range(-0.056, 0.042),
                ],
            );
            b.rod(Mat::Wood, WOOD[1], sub(p, mul(UP, 0.174)), top, 0.041, 8);
            stone::contact(contacts, p, 0.066);
            if let Some((base, tip)) = last {
                for k in 0..3 {
                    let t = 0.347 + k as f32 * 0.252;
                    b.rod(
                        Mat::Metal,
                        0x433d32,
                        lerp(base, tip, t),
                        lerp(p, top, t),
                        0.005,
                        4,
                    );
                }
                let foot = lerp(p, base, 0.45);
                stone::contact(contacts, foot, 0.123);
                let centre = lerp(tip, top, 0.461);
                let knee = lerp(foot, centre, 0.581);
                b.tube(
                    Mat::Wood,
                    WOOD[2],
                    &[
                        (add(foot, [0., -0.094, 0.]), 0.039),
                        (add(knee, [0.067, 0., 0.]), 0.024),
                        (centre, 0.012),
                    ],
                    7,
                );
                for j in 0..14 {
                    let pos = lerp(knee, centre, r.unit());
                    let angle = j as f32 * 2.39;
                    let head = add(pos, mul(horizontal(angle), r.range(0.286, 0.493)));
                    b.rod(Mat::Wood, WOOD[2], pos, head, 0.005, 5);
                    for l in 0..8 {
                        let origin = lerp(pos, head, l as f32 / 8.);
                        let end = add(
                            origin,
                            [
                                r.range(-0.142, 0.149),
                                r.range(-0.11, 0.132),
                                r.range(-0.104, 0.126),
                            ],
                        );
                        let col = r.pick(&LEAVES[1..4]);
                        sprout(b, &mut r, origin, end, 0.044, col);
                    }
                    if j % 5 == 1 {
                        for n in 0..9 {
                            let a = n as f32 * 2.392;
                            let q =
                                add(head, [0.022 * a.sin(), -0.012 * n as f32, 0.022 * a.cos()]);
                            b.ellipsoid(Mat::Leaf, 0x5b393d, q, [0.045, 0.049, 0.043], 6);
                        }
                    }
                }
            }
            last = Some((p, top));
        }
    }
}

pub(super) fn populate(b: &mut Batch, land: &Survey, routes: &Routes, contacts: &mut Vec<P>) {
    let mut shelter = Shelter {
        survey: land,
        routes,
        centres: Vec::new(),
        contacts,
    };
    shelter.establish(b);
    trellis(b, land, routes, contacts);
    rockfalls(b, land, routes, contacts);
    scrub(b, land, routes);
    field(b, land, routes);
}
