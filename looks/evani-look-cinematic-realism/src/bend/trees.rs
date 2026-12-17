//! Open-grown downy oaks on the lake side, scrub rooted in the cuts and
//! staggered conifer stands. Branches carry shoots rather than crown solids.
use super::*;

pub(super) use super::forest::{Species, plant};
const TWIG: u32 = 0x473522;

pub(super) fn limb(b: &mut Batch, m: Mat, col: u32, path: &[(P, f32)], sides: usize) {
    // Transport each section's axes along the branch. This avoids a sudden
    // change in the grain where a leaning leader turns through vertical.
    let mesh = b.mesh(m, col);
    let mut axis = [1., 0., 0.];
    let mut previous = UP;
    let start = mesh.vertices.len() as u32;
    let n = sides as u32;
    for (i, &(p, radius)) in path.iter().enumerate() {
        let (p0, r0) = path[i.saturating_sub(1)];
        let (p1, r1) = path[(i + 1).min(path.len() - 1)];
        let v = sub(p1, p0);
        // Bisect *directions* at joints. A long step past a short one
        // otherwise twists the short cross section back through itself.
        let tangent = if i == 0 || i + 1 == path.len() {
            unit(v)
        } else {
            unit(add(unit(sub(p, p0)), unit(sub(p1, p))))
        };
        if i > 0 {
            let rotate = cross(previous, tangent);
            let torque = cross(rotate, axis);
            let scale = 1. / (1. + dot(previous, tangent)).max(0.0001);
            axis = add(add(axis, torque), mul(cross(rotate, torque), scale));
        } else if dot(tangent, axis).abs() > 0.968 {
            axis = if tangent[2].abs() < 0.8 {
                [0., 0., 1.]
            } else {
                UP
            };
        }
        previous = tangent;
        let other = unit(cross(tangent, axis));
        axis = cross(other, tangent);
        let taper = (r0 - r1) / dot(v, v).sqrt().max(0.001);
        let row = mesh.vertices.len() as u32;
        for j in 0..n {
            let a = TAU * j as f32 / n as f32;
            let out = add(mul(axis, a.cos()), mul(other, a.sin()));
            let depth = if sides >= 10 {
                1. + 0.048 * (a * 5. + i as f32 * 0.39).sin()
                    + 0.072 * (a * 3. + i as f32 * 0.15).cos()
            } else {
                1.
            };
            let at = add(p, mul(out, radius * depth));
            let normal = unit(add(out, mul(tangent, taper)));
            mesh.vertices
                .push([at[0], at[1], at[2], normal[0], normal[1], normal[2]]);
            if i > 0 {
                let x = row + j;
                let y = row + (j + 1) % n;
                mesh.indices.extend([x - n, y - n, x, x, y - n, y]);
            }
        }
    }
    // Cap rings need their own axial normals. Sharing radial normals with
    // the side would make a cut twig or the face of a bolt look hollow.
    let end = mesh.vertices.len() as u32 - n;
    let last = path.len() - 1;
    for (offset, normal) in [
        (start, unit(sub(path[0].0, path[1].0))),
        (end, unit(sub(path[last].0, path[last - 1].0))),
    ] {
        let cap = mesh.vertices.len() as u32;
        for j in 0..n {
            let at = mesh.vertices[(offset + j) as usize];
            mesh.vertices
                .push([at[0], at[1], at[2], normal[0], normal[1], normal[2]]);
        }
        for j in 1..n - 1 {
            if offset == start {
                mesh.indices.extend([cap, cap + j + 1, cap + j]);
            } else {
                mesh.indices.extend([cap, cap + j, cap + j + 1]);
            }
        }
    }
}

