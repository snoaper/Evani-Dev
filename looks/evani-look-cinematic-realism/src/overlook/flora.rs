//! Oak leaves, grove silhouettes, hay grass, wildflowers and flower spikes.
use super::botany::{self, Form, blade, bough, lift, radial};
use super::*;

const OAK: [u32; 9] = [
    0x1f291a, 0x29351b, 0x35411d, 0x435121, 0x536625, 0x6a7129, 0x878331, 0xa79041, 0xbc9a43,
];
const GRASS: [u32; 10] = [
    0x4b5327, 0x575e26, 0x676829, 0x7c792e, 0x8c8737, 0x9f9344, 0xb2a255, 0xc0a364, 0xc6b074,
    0xd4b571,
];
const FLOWERS: [u32; 5] = [0xf4e4b7, 0xf5ebd7, 0xd5a62c, 0xe3b44c, 0xb6938a];

fn random_dir(r: &mut Rng) -> P {
    let v = r.range(-1., 1.);
    let w = (1. - v * v).sqrt();
    let (sn, cs) = r.range(-PI, PI).sin_cos();
    [sn * w, v, cs * w]
}

pub(super) fn leaf(mesh: &mut Mesh, base: P, end: P, curl: P, wide: P, oak: bool) {
    let form = if oak {
        botany::Form::Pedunculate
    } else {
        botany::Form::Holm
    };
    let phase = 19.3 * wide[0] + 16.21 * curl[2] + 3.7 * base[0] + 4.9 * base[2];
    botany::leaf(mesh, base, end, curl, wide, form, phase);
}

pub(super) fn sprig(b: &mut Batch, r: &mut Rng, a: P, c: P, length: f32, oak: bool) {
    let t = unit(sub(c, a));
    let tangent = unit(cross(if t[1].abs() > 0.93 { EAST } else { UP }, t));
    let side = cross(t, tangent);
    let offset = r.range(0., TAU);
    let value = r.range(0.45, if oak { 5.7 } else { 6.5 });
    for i in 0..9 {
        let f = r.range(0., 0.097) + i as f32 * 0.105;
        let base = lerp(a, c, f);
        let theta = offset + i as f32 * 2.39 + r.range(-0.25, 0.25);
        let (sn, cs) = theta.sin_cos();
        let outward = add(mul(tangent, sn), mul(side, cs));
        let axis = unit(add(
            mul(t, r.range(0.19, 0.96)),
            add(outward, [0., r.range(-0.55, 0.1), 0.]),
        ));
        let len = length * r.range(0.74, 1.26);
        let transverse = unit(cross(add(UP, mul(random_dir(r), 0.94)), axis));
        let wide = mul(transverse, len * r.range(0.19, 0.29));
        let curl = mul(unit(cross(axis, transverse)), len * r.range(0.05, 0.18));
        let end = add(base, mul(axis, len));
        let hue = (value + r.range(-1.6, 2.1) + f * 1.1).clamp(0., 8.9) as usize;
        leaf(b.mesh(Mat::Leaf, OAK[hue]), base, end, curl, wide, oak);
    }
}

/// A seed head with paired grain-bearing florets on a bowed rachis.
pub(super) fn barley(
    b: &mut Batch,
    r: &mut Rng,
    base: P,
    height: f32,
    stem_tint: u32,
    seed_tint: u32,
) {
    let wind = radial(r.range(-PI, PI));
    let end = lift(add(base, mul(wind, height * r.range(0.08, 0.41))), height);
    let mid = lift(lerp(base, end, 0.57), height * 0.055);
    let tip = lift(add(end, mul(wind, 0.05)), 0.052);
    let culm = b.mesh(Mat::Leaf, stem_tint);
    bough(
        culm,
        &[
            (base, 0.0018),
            (mid, 0.0013),
            (end, 0.00094),
            (tip, 0.00038),
        ],
        5,
        0.37,
    );
    let seeds = b.mesh(Mat::Leaf, seed_tint);
    let tangent = unit(sub(tip, end));
    for n in 0..9 {
        let start = lerp(end, tip, n as f32 / 9.);
        let out = radial(n as f32 * 2.39 + 0.38);
        let unit = unit(add(tangent, mul(out, r.range(0.39, 0.71))));
        let floret = add(start, mul(unit, r.range(0.012, 0.022)));
        let awn = add(floret, mul(unit, r.range(0.018, 0.036)));
        blade(seeds, start, floret, mul(out, 0.0016), 0.00244, 0.12, 3);
        stem(seeds, floret, awn, 0.00046, 0.00011, 3);
    }
}

