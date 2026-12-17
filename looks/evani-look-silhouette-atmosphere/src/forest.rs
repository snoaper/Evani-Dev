//! A continuous verge following the race line, with a bank along the inside
//! of the bend. The tree library uses whole branching structures, including
//! bent, lobed leaves. There are no camera-facing canopy planes.
use super::{Parts, R, surface_mesh::*};
use evani_render::{
    math::quat_axis_angle,
    mesh::{Mesh, MeshLibrary},
};
use evani_world_engram::contour::{rounded_box, sweep};
use std::f32::consts::{PI, TAU};
type Track<'a> = &'a [[f32; 4]];

struct Growth(u32);
impl Growth {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.
    }
    fn signed(&mut self) -> f32 {
        2. * self.next() - 1.
    }
}
fn reach(a: f32, r: f32, y: f32) -> P {
    [a.cos() * r, y, a.sin() * r]
}
fn limb(wood: &mut Mesh, path: &[(P, f32)], sides: usize) {
    merge(wood, sweep(path, sides), [0.; 3]);
}

fn oak_leaf(m: &mut Mesh, stem: P, angle: f32, pitch: f32, length: f32, roll: f32) {
    let axis = reach(angle, pitch.cos(), pitch.sin());
    let sideways = reach(angle + PI * 0.5, 1., 0.);
    let across = add(
        mul(sideways, roll.cos()),
        mul(cross(axis, sideways), roll.sin()),
    );
    let up = cross(across, axis);
    // Paired lobes, narrowed at the petiole, with a cupped central vein.
    const OUTLINE: [f32; 17] = [
        0.009, 0.053, 0.138, 0.094, 0.185, 0.126, 0.238, 0.163, 0.261, 0.181, 0.235, 0.154, 0.193,
        0.103, 0.119, 0.076, 0.008,
    ];
    let first = m.indices.len();
    patch(m, 16, 2, false, |t, u| {
        let side = u * 2. - 1.;
        let width = OUTLINE[(t * 16.).round() as usize];
        let curve = add(mul(axis, t), mul(across, side * width + 0.041 * t * t));
        add(
            stem,
            mul(
                add(
                    curve,
                    mul(
                        up,
                        0.095 * (PI * t).sin() - 0.18 * t * t + 0.26 * side * side * width,
                    ),
                ),
                length,
            ),
        )
    });
    let last = m.indices.len();
    for i in (first..last).step_by(3) {
        m.indices
            .extend_from_slice(&[m.indices[i], m.indices[i + 2], m.indices[i + 1]]);
    }
}