/// A folded blade. The ridge runs from the petiole to the tip, with the two
/// faces catching the raking sun at different angles.
pub(super) fn leaf(b: &mut Batch, p: P, axis: P, n: P, size: f32, col: u32) {
    let cross_axis = unit(cross(axis, n));
    let up = cross(cross_axis, axis);
    let side = mul(cross_axis, size * 0.53);
    let base = sub(p, mul(axis, size * 0.92));
    let tip = add(p, mul(axis, size * 1.08));
    let heel = sub(p, mul(axis, size * 0.15));
    let left = add(add(heel, side), mul(up, size * 0.13));
    let right = add(sub(heel, side), mul(up, size * 0.24));
    b.tri(Mat::Leaf, col, base, left, tip);
    b.tri(Mat::Leaf, col, base, tip, right);
}

pub(super) fn grass(b: &mut Batch, r: &mut Rng, ground: P, size: f32) {
    let green = r.pick(FOLIAGE);
    for _ in 0..9 {
        let radial = direction(r.unit() * TAU);
        let foot = add(ground, mul(radial, r.unit() * size * 0.43));
        let side = mul(cross(radial, UP), size * r.range(0.036, 0.082));
        let tip = rise(
            add(foot, mul(radial, size * r.range(0.18, 0.84))),
            size * r.range(0.52, 1.31),
        );
        let blade = if r.unit() < 0.78 { green } else { 0xb0924b };
        b.tri(Mat::Leaf, blade, sub(foot, side), add(foot, side), tip);
    }
}

// One spray has a woody midrib, paired lateral leaves, and a terminal leaf.
fn spray(b: &mut Batch, r: &mut Rng, a: P, end: P, scale: f32, tint: u32, broad: bool) {
    let v = unit(sub(end, a));
    let side = unit(cross(v, UP));
    limb(
        b,
        Mat::Wood,
        TWIG,
        &[(a, 0.0058 * scale), (end, 0.0016 * scale)],
        3,
    );
    let count = if broad { 6 } else { 10 };
    for k in 0..count {
        let t = (k as f32 + 0.4) / count as f32;
        let offset = if k % 2 == 0 { 1. } else { -1. };
        let axis = unit(rise(
            add(
                mul(v, r.range(0.18, 1.13)),
                mul(side, offset * r.range(0.64, 1.15)),
            ),
            r.range(-0.88, 0.31),
        ));
        let n = unit(add(UP, mul(v, r.range(-0.77, 0.76))));
        let size = scale * r.range(0.059, 0.104) * if broad { 1.35 } else { 1. };
        let at = add(lerp(a, end, t), mul(axis, size * 0.92));
        let col = if r.unit() < 0.68 {
            tint
        } else {
            r.pick(FOLIAGE)
        };
        leaf(b, at, axis, n, size, col);
    }
    leaf(
        b,
        add(end, mul(v, 0.074 * scale)),
        v,
        UP,
        0.088 * scale,
        tint,
    );
}

pub(super) fn bush(b: &mut Batch, r: &mut Rng, root: P, h: f32) {
    for k in 0..7 {
        let dir = direction(k as f32 * 2.4 + r.unit() * 0.6);
        let p = rise(
            add(root, mul(dir, r.range(0.21, 0.64) * h)),
            h * r.range(0.3, 0.85),
        );
        limb(b, Mat::Wood, TWIG, &[(root, h * 0.022), (p, h * 0.007)], 3);
        let tint = r.pick(FOLIAGE);
        for j in 0..3 {
            let start = lerp(root, p, 0.46 + j as f32 * 0.27);
            let d = direction(r.unit() * TAU);
            let end = rise(add(start, mul(d, 0.29 * h)), h * r.range(0.08, 0.44));
            spray(b, r, start, end, h * 1.18, tint, true);
        }
    }
}

