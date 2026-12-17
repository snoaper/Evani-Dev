//! A pollarded oak at the head of the old wall. The fork at the top of
//! the bole is open. An old lateral reaches out over the cart path.
use super::*;

const BARK: [u32; 7] = [
    0x291e17, 0x382820, 0x48342a, 0x594637, 0x675341, 0x786754, 0x8a785f,
];
type Limb = (P, f32);

fn curve(nodes: &[Limb], u: f32) -> Limb {
    let i = (u.floor() as usize).min(nodes.len() - 2);
    let s = u - i as f32;
    let (a, b) = (nodes[i], nodes[i + 1]);
    let (p, q) = (
        nodes[i.saturating_sub(1)],
        nodes[(i + 2).min(nodes.len() - 1)],
    );
    let pos = add(
        lerp(a.0, b.0, smooth(s)),
        mul(lerp(sub(b.0, p.0), sub(a.0, q.0), s), 0.5 * s * (1. - s)),
    );
    (pos, mix(a.1, b.1, smooth(s)))
}

/// Transport the previous section along the centreline. The coarse flutes
/// continue along a limb while finer ridges split at varying heights.
fn limb(b: &mut Batch, r: &mut Rng, nodes: &[Limb], resolution: usize) {
    let sides = resolution;
    let steps = (nodes.len() - 1) * if sides >= 40 { 10 } else { 5 };
    let phase = r.range(0., TAU);
    let mut pts = Vec::with_capacity((steps + 1) * sides);
    let mut normals = Vec::with_capacity((steps + 1) * sides);
    let mut color = Vec::with_capacity((steps + 1) * sides);
    let mut u = NORTH;
    for k in 0..=steps {
        let arc = (nodes.len() - 1) as f32 * k as f32 / steps as f32;
        let (p, radius) = curve(nodes, arc);
        let t = unit(sub(
            curve(nodes, (arc + 0.02).min((nodes.len() - 1) as f32)).0,
            curve(nodes, (arc - 0.02).max(0.)).0,
        ));
        u = unit(sub(u, mul(t, dot(u, t))));
        let v = cross(t, u);
        for j in 0..sides {
            let a = TAU * j as f32 / sides as f32;
            let turn = a + 0.098 * (arc * 1.65 + phase).sin() + 0.055 * arc;
            let (s, c) = turn.sin_cos();
            let out = add(mul(u, c), mul(v, s));
            let scallop =
                (5. * a + 0.43 * arc + phase).sin() * 0.066 + (3. * a + 1.4 * arc).cos() * 0.056;
            let bark = 0.024 * (a * 13. + 0.5 * arc).sin() + 0.045 * noise(a * 4.32, arc * 2.);
            let furrow = (a * 18. + noise(arc, a * 0.63) * 2.1 + phase)
                .sin()
                .max(0.)
                .powi(3);
            let scale = 1. + scallop + bark - 0.061 * furrow + r.range(-0.013, 0.013);
            let y = radius * r.range(-0.028, 0.028);
            pts.push(add(add(p, mul(out, radius * scale)), mul(t, y)));
            let value = (2.65 + 1.32 * noise(8.7 * a + phase, arc * 0.77) + r.range(-0.51, 0.51)
                - 1.73 * furrow
                + scallop * 4.5)
                .clamp(0., 5.99);
            color.push(value as usize);
        }
    }
    for k in 0..=steps {
        for j in 0..sides {
            let circ = sub(
                pts[k * sides + (j + 1) % sides],
                pts[k * sides + (j + sides - 1) % sides],
            );
            let len = sub(
                pts[(k + 1).min(steps) * sides + j],
                pts[k.saturating_sub(1) * sides + j],
            );
            normals.push(unit(cross(circ, len)));
        }
    }
    for k in 0..steps {
        for j in 0..sides {
            let i = k * sides + j;
            let next = k * sides + (j + 1) % sides;
            let ids = [i, next, next + sides, i + sides];
            let idx = color[i];
            let mesh = b.mesh(Mat::Wood, BARK[idx]);
            let [a, c, d, e] = ids.map(|n| vertex(mesh, pts[n], normals[n]));
            mesh.indices.extend([a, c, d, a, d, e]);
            if sides >= 40 && r.unit() < 0.23 {
                // Thin curling scales over the deep grain. Neighbouring lips
                // overlap vertically, leaving real creases in grazing light.
                let outward = normals[i];
                let lo = lerp(pts[i], pts[next], r.range(0.15, 0.52));
                let hi = lerp(pts[i + sides], pts[next + sides], r.range(0.18, 0.76));
                let e = lerp(lo, hi, 0.47);
                let width = mul(sub(pts[next], pts[i]), r.range(0.28, 0.62));
                let ridge = add(e, mul(outward, r.range(0.004, 0.018)));
                let left = sub(e, width);
                let right = add(e, width);
                let col = BARK[(idx + 1).min(6)];
                b.tri(Mat::Wood, col, lo, right, ridge);
                b.tri(Mat::Wood, col, ridge, right, hi);
                b.tri(Mat::Wood, BARK[idx], lo, ridge, left);
                b.tri(Mat::Wood, BARK[idx], left, ridge, hi);
            }
        }
    }
    if sides >= 40 {
        // Narrow raised seams follow individual flutes along the grain. Each
        // lifts at the centre, splays and fades back into the trunk surface.
        let mut scars = Rng(phase.to_bits() ^ 0x7d89_ab1d);
        for j in 0..sides {
            let mut k = 0;
            while k + 3 < steps {
                let count = (scars.range(3., 13.) as usize).min(steps - k);
                let deep = scars.range(0.007, 0.023);
                let offset = scars.range(0.23, 0.68);
                let tint = scars.range(2., 5.95) as usize;
                let mut last = None;
                for l in 0..=count {
                    let i = (k + l) * sides + j;
                    let next = (k + l) * sides + (j + 1) % sides;
                    let normal = unit(add(normals[i], normals[next]));
                    let width = (PI * l as f32 / count as f32).sin().max(0.).sqrt();
                    let f = offset + scars.range(-0.1, 0.1);
                    let left = lerp(pts[i], pts[next], f - width * 0.19 - 0.01);
                    let right = lerp(pts[i], pts[next], f + width * 0.29 + 0.01);
                    let high = add(lerp(left, right, 0.65), mul(normal, 0.002 + width * deep));
                    if let Some((a, c, d)) = last {
                        b.quad(Mat::Wood, BARK[tint], a, c, high, left);
                        b.quad(Mat::Wood, BARK[tint - 2], c, d, right, high);
                    }
                    last = Some((left, high, right));
                }
                k += count + scars.range(1., 4.) as usize;
            }
        }
    }
    let end = nodes[nodes.len() - 1].0;
    for j in 0..sides {
        let a = pts[steps * sides + j];
        let c = pts[steps * sides + (j + 1) % sides];
        b.tri(Mat::Wood, BARK[4], end, a, c);
    }
}