fn oak(seed: u32) -> (Mesh, Mesh) {
    let (mut wood, mut foliage) = (Mesh::default(), Mesh::default());
    let mut random = Growth(seed);
    let tilt = 0.32 + 0.29 * random.next();
    let trunk = |y: f32| {
        [
            tilt * y * 0.31 + 0.087 * (y * 2.).sin(),
            y,
            0.136 * (y * 1.41).sin(),
        ]
    };
    limb(
        &mut wood,
        &[
            (trunk(-0.32), 0.419),
            (trunk(0.05), 0.343),
            (trunk(0.71), 0.262),
            (trunk(1.58), 0.238),
            (trunk(2.16), 0.177),
            (trunk(2.95), 0.12),
            (trunk(3.71), 0.063),
            (trunk(4.29), 0.014),
        ],
        24,
    );
    for k in 0..8 {
        let a = k as f32 * 2.4;
        limb(
            &mut wood,
            &[
                (trunk(0.63), 0.135),
                (reach(a, 0.298, 0.128), 0.116),
                (reach(a, 0.61, 0.038), 0.064),
                (reach(a, 0.99, -0.119), 0.017),
            ],
            12,
        );
    }
    for i in 0..11 {
        let f = i as f32 / 10.;
        let a = 2.4 * i as f32 + 0.35 * random.signed();
        let base = trunk(1.42 + 2.31 * f);
        let radius = 0.64 + 1.36 * (1. - f).sqrt() + 0.31 * random.next();
        let rise = 0.59 + 0.51 * random.next() + 0.19 * f;
        let elbow = add(
            base,
            reach(
                a + 0.32 * random.signed(),
                radius * 0.38,
                0.41 + rise * 0.17,
            ),
        );
        let crook = add(base, reach(a - 0.19, radius * 0.73, rise * 0.71));
        let tip = add(base, reach(a, radius, rise));
        let girth = 0.132 - 0.062 * f;
        limb(
            &mut wood,
            &[
                (base, girth),
                (elbow, 0.81 * girth),
                (crook, 0.52 * girth),
                (tip, 0.036),
            ],
            16,
        );
        for j in 0..5 {
            let sign = if j % 2 == 0 { 1. } else { -1. };
            let from = match j {
                0 => elbow,
                1 => crook,
                2 => mix(crook, tip, 0.45),
                _ => tip,
            };
            let b = a + sign * (0.39 + 0.95 * random.next()) - 0.18;
            let bent = add(from, reach(b - 0.28, 0.31, 0.16 + 0.15 * random.signed()));
            let end = add(
                from,
                reach(
                    b,
                    0.54 + 0.38 * random.next(),
                    0.145 + 0.46 * random.signed() + 0.18 * f,
                ),
            );
            limb(&mut wood, &[(from, 0.036), (bent, 0.025), (end, 0.009)], 10);
            for k in 0..5 {
                let origin = if k == 0 { bent } else { end };
                let c = b + 2.4 * k as f32 + 0.28 * random.signed();
                let bud = add(
                    origin,
                    reach(c, 0.265 + 0.194 * random.next(), 0.25 * random.signed()),
                );
                let split = add(mix(origin, bud, 0.49), [0., 0.062, 0.]);
                limb(
                    &mut wood,
                    &[(origin, 0.011), (split, 0.008), (bud, 0.004)],
                    7,
                );
                for l in 0..3 {
                    let d = c + (l as f32 - 1.) * 1.16 + 0.26 * random.signed();
                    let stem = if l == 0 { split } else { bud };
                    let shoot = add(
                        stem,
                        reach(d, 0.146 + 0.126 * random.next(), 0.182 * random.signed()),
                    );
                    limb(&mut wood, &[(stem, 0.004), (shoot, 0.0018)], 6);
                    for n in 0..6 {
                        let t = 0.135 + 0.171 * n as f32;
                        let angle =
                            d + if n % 2 == 0 { 1.19 } else { -1.19 } + 0.57 * random.signed();
                        oak_leaf(
                            &mut foliage,
                            mix(stem, shoot, t),
                            angle,
                            0.64 * random.signed(),
                            0.168 + 0.135 * random.next(),
                            1.42 * random.signed(),
                        );
                    }
                }
            }
        }
    }
    (wood, foliage)
}

fn clearance(samples: Track<'_>, x: f32, z: f32) -> f32 {
    samples
        .iter()
        .map(|p| (x - p[0]).powi(2) + (z - p[1]).powi(2))
        .fold(f32::INFINITY, f32::min)
        .sqrt()
}
fn ease(t: f32) -> f32 {
    let k = t.clamp(0., 1.);
    k * k * (3. - 2. * k)
}
fn bank(samples: Track<'_>, x: f32, z: f32) -> f32 {
    let d = clearance(samples, x, z);
    let broad = (-((x - 30.5) / 7.6).powi(2) - ((z + 7.6) / 13.).powi(2)).exp();
    let fold = 0.27 * (x * 0.72 + z * 0.44).sin()
        + 0.095 * (z * 1.53 - x * 1.16).sin()
        + 0.039 * (x * 4.01 + z * 2.57).sin();
    let crown = (3.47 * broad + 0.18 + fold).max(0.08);
    // Let the eastern cut run out onto level asphalt. Leave the infield
    // ridge intact, including its mature oaks behind the inner rail.
    let verge = 1. - ease((x - 39.) / 2.) * ease((6. - z.abs()) / 2.);
    -0.084
        + ease((d - 2.87) / 3.62)
            * verge
            * crown
            * ease((x - 10.) / 6.)
            * ease((46. - x) / 5.)
            * ease((z + 25.) / 4.)
            * ease((20. - z) / 5.)
}