pub(super) fn oak(b: &mut Batch, r: &mut Rng, foot: P, h: f32, lean: P) {
    let twist = direction(r.unit() * TAU);
    let radius = h * r.range(0.034, 0.043);
    let trunk = |u: f32| {
        rise(
            add(
                add(foot, mul(lean, u)),
                mul(twist, (u * 11.4).sin() * h * 0.018),
            ),
            u * h,
        )
    };
    let path = [
        (-0.035, 1.73),
        (0.035, 1.42),
        (0.11, 1.06),
        (0.21, 0.97),
        (0.3, 0.91),
        (0.353, 1.03),
        (0.4, 0.8),
        (0.486, 0.65),
        (0.59, 0.51),
        (0.68, 0.42),
        (0.81, 0.26),
        (0.92, 0.09),
        (1., 0.02),
    ]
    .map(|(u, s)| (trunk(u), s * radius));
    limb(b, Mat::Wood, BARK, &path, 18);
    {
        for j in 0..12 {
            let angle = j as f32 * 2.4;
            let d = direction(angle);
            let root = add(foot, mul(d, radius * r.range(2.1, 3.8)));
            let tip = rise(add(root, mul(direction(angle + 0.4), radius * 1.1)), -0.13);
            let start = add(trunk(0.13), mul(d, radius * 0.7));
            let heel = add(trunk(0.04), mul(d, radius * 1.02));
            limb(
                b,
                Mat::Wood,
                BARK,
                &[
                    (start, radius * 0.27),
                    (heel, radius * 0.48),
                    (rise(root, -0.035), radius * 0.19),
                    (tip, radius * 0.022),
                ],
                7,
            );
            // Long splines of rough raised bark around the root collar.
            let strake: Vec<_> = path
                .iter()
                .take(7)
                .enumerate()
                .map(|(i, &(p, rad))| {
                    let side = direction(angle + 0.08 * (i as f32 * 1.8 + angle).sin());
                    (
                        add(p, mul(side, rad * 0.97)),
                        radius * (0.092 - i as f32 * 0.01),
                    )
                })
                .collect();
            limb(
                b,
                Mat::Wood,
                if j % 3 == 0 { 0x302a21 } else { 0x5d4c35 },
                &strake,
                4,
            );
        }
    }
    if lean[0] < -0.9 {
        // Old cliff oaks are asymmetric. Their heaviest limbs follow the
        // open side of the crown toward the lake instead of the rock face.
        overhang(b, &mut r.clone(), trunk(0.246), h / 6.6);
    }
    let phase = r.unit() * TAU;
    let count = 15;
    for k in 0..count {
        let u = k as f32 / count as f32;
        let theta = phase + 2.4 * k as f32 + r.range(-0.29, 0.29);
        let d = direction(theta);
        let side = cross(d, UP);
        let length = h * r.range(0.31, 0.48) * (1. - 0.45 * u);
        let rad = radius * (0.55 - 0.39 * u);
        let start = trunk(0.235 + u * 0.66 + r.unit() * 0.044);
        let elbow = rise(
            add(start, mul(d, length * 0.21)),
            length * r.range(0.21, 0.44),
        );
        let bend = rise(
            add(elbow, mul(direction(theta + 0.41), length * 0.26)),
            length * r.range(0.08, 0.35),
        );
        let fork = rise(
            add(bend, mul(direction(theta - 0.19), length * 0.23)),
            length * r.range(-0.09, 0.18),
        );
        let tip = rise(
            add(fork, mul(d, length * 0.28)),
            length * r.range(0.02, 0.33),
        );
        let branch = [
            (start, rad),
            (elbow, rad * 0.76),
            (bend, rad * 0.63),
            (fork, rad * 0.41),
            (tip, rad * 0.09),
        ];
        limb(b, Mat::Wood, BARK, &branch, 8);
        for j in 0..7 {
            let index = 1 + j % 3;
            let attachment = lerp(branch[index].0, branch[index + 1].0, r.range(0.03, 0.98));
            let sign = if j % 2 == 0 { -1. } else { 1. };
            let d2 = unit(add(
                mul(side, sign * r.range(0.48, 1.14)),
                mul(d, r.range(-0.32, 0.91)),
            ));
            let len = length * r.range(0.22, 0.46);
            let middle = rise(
                add(attachment, mul(d2, len * 0.52)),
                len * r.range(0.01, 0.48),
            );
            let end = rise(
                add(middle, mul(direction(theta + sign * 0.91), len * 0.43)),
                len * r.range(-0.17, 0.64),
            );
            limb(
                b,
                Mat::Wood,
                TWIG,
                &[
                    (attachment, rad * 0.32),
                    (middle, rad * 0.164),
                    (end, rad * 0.041),
                ],
                4,
            );
            let tint = r.pick(FOLIAGE);
            let scale = (h / 5.5).clamp(0.83, 1.39);
            for t in 0..7 {
                let origin = lerp(middle, end, r.unit());
                let d3 = direction(theta + 2.4 * t as f32 + r.unit() * 0.6);
                let top = rise(
                    add(origin, mul(d3, scale * r.range(0.18, 0.39))),
                    scale * r.range(-0.17, 0.32),
                );
                spray(b, r, origin, top, scale, tint, false);
            }
        }
    }
}

