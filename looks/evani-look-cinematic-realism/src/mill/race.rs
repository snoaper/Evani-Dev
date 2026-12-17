//! Stone spillways catch and divide the flow. Gravity sets the trajectory
//! between lips. Intermittent aerated films and free spray share these paths.
use super::*;
use evani_procedural::noise::perlin2;

const STREAM: &[u32] = &[0x395661, 0x45656f, 0x50717b, 0x668488, 0x587479];
const AERATED: &[u32] = &[0x89a6aa, 0x9ab3bb, 0xb4c9cd, 0xb8ccca, 0x77989f];
const MIST: &[u32] = &[0x84a3ac, 0x9fb3b9, 0xc0cfcc, 0x78949b];

#[derive(Clone, Copy)]
struct Fall {
    lip: P,
    impact: P,
    width: f32,
}

const fn drop_to(lip: P, width: f32, impact: P) -> Fall {
    Fall { lip, impact, width }
}

// The three low outlets share a gently sloping rock bed with the upper
// plunge pool. The west branch has its own short reach behind the wheel.
const FALLS: &[Fall] = &[
    drop_to([3.621, 3.456, -13.216], 0.795, [3.317, 1.421, -12.631]),
    drop_to([3.294, 1.427, -12.486], 0.591, [2.764, -2.61, -11.443]),
    drop_to([3.847, 1.403, -12.453], 0.167, [3.688, -2.61, -11.691]),
    drop_to([4.563, 3.448, -13.384], 0.336, [4.327, 0.385, -12.587]),
    drop_to([5.386, 3.439, -13.313], 1.085, [4.968, 0.371, -12.488]),
    drop_to([6.157, 3.438, -13.435], 0.366, [5.481, -2.61, -11.748]),
    drop_to([4.291, 0.383, -12.362], 0.789, [3.923, -2.61, -11.352]),
    drop_to([5.143, 0.357, -12.319], 0.853, [4.818, -2.61, -11.176]),
    drop_to([0.462, -3.015, -9.43], 0.538, [0.022, -4.389, -8.715]),
    drop_to([1.267, -3.031, -9.382], 0.973, [0.778, -8.874, -7.348]),
    drop_to([2.168, -3.016, -9.49], 0.379, [1.887, -5.391, -8.547]),
    drop_to([0.013, -4.385, -8.561], 0.534, [-0.62, -8.874, -7.085]),
    drop_to([1.923, -5.371, -8.442], 0.584, [1.425, -8.874, -7.412]),
    drop_to([-4.921, 5.818, -6.257], 0.486, [-4.53, 1.411, -5.698]),
    drop_to([-5.468, 5.79, -6.226], 0.238, [-5.223, -2.209, -5.018]),
    drop_to([-4.543, 1.401, -5.549], 0.762, [-4.044, -2.209, -4.804]),
    drop_to([-2.584, -2.218, -4.714], 0.631, [-2.228, -8.874, -3.395]),
    drop_to([-3.692, -2.207, -4.772], 0.369, [-3.241, -8.874, -3.073]),
];

impl Fall {
    // u is across the mouth and t is elapsed time divided by time of flight.
    // The width contracts as the water accelerates, then breaks apart.
    fn path(self, u: f32, t: f32) -> P {
        let q = (u - 0.5) * self.width;
        let phase = self.lip[0] * 9.13 + self.lip[1] + q * 8.15;
        let wave = (phase + t * 7.7).sin() + 0.43 * (phase * 2.7 - t * 18.4).sin();
        let swash = t * (1. - t);
        let width = 1. - 1.21 * swash + 0.182 * t * t;
        // Hold the centre of each jet on its receiving shelf at both ends.
        let chop = (3.5 * swash + 0.531 * (5.31 * q).sin().abs()).clamp(0., 1.);
        let [x, y, z] = self.lip;
        let [a, h, c] = self.impact;
        [
            x + (a - x) * t + q * width + 0.124 * wave * swash,
            y + (h - y) * t * t + chop * 0.036 * phase.sin() * (1. - t),
            z + (c - z) * t + chop * (0.058 * wave + 0.037 * (q * 24. - t * 13.).cos()),
        ]
    }
}