fn track_point(samples: Track<'_>, t: f32, d: f32, y: f32) -> P {
    let n = samples.len();
    let a = t * n as f32;
    let i = a.floor() as usize;
    let at = |j: usize| {
        let [x, z, dx, dz] = samples[j];
        [x + d * dz, y, z - d * dx]
    };
    // Interpolate the offset curve itself to keep the rolled beam smooth
    // through tight corners, including the seam at the start of the loop.
    let p = at((i + n - 1) % n);
    let q = at(i % n);
    let r = at((i + 1) % n);
    let s = at((i + 2) % n);
    let k = a.fract();
    std::array::from_fn(|j| {
        q[j] + 0.5
            * k
            * (r[j] - p[j]
                + k * (2. * p[j] - 5. * q[j] + 4. * r[j] - s[j]
                    + k * (3. * (q[j] - r[j]) + s[j] - p[j])))
    })
}

fn roadside(
    samples: Track<'_>,
    contacts: &mut Vec<evani_world_engram::style::Contact>,
) -> Vec<(Mesh, R, f32)> {
    let (mut rail, mut stripe, mut earth, mut grass) = (
        Mesh::default(),
        Mesh::default(),
        Mesh::default(),
        Mesh::default(),
    );
    let steps = samples.len() * 4;
    for side in [-1., 1.] {
        patch(&mut stripe, steps, 1, false, |u, v| {
            track_point(samples, u, 2.638 * side + (v - 0.5) * 0.064, 0.086)
        });
    }
    let edge: Vec<_> = (0..=steps)
        .map(|i| track_point(samples, i as f32 / steps as f32, -2.998, 0.421))
        .collect();
    let runs = evani_world_engram::style::guard_runs(&edge);
    for range in &runs {
        for pair in edge[range.clone()].windows(2) {
            contacts.push(evani_world_engram::style::Contact::Rail(
                pair[0], pair[1], 0.081,
            ));
        }
    }
    for (d, y, w, h) in [
        (-2.998, 0.421, 0.051, 0.081),
        (-2.947, 0.472, 0.014, 0.013),
        (-2.947, 0.371, 0.014, 0.013),
    ] {
        for range in &runs {
            let len = range.len() - 1;
            patch(&mut rail, len, 32, false, |u, v| {
                let t = (range.start as f32 + u * len as f32) / steps as f32;
                let (s, c) = (TAU * v).sin_cos();
                let convex = |a: f32| a.signum() * a.abs().powf(0.39);
                track_point(samples, t, d + w * convex(c), y - h * convex(s))
            });
        }
    }
    patch(&mut earth, 238, 294, true, |u, v| {
        let x = 10. + 36. * u;
        let z = -25. + 45. * v;
        [x, bank(samples, x, z), z]
    });
    let mut rng = Growth((samples.len() as u32).wrapping_mul(7321));
    for _ in 0..2160 {
        let side = if rng.next() < 0.67 { 1. } else { -1. };
        let [x, _, z] = track_point(
            samples,
            rng.next(),
            (0.36 + rng.next() * 2.49 + 2.76) * side,
            0.,
        );
        if clearance(samples, x, z) < 3.05 || evani_world_engram::style::sunbend_outlet(x, z, 0.7) {
            continue;
        }
        let base = [x, bank(samples, x, z).max(0.) - 0.051, z];
        for i in 0..12 {
            let a = i as f32 * 2.4;
            let stem = add(base, reach(a, 0.097 * rng.next(), 0.));
            let h = 0.122 + 0.21 * rng.next();
            let lean = 0.14 + 0.74 * rng.next();
            let spread = reach(a + PI * 0.5, 0.011 + 0.013 * rng.next(), 0.);
            let first = grass.indices.len();
            patch(&mut grass, 1, 4, false, |u, v| {
                let spine = add(stem, reach(a, h * lean * v * v, h * v));
                add(spine, mul(spread, (u - 0.5) * (1.02 - v)))
            });
            for k in (first..grass.indices.len()).step_by(3) {
                grass.indices.extend_from_slice(&[
                    grass.indices[k],
                    grass.indices[k + 2],
                    grass.indices[k + 1],
                ]);
            }
        }
    }
    vec![
        (rail, R::Wood, 1.08),
        (stripe, R::Trim, 2.36),
        (earth, R::Ground, 1.04),
        (grass, R::Leaf, 0.71),
    ]
}