/// Rooting is derived from the exact vertices that form the outer bank.
/// Keeping the old trees next to the rail leaves the inlet visible while
/// the eastern and village plantings follow the same surveyed surface.
pub(super) fn roadside(b: &mut Batch, r: &mut Rng, rows: &[Vec<P>], barriers: &mut Vec<[f32; 4]>) {
    let pick = |distance: f32, k: usize| rows[((distance * 4.).round() as usize) % rows.len()][k];
    let near = rise(pick(1.5, 5), -0.09);
    let far = rise(pick(8.5, 5), -0.07);
    for [x, _, z] in [near, far] {
        barriers.push([x - 0.17, z, x + 0.17, z]);
    }
    oak(b, r, near, 5.75, [-0.22, 0., 0.19]);
    oak(b, r, far, 7.17, [0.42, 0., 0.07]);
    for (s, h) in [
        (7.6, 0.79),
        (11.3, 0.84),
        (17., 0.64),
        (21., 0.59),
        (26., 1.02),
        (30.4, 1.4),
    ] {
        brush(b, r, pick(s, 9), h);
    }
    for (s, h) in [(27.3, 3.8), (38.6, 6.8), (47.3, 5.7)] {
        let p = rise(pick(s, 11), -0.085);
        barriers.push([p[0] - h * 0.022, p[2], p[0] + h * 0.022, p[2]]);
        oak(b, r, p, h, [0.28, 0., -0.33]);
    }
}

pub(super) fn brush(b: &mut Batch, r: &mut Rng, p: P, h: f32) {
    let kind = (r.unit() * 2.) as u32;
    let yaw = r.unit() * TAU;
    let mut random = Rng((0x42001000u32 + kind).wrapping_mul(0x9e3779b9));
    let col = r.pick(&[0xffeddb, 0xffffef, 0xe3f4db, 0xe8edfc, 0xd7cfb6]);
    b.grove(0x42001000 + kind, p, yaw, [h, h, h], col, |patch| {
        bush(patch, &mut random, [0., -0.038, 0.], 1.);
    });
}