fn fall(b: &mut Batch, rng: &mut Rng, f: Fall) {
    let count = (f.width * 4.85).ceil() as usize;
    let seed = rng.0;
    let height = f.lip[1] - f.impact[1];
    let ny = (height * 12.).ceil() as usize;
    // A single irregular film turns the corner of each projecting lip.
    // Its upper end descends into the moving feeder rather than cutting off.
    patch(
        b,
        Mat::Water,
        rng.pick(STREAM),
        [count * 6, 10],
        false,
        |u, v| {
            let p = f.path(u, 0.);
            add(
                p,
                [0.05 * v, 0.068 * (PI * v).sin() - 0.105 * v, -v * 0.526],
            )
        },
    );

    // The gaps open as the film accelerates. Unlike a solid backdrop this
    // leaves through-views of the wet escarpment even from the side path.
    for i in 0..count {
        let u = (i as f32 + 0.5) / count as f32;
        let half = 0.5 / count as f32;
        let separation = rng.range(0.109, 0.455);
        let drift = rng.range(-0.085, 0.106);
        let phase = rng.range(0., TAU);
        let ahead = rng.range(-0.058, 0.083);
        let at = |s: f32, t: f32| {
            let neck =
                (1. - separation * (t * 2.07).min(1.)) * (1. + 0.129 * t * (phase + 17. * t).sin());
            let x = u + s * half * neck;
            let churn = perlin2(phase + s * 0.67, t * 8.1, seed);
            let d = t * (1. - t);
            add(
                f.path(x, t),
                [
                    drift * t * t + 0.052 * t * churn,
                    0.,
                    ahead * t + 0.183 * d * churn + 0.036 * (phase + t * 22. + s * 2.53).sin() * t,
                ],
            )
        };
        let col = rng.pick(STREAM);
        patch(b, Mat::Water, col, [8, ny], false, |u, v| {
            let t = 1.026 * (1. - v);
            at(2. * u - 1., t)
        });
        // Frothy folds peel away from the core in narrow, tapered scallops.
        // Leave sections of dark, fast water between the breaking crests.
        for j in 0..10 {
            let centre = rng.range(-1., 1.);
            let lo = if j < 2 { 0. } else { rng.range(0.084, 0.898) };
            let hi = (lo + rng.range(0.108, 0.473)).min(1.037);
            let width = rng.range(0.044, 0.358);
            let offset = rng.range(0.006, 0.103);
            let jostle = rng.range(-0.069, 0.071);
            let colour = rng.pick(AERATED);
            let steps = ((hi - lo) * ny as f32).ceil() as usize + 3;
            patch(b, Mat::Water, colour, [3, steps], false, |u, v| {
                let t = hi + (lo - hi) * v;
                let arch = (v * PI).sin().max(0.).sqrt();
                let s = centre
                    + width
                        * (2. * u - 1.)
                        * (0.018 + arch)
                        * (1. + 0.346 * (t * 47. + phase).sin());
                add(
                    at(s, t),
                    [arch * jostle, 0.009 * (u - 0.5), 0.008 + arch * offset],
                )
            });
        }
    }

    // Rough surface broken up at the foot of the drop. Fragments radiate
    // from the impact zone and sink at their far ends on the shelf.
    let count = (f.width * 17.) as usize + 4;
    for _ in 0..count {
        let u = rng.range(0.018, 0.982);
        let p = f.path(u, 1.);
        let length = rng.range(0.186, 0.737);
        let (s, c) = rng.range(-1.78, 1.78).sin_cos();
        let side = mul([c, 0., -s], rng.range(0.027, 0.124));
        let flow = mul([s, 0., c], length);
        let peak = rng.range(0.048, 0.243);
        let col = rng.pick(AERATED);
        patch(b, Mat::Water, col, [3, 8], false, |a, v| {
            let t = 1. - v;
            let lift = (PI * t).sin();
            let q = add(
                p,
                add(mul(flow, t), mul(side, (2. * a - 1.) * (0.031 + lift))),
            );
            add(
                q,
                [
                    0.,
                    peak * lift - 0.128 * t + 0.056 * perlin2(q[0] * 13., q[2] * 19., seed),
                    0.,
                ],
            )
        });
    }
}
fn droplet(b: &mut Batch, p: P, scale: P, material: Mat, color: u32) {
    let [rx, h, rz] = scale;
    let up = add(p, [0., h * 0.674, 0.]);
    let low = add(p, [0., -h * 0.326, 0.]);
    let points = [
        add(p, [rx, 0., 0.]),
        add(p, [0., 0., -rz]),
        add(p, [-rx, 0., 0.]),
        add(p, [0., 0., rz]),
    ];
    for i in 0..4 {
        let a = points[i];
        let z = points[(i + 1) % 4];
        b.tri(material, color, a, z, up);
        b.tri(material, color, z, a, low);
    }
}

// The intermediate reach slopes diagonally left from the plunge pool.
// Unequal widths and a wandering crest keep the three mouths independent.
fn channel(b: &mut Batch, rng: &mut Rng, from: P, to: P, widths: [f32; 2]) {
    let seed = rng.0;
    let [a, z] = widths;
    let p = |u: f32, t: f32| {
        let q = (u - 0.5) * (a + (z - a) * t);
        let mut p = lerp(from, to, t);
        let current = perlin2(q * 3.47, t * 6.54, seed);
        p[0] += q + 0.123 * (TAU * t).sin() + 0.049 * current;
        p[1] += 0.048 * current + 0.038 * (q * 11.37 + t * 15.016).cos() - 0.095 * t.powi(17);
        p[2] += 0.119 * perlin2(q * 3.8, t * 3.9, seed);
        p
    };
    patch(b, Mat::Water, 0x405e64, [64, 36], false, |u, v| {
        p(u, 1. - v)
    });
    for _ in 0..(a * 7.7) as usize {
        let lo = rng.range(0.04, 0.77);
        let hi = (lo + rng.range(0.107, 0.347)).min(0.95);
        let width = rng.range(0.013, 0.031);
        let pos = rng.range(0.043, 0.941);
        let c = rng.pick(AERATED);
        patch(b, Mat::Water, c, [3, 10], false, |u, v| {
            let taper = (PI * v).sin();
            let q = p(
                pos + (u - 0.5) * width * (0.03 + taper),
                lo * v + hi * (1. - v),
            );
            add(q, [0., 0.004 + 0.028 * taper, 0.])
        });
    }
}

