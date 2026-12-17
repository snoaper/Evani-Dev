//! Dry-laid field walls, loose limestone and split chestnut orchard rails.
//! Each wall follows the fall across the lane, with staggered beds and
//! projecting capstones. Colliders use the same positions as the courses.
use super::terrain::Survey;
use super::*;
use std::f32::consts::TAU;

pub(super) const LIME: &[u32] = &[0x736b5b, 0x897d6a, 0x918673, 0xa59884, 0xb0a38b];
const SHADE: &[u32] = &[0x615d51, 0x736b5b, 0x81796a, 0x88816c];
const WOOD: &[u32] = &[0x453123, 0x51402c, 0x69543b, 0x806344];
const IRON: u32 = 0x433d32;

fn v(mesh: &mut Mesh, p: P, n: P) {
    mesh.vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
}

/// Three battered perimeter rings, capped with uneven bedding planes.
/// The yaw axis lies along the longest face. Dimensions are half extents.
pub(super) fn limestone(b: &mut Batch, r: &mut Rng, centre: P, half: P, yaw: f32, col: u32) {
    let [l, h, w] = half;
    let (s, c) = yaw.sin_cos();
    let turn = |x: f32, y: f32, z: f32| [c * x + s * z, y, c * z - s * x];
    let corner = r.range(0.162, 0.44);
    let loop_ = [
        [-1., -1. + corner],
        [-1., 1. - corner],
        [-1. + corner, 1.],
        [1. - corner, 1.],
        [1., 1. - corner],
        [1., -1. + corner],
        [1. - corner, -1.],
        [-1. + corner, -1.],
    ];
    let m = b.mesh(Mat::Rock, col);
    let base = m.vertices.len() as u32;
    v(m, add(centre, [0., -h, 0.]), [0., -1., 0.]);
    let tip = turn(l * r.range(-0.262, 0.262), h, w * r.range(-0.281, 0.281));
    v(m, add(centre, tip), UP);
    for [x, z] in loop_ {
        let dx = x * r.range(0.932, 1.058);
        let dz = z * r.range(0.934, 1.058);
        let front = turn(dx.powi(3), 0., dz.powi(3));
        for (inset, y, lift) in [
            (0.817, -0.86, -1.2),
            (1., 0.04, 0.046),
            (0.788, 0.794, 1.28),
        ] {
            let k = inset * r.range(0.942, 1.053);
            let d = turn(dx * l * k, h * (y + r.range(-0.108, 0.091)), dz * w * k);
            v(m, add(centre, d), unit(add(front, [0., lift, 0.])));
        }
    }
    for i in 0..8 {
        let a = base + 2 + i * 3;
        let k = base + 2 + ((i + 1) % 8) * 3;
        m.indices.extend([
            base,
            k,
            a,
            a,
            k,
            k + 1,
            a,
            k + 1,
            a + 1,
            a + 1,
            k + 1,
            k + 2,
            a + 1,
            k + 2,
            a + 2,
            base + 1,
            a + 2,
            k + 2,
        ]);
    }
}

/// Pebbles use a cut lower face and a tilted shoulder above the walking
/// surface. Their normal field breaks up the sunward edge of the gravel.
pub(super) fn grit(b: &mut Batch, r: &mut Rng, p: P, size: f32) {
    let m = b.mesh(Mat::Rock, r.pick(LIME));
    let i = m.vertices.len() as u32;
    let a = r.range(0., TAU);
    let w = r.range(0.416, 0.847);
    let h = r.range(0.179, 0.472);
    v(m, add(p, [0., size * h, 0.]), UP);
    for j in 0..6 {
        let t = TAU * j as f32 / 6. + a;
        let dx = t.cos() * r.range(0.74, 1.);
        let dz = t.sin() * r.range(0.67, 1.);
        let normal = unit([dx, 0.718, dz]);
        v(m, add(p, mul([dx, -0.069, dz * w], size)), normal);
        m.indices.extend([i, i + 1 + (j + 1) % 6, i + 1 + j]);
    }
}

pub(super) fn contact(contacts: &mut Vec<P>, p: P, r: f32) {
    contacts.push([p[0], -p[2], r + 0.16]);
}