pub fn build(
    o: &mut Parts,
    lib: &mut MeshLibrary,
    samples: Track<'_>,
    height: &dyn Fn(f32, f32) -> f32,
    contacts: &mut Vec<evani_world_engram::style::Contact>,
) -> bool {
    if samples.len() < 4 {
        return false;
    }
    let mut groups = roadside(samples, contacts);
    groups.push((rounded_box([0.104, 0.616, 0.111], 0.012, 5), R::Wood, 0.89));
    groups.push((rounded_box([0.124, 0.045, 0.128], 0.012, 5), R::Ink, 1.52));
    let prototype_count = groups.len();
    for i in 0..3 {
        let (wood, foliage) = oak((samples.len() as u32)
            .wrapping_mul(15731)
            .wrapping_add(i * 701));
        groups.push((wood, R::Wood, 0.93));
        groups.push((foliage, R::Leaf, 0.89));
    }
    let base = o.len();
    if !submit(o, lib, groups) {
        return false;
    }
    let parts = o.split_off(base + 4);
    let posts = (samples.len() / 4).max(4);
    for i in 0..posts {
        let t = i as f32 / posts as f32;
        let [dx, _, dz] = add(
            track_point(samples, t + 0.0001, -3., 0.),
            mul(track_point(samples, t, -3., 0.), -1.),
        );
        let center = track_point(samples, t, -3.071, 0.26);
        if evani_world_engram::style::road_access(center) {
            continue;
        }
        contacts.push(evani_world_engram::style::Contact::Block(
            center,
            [0.104, 0.616, 0.111],
        ));
        for (index, y) in [(0, 0.26), (1, 0.571)] {
            let mut post = parts[index];
            post.position = track_point(samples, t, -3.071, y);
            post.rotation = quat_axis_angle([0., 1., 0.], dx.atan2(dz));
            o.push(post);
        }
    }

    // Mature oaks climb the interior ridge. The outside has gaps so the
    // horizon remains visible between the low boughs and the guardrail.
    let trees = [
        [29.88, -15.23, 1.24, 2.78],
        [29.46, -10.65, 1.06, 2.46],
        [28.85, -5.85, 0.89, 2.81],
        [27.49, -1.64, 0.77, 4.09],
        [27.68, 2.77, 0.63, 1.56],
        [30.96, 2.94, 0.87, 2.01],
        [19.63, -15.87, 1.36, -0.49],
        [18.79, -8.44, 1.08, -0.29],
        [16.48, -4.7, 1.1, 0.13],
        [12.72, 0.17, 0.89, 1.22],
        [34.18, -8.21, 1.04, -0.76],
        [32.87, -3.22, 0.93, -1.66],
        [23.49, 7.77, 0.85, 1.54],
        [26.85, 9.37, 0.78, 3.54],
        [12.26, 9.9, 0.94, 0.13],
        [16.4, 16.79, 1.02, 2.15],
        [23.51, 19.89, 0.81, 4.01],
        [31.45, 19.35, 1.16, 4.16],
        [38.89, 14.1, 0.98, 1.37],
        [43.51, 6.52, 1.05, 3.12],
        [43.95, -3.11, 1.19, 3.04],
        [42.64, -11.16, 0.83, 4.39],
        [38.92, -16.71, 0.89, 2.49],
        [35.55, -21.03, 0.86, 1.87],
    ];
    for (i, [x, z, scale, yaw]) in trees.into_iter().enumerate() {
        if clearance(samples, x, z) < 3.15 + 0.36 * scale
            || evani_world_engram::style::sunbend_outlet(x, z, 1.7)
        {
            continue;
        }
        let y = height(x, z).max(bank(samples, x, z)) - 0.049;
        if x > 42. {
            contacts.push(evani_world_engram::style::Contact::Trunk(
                [x, y, z],
                0.261 * scale,
                3.4 * scale,
            ));
        }
        let index = prototype_count - 4 + (i % 3) * 2;
        for mut tree in parts[index..index + 2].iter().copied() {
            tree.position = [x, y, z];
            tree.rotation = quat_axis_angle([0., 1., 0.], yaw);
            tree.scale = [scale; 3];
            o.push(tree);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shoulder_starts_outside_corridor_and_curve_closes() {
        let track = [
            [23., -9., 0., 1.],
            [23., -6., 0., 1.],
            [28., -6., 0., -1.],
            [28., -9., 0., -1.],
        ];
        assert!(bank(&track, 25.76, -9.) < 0.);
        for d in [-3., 2.636] {
            assert_eq!(
                track_point(&track, 0., d, 0.1),
                track_point(&track, 1., d, 0.1)
            );
        }
    }
}