fn root_fan(b: &mut Batch, r: &mut Rng, h: Ground<'_>) {
    for &(x, d, wide) in &[
        (-2.97, 7.11, 0.38),
        (-3.65, 6.42, 0.32),
        (-4.83, 5.86, 0.31),
        (-5.79, 6.36, 0.36),
        (-6.77, 7.21, 0.5),
        (-6.48, 8.86, 0.42),
        (-5.21, 9.43, 0.36),
        (-3.63, 8.86, 0.42),
    ] {
        let root = [-5.24, 0.63, -7.65];
        let end = point(x, d, h);
        let mut path = vec![(root, wide)];
        for j in 1..=6 {
            let t = j as f32 / 6.;
            let mut p = lerp(root, end, t);
            p[0] += r.range(-0.108, 0.108);
            p[2] += r.range(-0.1, 0.1);
            let rise = (1. - t).powf(3.2);
            p[1] = mix(h(p[0], -p[2]) - 0.04, 0.64, rise) + wide * 0.32 * (1. - t);
            path.push((p, wide * (1. - t * 0.93)));
        }
        limb(b, r, &path, 25);
        // A separate seed keeps the old fork and its sun opening unchanged.
        // Fine roots split twice, hug the surveyed soil and end underground.
        let mut fibres = Rng(botany::hash(r.0));
        let out = unit([end[0] - root[0], 0., end[2] - root[2]]);
        let lateral = cross(out, UP);
        for (j, &(start, size)) in path.iter().enumerate().take(6).skip(2) {
            let side = if j % 2 == 0 { 1. } else { -1. };
            let walk = add(
                mul(out, fibres.range(0.39, 0.85)),
                mul(lateral, side * fibres.range(0.22, 0.58)),
            );
            let mut thin = vec![(start, 0.51 * size)];
            for k in 1..=7 {
                let t = k as f32 / 7.;
                let mut at = add(
                    add(start, mul(walk, t)),
                    mul(lateral, fibres.range(-0.066, 0.066)),
                );
                let radius = size * (0.5 - 0.46 * t);
                at[1] = h(at[0], -at[2]) + radius * (1. - t) - 0.115 * t.powi(3);
                thin.push((at, radius));
            }
            let timber = b.mesh(Mat::Wood, BARK[fibres.range(1., 4.9) as usize]);
            botany::bough(timber, &thin, 11, fibres.range(-PI, PI));
            let (p, radius) = thin[3];
            let mut q = add(p, mul(lateral, side * fibres.range(0.12, 0.22)));
            q[1] = h(q[0], -q[2]) + 0.003;
            let mut end = add(q, mul(out, fibres.range(0.17, 0.25)));
            end[1] = h(end[0], -end[2]) - 0.06;
            botany::bough(
                timber,
                &[(p, radius * 0.45), (q, radius * 0.27), (end, 0.003)],
                7,
                j as f32,
            );
        }
    }
}