/// A basal rosette. Mature leaves sprawl near the soil, new ones cup
/// inward on shorter petioles.
pub(super) fn dock(b: &mut Batch, r: &mut Rng, p: P, size: f32, colors: [u32; 2]) {
    let phase = r.range(0., TAU);
    for j in 0..9 {
        let a = phase + j as f32 * 2.4 + r.range(-0.15, 0.13);
        let f = j as f32 / 9.;
        let direction = radial(a);
        let len = size * r.range(0.79, 1.21);
        let reach = mul(direction, (1. - 0.74 * f) * len);
        let end = lift(add(p, reach), len * (0.14 + f * 0.89));
        let curl = lift(mul(direction, -len * 0.079), len * r.range(0.10, 0.29));
        let color = colors[usize::from(r.unit() < 0.45 + f * 0.26)];
        let edge = mul(cross(direction, UP), len * r.range(0.084, 0.155));
        botany::leaf(
            b.mesh(Mat::Leaf, color),
            p,
            end,
            curl,
            edge,
            Form::Dock,
            r.range(-PI, PI),
        );
    }
}

pub(super) fn flower(b: &mut Batch, r: &mut Rng, base: P, height: f32, petal: u32, culm: u32) {
    let direction = radial(r.range(0., TAU));
    let at = lift(
        add(base, mul(direction, height * r.range(0.09, 0.41))),
        height,
    );
    let mid = lift(lerp(base, at, 0.51), height * 0.056);
    bough(
        b.mesh(Mat::Leaf, culm),
        &[(base, 0.0023), (mid, 0.0015), (at, 0.00113)],
        5,
        0.71,
    );
    for i in 0..3 {
        let side = radial(1.71 + i as f32 * 2.39);
        let start = lerp(base, mid, 0.18 + 0.298 * i as f32);
        let tip = lift(add(start, mul(side, 0.064)), 0.063);
        botany::leaf(
            b.mesh(Mat::Leaf, culm),
            start,
            tip,
            [0., 0.015, 0.],
            mul(cross(side, UP), 0.009),
            Form::Olive,
            0.5,
        );
    }
    let facing = unit([
        r.range(-0.71, 0.71),
        r.range(0.46, 1.),
        r.range(-0.78, 0.73),
    ]);
    let x = unit(cross(EAST, facing));
    let z = cross(facing, x);
    let radius = r.range(0.013, 0.028);
    let count = if petal == FLOWERS[3] {
        5
    } else {
        r.range(9., 15.) as usize
    };
    let phase = r.range(-PI, PI);
    for j in 0..count {
        let angle = phase + TAU * j as f32 / count as f32 + r.range(-0.056, 0.064);
        let axis = add(mul(x, angle.sin()), mul(z, angle.cos()));
        let half = mul(
            cross(axis, facing),
            radius * if count > 5 { 0.219 } else { 0.441 },
        );
        let tip = add(
            add(at, mul(axis, radius * r.range(0.91, 1.09))),
            mul(facing, r.range(-0.004, 0.006)),
        );
        botany::leaf(
            b.mesh(Mat::Leaf, petal),
            at,
            tip,
            mul(facing, 0.0024),
            half,
            Form::Petal,
            angle,
        );
    }
    let pollen = b.mesh(Mat::Leaf, FLOWERS[2]);
    bough(
        pollen,
        &[
            (at, 0.0061),
            (add(at, mul(facing, 0.0031)), 0.0058),
            (add(at, mul(facing, 0.00483)), 0.0029),
        ],
        9,
        phase,
    );
}

/// Variable pitch, arch and twisting replace a repeated triangular fan.
/// The flattened oldest leaves radiate further than the fresh green shoots.
pub(super) fn tuft(b: &mut Batch, r: &mut Rng, p: P, size: f32, colors: [u32; 2], forb: bool) {
    let wind = radial(r.range(-PI, PI));
    let phase = r.range(0., TAU);
    let blades = r.range(7., 15.) as usize;
    for i in 0..blades {
        let out = radial(phase + i as f32 * 2.39 + r.range(-0.37, 0.38));
        let age = (i as f32 + r.unit()) / blades as f32;
        let root = add(p, mul(out, r.range(0.002, 0.023)));
        let reach = size * (0.29 + 0.67 * age) * r.range(0.6, 1.21);
        let side = add(mul(out, reach), mul(wind, 0.16 * size));
        let rise = size * r.range(0.72, 1.28) * (1. - age.powi(3) * 0.84);
        let end = lift(add(root, side), rise);
        let bow = lift(mul(side, -0.23), size * (0.104 + 0.285 * age));
        let width = if forb {
            r.range(0.0037, 0.0093)
        } else {
            r.range(0.0018, 0.0048)
        };
        let color = colors[usize::from(r.unit() < 0.21 + age * 0.44)];
        blade(
            b.mesh(Mat::Leaf, color),
            root,
            end,
            bow,
            width,
            r.range(-0.94, 0.94),
            if forb { 6 } else { 4 },
        );
    }
}