/// A tuft sprouts from the ground triangle rather than a horizontal plane.
/// Blade bends and seed heads follow a shared wind direction.
pub(super) fn tuft(b: &mut Batch, r: &mut Rng, root: P, n: P, h: f32) {
    let grass = &[0x4c5528, 0x687239, 0x77793a, 0x969152, 0xa48b49, 0x7f7136];
    let shade = r.pick(grass);
    let tangent = unit(cross([0.11, 0., 1.], n));
    let binormal = cross(n, tangent);
    let wind = mul([1., 0., 0.21], h * r.range(0.08, 0.38));
    for k in 0..11 {
        let angle = k as f32 * 2.4 + r.unit() * 0.49;
        let dir = add(mul(tangent, angle.cos()), mul(binormal, angle.sin()));
        let root = add(sub(root, mul(n, 0.014)), mul(dir, h * r.range(0.012, 0.19)));
        let side = mul(cross(dir, n), h * r.range(0.021, 0.055));
        let high = h * r.range(0.49, 1.22);
        let point = rise(
            add(add(root, wind), mul(dir, h * r.range(0.15, 0.68))),
            high,
        );
        let bend = rise(lerp(root, point, 0.48), high * 0.24);
        let col = if k % 3 == 0 { r.pick(grass) } else { shade };
        let m = b.mesh(Mat::Leaf, col);
        let base = m.vertices.len() as u32;
        let lower = unit(cross(side, sub(bend, root)));
        let upper = unit(cross(side, sub(point, bend)));
        let middle = unit(add(lower, upper));
        for (p, face) in [
            (sub(root, side), lower),
            (add(root, side), lower),
            (sub(bend, mul(side, 0.66)), middle),
            (add(bend, mul(side, 0.66)), middle),
            (point, upper),
        ] {
            m.vertices
                .push([p[0], p[1], p[2], face[0], face[1], face[2]]);
        }
        m.indices.extend([
            base,
            base + 1,
            base + 2,
            base + 1,
            base + 3,
            base + 2,
            base + 2,
            base + 3,
            base + 4,
        ]);
    }
    if r.unit() < 0.078 {
        let tip = rise(add(root, wind), 1.69 * h);
        let side = [0.0026, 0., 0.];
        b.tri(Mat::Leaf, shade, sub(root, side), add(root, side), tip);
        for j in 0..7 {
            let axis = unit(rise(direction(j as f32 * 2.4), 1.35));
            let p = lerp(root, tip, 0.71 + j as f32 * 0.047);
            leaf(b, add(p, mul(axis, 0.018)), axis, UP, 0.019, 0xc0a861);
        }
    }
}

fn overhang(b: &mut Batch, r: &mut Rng, origin: P, scale: f32) {
    let at = |x, y, z| add(origin, mul([x, y, z], scale));
    let leader = [
        (origin, 0.126),
        (at(-0.49, 0.46, 0.07), 0.112),
        (at(-0.81, 0.98, 0.17), 0.095),
        (at(-1.59, 1.37, 0.06), 0.067),
        (at(-2.51, 1.59, 0.26), 0.058),
        (at(-3.29, 1.92, 0.58), 0.041),
        (at(-4.27, 2.1, 0.27), 0.017),
        (at(-4.88, 2.16, 0.55), 0.006),
    ];
    limb(b, Mat::Wood, BARK, &leader, 10);
    for j in 0..28 {
        let i = 1 + j % 6;
        let base = lerp(leader[i].0, leader[i + 1].0, r.unit());
        let sign = if j % 2 == 0 { -1. } else { 1. };
        let off = mul(
            [
                r.range(-0.82, 0.12),
                r.range(-0.22, 0.54),
                sign * r.range(0.51, 1.46),
            ],
            scale,
        );
        let hinge = rise(add(base, mul(off, 0.54)), r.range(0.04, 0.24));
        let end = add(base, off);
        let thick = leader[i].1 * 0.36;
        limb(
            b,
            Mat::Wood,
            BARK,
            &[(base, thick), (hinge, thick * 0.61), (end, thick * 0.21)],
            5,
        );
        let tint = r.pick(FOLIAGE);
        for k in 0..13 {
            let foot = lerp(hinge, end, r.unit());
            let side = direction(2.4 * k as f32 + r.unit() * 0.72);
            let drop = r.range(-0.45, 0.24);
            let tip = rise(add(foot, mul(side, r.range(0.18, 0.47))), drop);
            spray(b, r, foot, tip, scale, tint, false);
        }
    }
}

pub(super) fn crag_oak(b: &mut Batch, r: &mut Rng, foot: P, h: f32) {
    oak(b, r, foot, h, [-0.98, 0., -0.18]);
}