pub(super) fn water(b: &mut Batch, rng: &mut Rng) {
    // Preserve the existing downstream river bed.
    let seed = rng.0;
    patch(b, Mat::Water, 0x30515a, [86, 74], false, |u, v| {
        let x = -0.16 + 17.761 * (u - 0.5);
        let z = -2.552 + 33.23 * (0.5 - v);
        [
            x,
            -8.874 + 0.067 * perlin2(x * 3.193, z * 2.319, seed) + 0.033 * (3. * x - 4. * z).sin(),
            z,
        ]
    });
    for (from, to, widths) in [
        (
            [-5.478, 5.862, -8.329],
            [-5.171, 5.786, -6.196],
            [1.739, 1.153],
        ),
        ([4.89, 3.519, -16.58], [4.726, 3.429, -13.251], [3.25, 3.55]),
        (
            [3.983, -2.523, -12.171],
            [1.257, -3.021, -9.364],
            [3.91, 2.433],
        ),
        (
            [-4.82, -2.17, -6.322],
            [-3.223, -2.209, -4.697],
            [2.133, 2.178],
        ),
    ] {
        channel(b, rng, from, to, widths);
    }
    for &f in FALLS {
        fall(b, rng, f);
    }
}

/// The source and receiver positions are shared with the river mesh. The live
/// look animates four independently phased groups of airborne water.
pub fn spray(b: &mut Batch, seed: u32) {
    let mut rng = Rng(seed ^ 0x93d2_622c);
    for &sheet in FALLS {
        let d = sheet.lip[1] - sheet.impact[1];
        for i in 0..(sheet.width * 131. + 36.) as usize {
            let t = rng.unit();
            let u = rng.range(-0.088, 1.083);
            let tint = rng.pick(MIST);
            if i % 4 == 0 {
                let p = sheet.path(u, t);
                let centre = add(
                    p,
                    [
                        rng.range(-0.184, 0.182),
                        rng.range(-0.02, 0.04),
                        rng.range(0.084, 0.248),
                    ],
                );
                let r = rng.range(0.003, 0.014);
                droplet(b, centre, [r, r * (1.9 + 3.46 * t), r], Mat::Sky, tint);
            } else {
                let p = sheet.path(u, 1.);
                let energy = rng.range(0.039, 0.219) * d.min(4.01);
                let (s, c) = rng.range(-2.307, 2.307).sin_cos();
                let centre = add(
                    p,
                    [
                        s * energy * t * 1.6,
                        4. * energy * t * (1. - t),
                        (0.331 + c) * energy * t,
                    ],
                );
                let r = rng.range(0.003, 0.018);
                droplet(
                    b,
                    centre,
                    [r, r * rng.range(1.121, 2.79), r],
                    Mat::Sky,
                    tint,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streams_accelerate_into_their_receivers() {
        for &f in FALLS {
            let at = |t| f.path(0.5, t);
            let [a, m, z] = [at(0.), at(0.5), at(1.)];
            assert!(length(sub(a, f.lip)) < 0.126);
            assert!(length(sub(z, f.impact)) < 0.106);
            assert!(a[1] > m[1] && m[1] - z[1] > 2. * (a[1] - m[1]));
        }
        for (inlet, outlet) in [(0, 1), (3, 6), (4, 7), (8, 11), (10, 12), (13, 15)] {
            let p = FALLS[inlet].impact;
            let q = FALLS[outlet].lip;
            assert!(length(sub(p, q)) < 0.28);
            assert!(q[2] > p[2]);
        }
    }

    #[test]
    fn cascade_stays_behind_the_crossing() {
        let mut b = Batch::new();
        water(&mut b, &mut Rng(417));
        spray(&mut b, 491);
        let mut lib = MeshLibrary::default();
        for part in b.install(&mut lib).unwrap() {
            let mesh = lib.get(part.mesh).unwrap();
            assert!(
                mesh.indices
                    .iter()
                    .all(|i| (*i as usize) < mesh.vertices.len())
            );
            for &[x, y, z, a, h, c] in &mesh.vertices {
                assert!(x.is_finite() && y.is_finite() && z.is_finite());
                assert!((a.hypot(h).hypot(c) - 1.).abs() < 0.001);
                assert!(y < -8.7 || z < -2.);
            }
        }
    }
}