fn crown(b: &mut Batch, r: &mut Rng) {
    // Primary side shoots are anchored to the spreading limb. Their irregular
    // sprays frame the fork and hang down in distinct, overlapping groups.
    let sprays = &[
        ([-5.65, 3.98, -7.55], [-5.35, 3.30, -7.41], 0.56, 14),
        ([-5.43, 3.70, -7.66], [-5.60, 3.11, -8.16], 0.36, 9),
        ([-5.36, 3.61, -7.65], [-4.73, 3.58, -7.52], 0.42, 10),
        ([-4.13, 3.94, -7.87], [-4.36, 3.32, -8.08], 0.39, 7),
        ([-3.63, 3.56, -7.62], [-3.16, 3.74, -8.12], 0.45, 7),
        ([-2.75, 3.22, -7.59], [-2.65, 3.57, -7.68], 0.32, 7),
        ([-2.69, 3.35, -7.61], [-2.16, 3.02, -7.61], 0.39, 10),
        ([-2.83, 3.17, -7.60], [-2.28, 3.33, -7.81], 0.39, 9),
        ([-3.10, 2.60, -7.62], [-2.74, 2.17, -7.35], 0.41, 12),
        ([-3.10, 2.60, -7.62], [-2.35, 2.12, -7.69], 0.31, 9),
        ([-3.10, 2.60, -7.62], [-3.147, 1.98, -7.57], 0.31, 7),
        ([-2.46, 3.45, -7.58], [-1.85, 3.10, -7.64], 0.34, 7),
        ([-1.76, 3.28, -7.61], [-1.10, 2.69, -7.71], 0.39, 9),
        ([-1.18, 3.37, -7.65], [-0.53, 2.47, -7.58], 0.30, 7),
        ([-1.33, 3.33, -7.61], [-0.84, 3.11, -7.54], 0.34, 9),
        ([-1.03, 3.42, -7.64], [-0.33, 3.51, -7.64], 0.34, 5),
        ([-0.17, 3.58, -7.38], [0.44, 3.24, -7.70], 0.37, 8),
        ([-0.17, 3.58, -7.38], [0.51, 3.66, -7.57], 0.43, 10),
        ([0.35, 3.67, -7.60], [1.13, 3.11, -7.37], 0.39, 11),
        ([0.38, 3.66, -7.59], [0.81, 2.89, -7.59], 0.25, 8),
        ([0.62, 3.89, -7.66], [0.97, 3.58, -7.58], 0.44, 12),
        ([0.62, 3.89, -7.66], [1.34, 3.35, -7.75], 0.31, 8),
        ([-1.76, 3.28, -7.61], [-1.25, 2.52, -7.74], 0.29, 6),
        ([-1.25, 3.33, -7.61], [-0.88, 2.49, -7.88], 0.33, 6),
        ([-0.17, 3.58, -7.38], [0.11, 3.17, -7.59], 0.31, 6),
        // Younger shoots on the upper fork catch the sun at their margins.
        ([-3.87, 3.37, -7.64], [-3.58, 3.21, -7.50], 0.19, 10),
        ([-3.61, 3.76, -7.61], [-3.20, 3.26, -7.75], 0.19, 11),
        ([-2.75, 3.22, -7.59], [-2.97, 3.06, -7.49], 0.14, 8),
        ([-5.16, 3.06, -7.71], [-4.92, 2.88, -7.80], 0.31, 10),
        ([-4.07, 2.93, -7.63], [-4.27, 3.07, -7.36], 0.28, 8),
        ([-2.44, 3.47, -7.58], [-2.27, 2.98, -7.23], 0.43, 12),
        ([-1.76, 3.28, -7.61], [-1.32, 3.09, -7.13], 0.33, 10),
        ([-1.25, 3.33, -7.61], [-1.19, 2.92, -7.51], 0.34, 8),
        ([-0.61, 3.69, -7.72], [-0.33, 3.53, -7.72], 0.33, 12),
        ([0.38, 3.66, -7.59], [0.61, 3.12, -7.73], 0.39, 11),
    ];
    for &(a, p, scale, n) in sprays {
        let mid = add(
            lerp(a, p, 0.52),
            [r.range(-0.1, 0.1), r.range(-0.035, 0.115), 0.11],
        );
        limb(b, r, &[(a, 0.041), (mid, 0.026), (p, 0.012)], 8);
        for i in 0..n {
            let origin = if i % 3 == 0 {
                lerp(mid, p, r.unit())
            } else {
                p
            };
            let (sn, cs) = r.range(-PI, PI).sin_cos();
            let f = scale * r.range(0.49, 1.14);
            let offset = [sn * f, r.range(-0.74, 0.78) * f, cs * f];
            let end = add(origin, offset);
            let elbow = add(
                lerp(origin, end, 0.53),
                [0.025, r.range(-0.093, 0.045), r.range(-0.062, 0.062)],
            );
            stem(b.mesh(Mat::Wood, BARK[2]), origin, elbow, 0.011, 0.0065, 6);
            stem(b.mesh(Mat::Wood, BARK[1]), elbow, end, 0.0065, 0.002, 5);
            flora::sprig(b, r, elbow, end, 0.115, true);
            // Short side buds break the long bare runs on the outer shoots.
            let mut buds = Rng(r.0.rotate_left(15) ^ 0x760a_85b2);
            if buds.unit() < 0.83 {
                let bud = lerp(origin, elbow, 0.62);
                let tip = add(
                    bud,
                    [
                        buds.range(-0.14, 0.15),
                        buds.range(-0.16, 0.12),
                        buds.range(-0.15, 0.15),
                    ],
                );
                stem(b.mesh(Mat::Wood, BARK[2]), bud, tip, 0.0048, 0.0016, 5);
                flora::sprig(b, &mut buds, bud, tip, 0.097, true);
            }
            if i % 2 == 0 {
                let lateral = add(
                    elbow,
                    [
                        r.range(-0.14, 0.12),
                        r.range(-0.13, 0.142),
                        r.range(-0.12, 0.12),
                    ],
                );
                stem(b.mesh(Mat::Wood, BARK[1]), elbow, lateral, 0.005, 0.002, 5);
                flora::sprig(b, r, elbow, lateral, 0.108, true);
            }
        }
    }
}