/// Build a wall along an existing sampled line, allowing the last blocks
/// to step down naturally where a stile or field entrance interrupts it.
pub(super) fn wall(b: &mut Batch, r: &mut Rng, land: &Survey, line: &[P], contacts: &mut Vec<P>) {
    if line.len() < 4 {
        return;
    }
    let length = line.len() - 1;
    let high = r.range(0.151, 0.195);
    for j in (0..length).step_by(2) {
        contact(contacts, line[j], 0.226);
    }
    contact(contacts, line[length], 0.206);
    for row in 0..4 {
        let cap = row == 3;
        let trim = if cap { 3 } else { row };
        let mut start = trim;
        while start + 1 < length - trim {
            let advance = if cap {
                3
            } else if row % 2 == 1 && start == trim {
                2
            } else if r.unit() < 0.44 {
                3
            } else {
                2
            };
            let stop = (start + advance).min(length - trim);
            let a = line[start];
            let d = line[stop];
            let u = sub(d, a);
            let length = u[0].hypot(u[2]);
            let p = lerp(a, d, 0.5);
            let angle = (-u[2]).atan2(u[0]);
            let y = land.height(p[0], p[2]);
            let h = high * (if cap { 0.739 } else { 1. });
            let mid = y + row as f32 * high + h * 0.5 - 0.045;
            let col = if cap {
                r.pick(&LIME[2..])
            } else {
                r.pick(SHADE)
            };
            let at = [
                p[0] + r.range(-0.009, 0.009),
                mid,
                p[2] + r.range(-0.009, 0.009),
            ];
            let w = if cap { 0.231 } else { r.range(0.169, 0.209) };
            let rise = h * 0.585 + u[1].abs() * 0.29;
            limestone(b, r, at, [length * 0.497, rise, w], angle, col);
            start = stop;
        }
    }
}

pub(super) fn rails(b: &mut Batch, r: &mut Rng, line: &[P], contacts: &mut Vec<P>) {
    let mut last = None;
    for &p in line.iter().step_by(9) {
        let foot = add(p, [0., -0.19, 0.]);
        let head = add(
            p,
            [
                r.range(-0.082, 0.064),
                r.range(0.927, 1.083),
                r.range(-0.05, 0.049),
            ],
        );
        b.beam(Mat::Wood, r.pick(WOOD), foot, head, 0.104, 0.102);
        b.rod(
            Mat::Wood,
            WOOD[1],
            head,
            add(head, [0., 0.037, 0.]),
            0.054,
            6,
        );
        contact(contacts, p, 0.104);
        if let Some((a, d)) = last {
            for t in [0.454, 0.828] {
                let u = lerp(a, d, t);
                let v = lerp(foot, head, t + 0.024);
                b.beam(Mat::Wood, r.pick(WOOD), u, v, 0.055, 0.088);
                b.rod(
                    Mat::Metal,
                    IRON,
                    lerp(foot, head, t - 0.012),
                    lerp(foot, head, t + 0.036),
                    0.076,
                    9,
                );
            }
            for j in 1..5 {
                contact(contacts, lerp(a, foot, j as f32 * 0.2), 0.061);
            }
        }
        last = Some((foot, head));
    }
}

pub(super) fn guide(b: &mut Batch, r: &mut Rng, p: P, angle: f32, contacts: &mut Vec<P>) {
    let (s, c) = angle.sin_cos();
    let at = |x: f32, y: f32, z: f32| add(p, [c * x + s * z, y, c * z - s * x]);
    b.beam(
        Mat::Wood,
        WOOD[1],
        at(0., -0.149, 0.),
        at(0., 1.805, 0.),
        0.139,
        0.137,
    );
    b.rod(
        Mat::Wood,
        WOOD[2],
        at(0., 1.79, 0.),
        at(0., 1.861, 0.),
        0.083,
        8,
    );
    b.rod(
        Mat::Metal,
        IRON,
        at(0., 1.641, 0.),
        at(0., 1.686, 0.),
        0.1,
        8,
    );
    for (y, sign) in [(1.449, 1.), (1.113, -1.)] {
        let f = |x: f32, y0: f32, z: f32| at(x * sign, y + y0, z * sign);
        let a = [
            [-0.301, -0.118],
            [0.449, -0.118],
            [0.594, 0.0],
            [0.449, 0.118],
            [-0.301, 0.118],
        ];
        let col = r.pick(&WOOD[1..]);
        let ring = |i: usize, z: f32| f(a[i][0], a[i][1], z);
        for i in 0..5 {
            let k = (i + 1) % 5;
            b.quad(
                Mat::Wood,
                col,
                ring(i, 0.087),
                ring(k, 0.087),
                ring(k, 0.144),
                ring(i, 0.144),
            );
            b.tri(
                Mat::Wood,
                col,
                f(0., 0., 0.144),
                ring(i, 0.144),
                ring(k, 0.144),
            );
            b.tri(
                Mat::Wood,
                WOOD[2],
                f(0., 0., 0.087),
                ring(k, 0.087),
                ring(i, 0.087),
            );
        }
        for u in [-1., 1.] {
            b.beam(
                Mat::Paint,
                0xd4ba7e,
                f(0.298, 0.065 * u, 0.149),
                f(0.387, 0., 0.149),
                0.015,
                0.028,
            );
            b.rod(
                Mat::Metal,
                IRON,
                f(0., 0.061 * u, 0.051),
                f(0., 0.061 * u, 0.152),
                0.014,
                9,
            );
        }
    }
    for i in 0..6 {
        let t = TAU * i as f32 / 6.;
        let q = at(0.126 * t.sin(), 0.025, 0.126 * t.cos());
        let col = r.pick(LIME);
        limestone(b, r, q, [0.099, 0.088, 0.064], t, col);
    }
    contact(contacts, p, 0.167);
}