/// Broad, softly broken growth on the limestone shelf. A seed is a stand
/// centre rather than a square tile. Plants offset from it have individual
/// surveyed roots, so edge plants are also attached on steep sections.
pub(super) fn shelf_cover(x: f32, d: f32) -> f32 {
    let rho = ((x + 0.4) / 10.7).hypot((d - 5.8) / 10.2);
    ease(1.13, 0.62, rho + noise(x * 0.23, d * 0.28) * 0.092)
}

pub(super) fn understory(b: &mut Batch, r: &mut Rng, h: Ground<'_>, trunks: &mut Vec<[f32; 3]>) {
    use trees::Habit::*;
    for &(x, d, height, habit) in &[
        (-5.09, 13.3, 2.56, Coppice),
        (8.44, 12.58, 2.96, Holm),
        (9.63, 13.4, 2.61, Olive),
        (-7.15, 10.96, 1.87, Olive),
        (-9.8, 9.4, 3.4, Holm),
        (-5.3, 18.3, 2.64, Olive),
        (7.86, 11.6, 1.94, Holm),
    ] {
        trunks.push([x, d, 0.16 + height * 0.063]);
        trees::sapling(b, r, point(x, d, h), height, habit);
    }
    for i in 0..1820 {
        let north = r.range(-5.3, 17.1);
        let (cx, half) = trail(north);
        let east = if i % 3 == 0 {
            let sign = if r.unit() < 0.48 { -1. } else { 1. };
            cx + sign * half * r.range(0.87, 2.52)
        } else {
            r.range(-12.4, 11.8)
        };
        let cover = shelf_cover(east, north);
        if r.unit() > cover {
            continue;
        }
        let aspect = r.range(0.21, 0.77);
        let size = r.range(0.097, 0.252);
        let offset = r.range(0., TAU);
        let reach = r.range(0.09, 0.64);
        let shade = ease(0.6, -1.7, east) * ease(7.5, 4., north) * 1.6;
        let tint = (4.26 + 2.04 * noise(east * 0.71, north * 0.51) + r.range(-1.85, 1.87) - shade)
            .clamp(0., 7.95) as usize;
        let colors = [GRASS[tint], GRASS[tint + 2]];
        let flower_hue = if r.unit() < 0.27 {
            FLOWERS[3]
        } else if r.unit() < 0.08 {
            FLOWERS[4]
        } else {
            r.pick(&FLOWERS[..2])
        };
        let count = r.range(4., 13.) as usize;
        for _ in 0..count {
            let a = r.range(0., TAU);
            let arm = r.unit().sqrt() * reach;
            let x = east + arm * (a.cos() * offset.cos() + aspect * a.sin() * offset.sin());
            let d = north + arm * (a.cos() * offset.sin() - aspect * a.sin() * offset.cos());
            let margin = tread(x, d);
            if margin < 0.948 || x > 0. && (d - 4.).abs() < 0.61 {
                continue;
            }
            let edge = ease(0.93, 1.51, margin);
            let p = [x, h(x, d) - 0.039, -d];
            let ht = size * r.range(0.64, 1.22) * (0.32 + 0.68 * edge);
            tuft(b, r, p, ht, colors, i % 4 == 0);
            let fruit = r.unit();
            if fruit < 0.124 && ht > 0.092 {
                let height = ht * r.range(1.18, 1.81);
                if i % 4 == 0 {
                    flower(b, r, p, height, flower_hue, colors[0]);
                } else {
                    barley(b, r, p, height, colors[0], GRASS[9]);
                }
            } else if fruit > 0.975 && ht > 0.11 {
                dock(b, r, p, ht * 0.96, colors);
            }
        }
    }

    // Low drifts follow the orchard verge, away from the walking line.
    for &(x, d) in &[
        (1.36, 5.73),
        (1.72, 5.39),
        (0.96, 4.91),
        (1.01, 3.28),
        (-1.04, 4.18),
        (-1.23, 3.09),
        (-0.94, 5.27),
        (2.21, 6.83),
        (0.88, 6.15),
    ] {
        let col = r.pick(&FLOWERS[..4]);
        for _ in 0..12 {
            let u = x + r.range(-0.17, 0.19);
            let v = d + r.range(-0.17, 0.21);
            let p = [u, h(u, v) - 0.028, -v];
            let ht = r.range(0.11, 0.27);
            tuft(b, r, p, ht, [GRASS[1], GRASS[5]], false);
            flower(b, r, p, ht * 1.22, col, GRASS[2]);
        }
    }
}