pub(super) fn veteran(b: &mut Batch, r: &mut Rng, h: Ground<'_>) {
    root_fan(b, r, h);
    limb(
        b,
        r,
        &[
            ([-5.26, h(-5.26, 7.65) - 0.27, -7.65], 0.81),
            ([-5.27, 0.17, -7.65], 0.723),
            ([-5.34, 0.54, -7.55], 0.615),
            ([-5.27, 0.91, -7.53], 0.55),
            ([-5.11, 1.38, -7.59], 0.55),
            ([-4.98, 1.81, -7.68], 0.60),
            ([-4.69, 2.13, -7.66], 0.53),
            ([-4.38, 2.47, -7.61], 0.39),
            ([-4.07, 2.93, -7.63], 0.302),
            ([-3.87, 3.37, -7.64], 0.258),
            ([-3.61, 3.76, -7.61], 0.22),
            ([-3.71, 4.35, -7.75], 0.179),
            ([-3.39, 4.99, -7.85], 0.113),
            ([-3.64, 5.83, -7.93], 0.046),
        ],
        78,
    );
    limb(
        b,
        r,
        &[
            ([-4.99, 1.77, -7.62], 0.416),
            ([-4.52, 2.05, -7.66], 0.358),
            ([-4.04, 2.23, -7.67], 0.284),
            ([-3.62, 2.41, -7.66], 0.238),
            ([-3.19, 2.58, -7.63], 0.209),
            ([-2.97, 2.86, -7.55], 0.188),
            ([-2.75, 3.22, -7.59], 0.162),
            ([-2.44, 3.47, -7.58], 0.129),
            ([-2.11, 3.46, -7.59], 0.104),
            ([-1.76, 3.28, -7.61], 0.076),
            ([-1.25, 3.33, -7.61], 0.069),
            ([-0.61, 3.69, -7.72], 0.038),
            ([-0.14, 4.01, -7.73], 0.017),
        ],
        53,
    );
    limb(
        b,
        r,
        &[
            ([-4.88, 2.03, -7.72], 0.279),
            ([-5.03, 2.54, -7.65], 0.212),
            ([-5.16, 3.06, -7.71], 0.166),
            ([-5.39, 3.68, -7.66], 0.147),
            ([-5.66, 4.02, -7.59], 0.146),
            ([-6.51, 4.59, -7.16], 0.098),
            ([-6.58, 5.77, -6.59], 0.043),
        ],
        33,
    );
    limb(
        b,
        r,
        &[
            ([-2.48, 3.42, -7.58], 0.107),
            ([-1.85, 3.85, -7.47], 0.096),
            ([-1.23, 3.73, -7.44], 0.078),
            ([-0.55, 3.74, -7.32], 0.076),
            ([-0.17, 3.58, -7.38], 0.058),
            ([0.38, 3.66, -7.59], 0.043),
            ([0.62, 3.89, -7.66], 0.031),
            ([1.37, 4.21, -7.80], 0.011),
        ],
        20,
    );
    // Rear scaffolds give the tree volume when walking east past the fork.
    for &(a, p, q, end) in &[
        (
            [-5.17, 1.61, -7.65],
            [-5.77, 2.31, -7.96],
            [-6.36, 2.84, -8.42],
            [-7.4, 3.3, -8.2],
        ),
        (
            [-4.99, 1.68, -7.6],
            [-5.04, 2.21, -6.71],
            [-5.45, 2.67, -6.05],
            [-6.1, 3.9, -5.7],
        ),
        (
            [-4.13, 2.82, -7.63],
            [-4.13, 3.94, -7.87],
            [-4.91, 4.86, -8.82],
            [-5.26, 5.4, -9.6],
        ),
        (
            [-3.54, 4.8, -7.84],
            [-3.5, 5.21, -7.09],
            [-2.65, 5.45, -6.84],
            [-2.13, 6.1, -6.2],
        ),
        (
            [-5.35, 3.6, -7.66],
            [-6.44, 3.92, -7.17],
            [-7.45, 3.67, -6.285],
            [-7.45, 4.23, -5.32],
        ),
    ] {
        limb(b, r, &[(a, 0.19), (p, 0.137), (q, 0.072), (end, 0.018)], 18);
        for j in 0..9 {
            let tip = add(
                end,
                [
                    r.range(-0.84, 0.84),
                    r.range(-0.28, 0.86),
                    r.range(-0.88, 0.84),
                ],
            );
            stem(b.mesh(Mat::Wood, BARK[1]), end, tip, 0.019, 0.003, 7);
            flora::sprig(b, r, lerp(end, tip, 0.5), tip, 0.135, false);
            if j % 2 == 0 {
                let shoots = &mut trees::branch_rng(r, 187);
                for k in 0..12 {
                    let a = k as f32 * 2.39;
                    let len = shoots.range(0.28, 0.73);
                    let end = add(
                        tip,
                        [a.cos() * len, shoots.range(-0.45, 0.65), a.sin() * len],
                    );
                    let mid = add(lerp(tip, end, 0.54), [0., 0.105, 0.]);
                    stem(b.mesh(Mat::Wood, BARK[2]), tip, mid, 0.014, 0.007, 6);
                    stem(b.mesh(Mat::Wood, BARK[2]), mid, end, 0.007, 0.002, 5);
                    flora::sprig(b, shoots, mid, end, 0.146, false);
                    flora::sprig(b, shoots, tip, mid, 0.121, false);
                }
            }
        }
    }
    crown(b, r);
}
