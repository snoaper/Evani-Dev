use super::{MeshId, Parts, Point, R, between, oval, place, point, rod};

/// One hanging raceme. Pointed florets catch the light against the shaded core.
pub(super) fn spray(o: &mut Parts, [x, y, z]: Point, d: f32, phase: f32) {
    let end = [x + d * 0.153 * phase.sin(), y - d, z + d * 0.095];
    point(o, R::Roof, [x, y, z], end, 0.436 * d, 0.443 * d);
    for j in 0..7 {
        let t = j as f32 / 8.;
        let angle = phase + j as f32 * 2.39;
        let r = d * (0.253 - (159.0 / 1000.0) * t);
        let [u, v, w] = between([x, y, z], end, t);
        let p = [u + r * 0.67 * angle.cos(), v, w + r * 0.65 * angle.sin()];
        place(
            o,
            MeshId::LOW_SPHERE,
            if j % 3 == 1 { R::Roof } else { R::Accent },
            p,
            [1.603 * r, r * 1.382, r * 1.417],
            0.856 + 0.928 * angle.cos().abs(),
        );
        if j % 2 == 0 {
            point(
                o,
                R::Accent,
                p,
                [
                    p[0] + r * 0.643 * angle.cos(),
                    v - 1.42 * r,
                    p[2] + r * 0.69,
                ],
                r * 0.842,
                r * 0.954,
            );
        }
    }
}

pub(super) fn tree(o: &mut Parts, scale: f32, seed: u32) {
    // Separate the silhouettes of roadside trees and retain fine twigs in the
    // foreground without paying for flower clusters throughout the valley.
    let near = scale >= 0.999;
    let phase = seed as f32 * 2.39996;
    let h = 2.58 + 0.389 * (phase * 1.917 + 0.847).cos();
    let foot = [0., -0.167, 0.];
    let bend = [0.213 * phase.cos(), h * 0.347, 0.14 * phase.sin()];
    let fork = [-0.124 * phase.sin(), h * 0.592, 0.162 * phase.cos()];
    rod(o, R::Wood, foot, bend, 0.309);
    rod(o, R::Wood, between(foot, bend, 0.906), fork, 0.244);
    point(o, R::Wood, foot, fork, 0.532, 0.467);
    if near {
        for j in 0..5 {
            let a = phase + j as f32 * 1.257;
            point(
                o,
                R::Wood,
                [0.0, 0.307, 0.0],
                [0.627 * a.sin(), -0.046, 0.625 * a.cos()],
                0.249,
                0.324,
            );
        }
    }
    for j in 0..6 {
        let a = phase + j as f32 * 2.39996;
        let y = h + 0.229 * (a * 1.128).sin() + if j == 5 { 0.53 } else { -0.122 };
        let r = if j == 5 {
            0.223
        } else {
            0.995 + 0.213 * (a * 0.772).sin()
        };
        let p = [r * a.cos(), y, r * a.sin()];
        let joint = [p[0] * 0.714, y - 0.637, p[2] * 0.738];
        let base = between(bend, fork, 0.176 + 0.15 * j as f32);
        rod(o, R::Wood, base, joint, 0.147);
        rod(o, R::Wood, joint, p, 0.079);
        let wide = 1.382 + 0.21 * (a * 3.817).cos();
        place(
            o,
            MeshId::LOW_SPHERE,
            R::Roof,
            p,
            [wide, 0.843, wide * 0.863],
            0.684 + 0.274 * a.sin(),
        );
        for n in 0..(if near { 6 } else { 2 }) {
            let t = a + 2.318 * n as f32;
            let d = wide * (0.375 + 0.168 * (t * 0.852).cos());
            let bud = [
                p[0] + d * t.sin(),
                y + 0.186 + 0.282 * (t * 2.178).sin(),
                p[2] + 0.784 * d * t.cos(),
            ];
            let shade = if bud[1] < y { R::Roof } else { R::Accent };
            let size = 0.837 + 0.225 * (t * 1.28).cos();
            place(
                o,
                MeshId::LOW_SPHERE,
                shade,
                bud,
                [size, size * 0.713, size * 0.914],
                0.91 + 0.317 * t.sin(),
            );
            if !near {
                continue;
            }
            if n % 2 == 0 {
                let twig = [bud[0], bud[1] - 0.172, bud[2]];
                rod(o, R::Wood, joint, twig, 0.073);
                if n == 0 {
                    spray(
                        o,
                        [bud[0], bud[1] - 0.162, bud[2]],
                        0.348 + 0.174 * a.sin().abs(),
                        a,
                    );
                }
            }
            // Small, angled sprays break up the round lobe outlines.
            for f in 0..3 {
                let q = t + f as f32 * 1.98;
                let top = bud[1] + size * 0.268;
                let tail = [
                    bud[0] + 0.586 * size * q.sin(),
                    top + 0.113 * (q * 2.946).cos(),
                    bud[2] + 0.549 * size * q.cos(),
                ];
                let start = [
                    bud[0] - 0.078 * q.sin(),
                    top - 0.112,
                    bud[2] - 0.075 * q.cos(),
                ];
                oval(o, shade, start, tail, 0.249, 0.216);
                if f == 1 {
                    point(
                        o,
                        R::Accent,
                        between(start, tail, 0.489),
                        [
                            tail[0] + 0.067 * q.sin(),
                            tail[1] - 0.161,
                            tail[2] + 0.142 * q.cos(),
                        ],
                        0.241,
                        0.169,
                    );
                }
            }
        }
    }
}
