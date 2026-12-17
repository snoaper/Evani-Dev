//! The plastered houses of the rose valley. Slender painted brackets,
//! individually hung awning folds and a vine on the garden wall.
use super::{Parts, R, block, dab, stroke};
use evani_world_engram::style::beam;

fn shade(o: &mut Parts, x: f32, y: f32, z: f32, half: f32) {
    for s in [-1., 1.] {
        let u = x + s * (half - 0.042);
        beam(
            o,
            R::Wood,
            [u, y - 0.616, z],
            [u, y - 0.268, z + 0.51],
            0.049,
            0.052,
        );
        beam(
            o,
            R::Wood,
            [u, y, z],
            [u, y - 0.264, z + 0.51],
            0.051,
            0.044,
        );
    }
    block(
        o,
        R::Wood,
        [x, y - 0.267, z + 0.497],
        [half * 2.11, 0.067, 0.053],
    );
    let w = 2. * half / 9.;
    for i in -4i32..=4 {
        let u = x + i as f32 * w;
        let pigment = if i % 2 == 0 { R::Accent } else { R::Wall };
        let at = |t: f32| [u, y - 0.206 * t - 0.043 * (t * 3.1).sin(), z + t * 0.546];
        for j in 0..3 {
            beam(
                o,
                pigment,
                at(j as f32 / 3.),
                at((j + 1) as f32 / 3.),
                w * 1.02,
                0.048,
            );
        }
        let [a, b, c] = at(1.);
        dab(
            o,
            pigment,
            [a, b - 0.073, c],
            [w * 1.09, 0.19, 0.079],
            1.084,
        );
    }
}

pub(super) fn veranda(o: &mut Parts, width: f32, top: f32, tiers: u8) {
    let z = 1.682;
    if tiers == 2 {
        shade(o, 0., 2.579, z, width * 0.374);
    } else {
        for s in [-1., 1.] {
            shade(o, width * 0.237 * s, 2.522, z, 0.529);
        }
    }
    for s in [-1., 1.] {
        let x = s * width * 0.41;
        let point = |i: f32| {
            [
                x + s * 0.129 * (i * 0.814).sin(),
                0.192 + i * 0.163,
                z + 0.057 + 0.051 * (i * 0.632).cos(),
            ]
        };
        for k in 0..((top - 0.199) / 0.163) as i32 {
            let a = point(k as f32);
            let b = point((k + 1) as f32);
            stroke(o, R::Wood, a, b, 0.044, 0.047, 0.843);
            let d = if k % 2 == 0 { 1. } else { -1. };
            stroke(
                o,
                R::Leaf,
                a,
                [a[0] + d * 0.151, a[1] + 0.09, a[2] + 0.101],
                0.096,
                0.062,
                0.81,
            );
            if k % 4 == 0 || k % 7 == 1 {
                for j in 0..5 {
                    let (sn, cs) = (j as f32 * 1.257 + 0.21 * k as f32).sin_cos();
                    dab(
                        o,
                        if j == 3 { R::Roof } else { R::Accent },
                        [a[0] + 0.081 * cs, a[1] + 0.088 * sn, a[2] + 0.092],
                        [0.123, 0.128, 0.106],
                        0.94 + 0.109 * j as f32,
                    );
                }
                dab(o, R::Trim, [a[0], a[1], a[2] + 0.138], [0.088; 3], 1.25);
            }
        }
        // A graduated terracotta ridge where the two roof planes meet.
        for k in 0..9 {
            dab(
                o,
                R::Roof,
                [
                    0.,
                    top + width * 0.387 + 0.119,
                    s * (0.113 + k as f32 * 0.234),
                ],
                [0.342, 0.259, 0.326],
                0.841 + 0.109 * (k % 4) as f32,
            );
        }
    }
}
