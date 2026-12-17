//! A short-wheelbase roadster. All dimensions are local to the moving chassis.
use super::{LENS, Parts, R, orb, surface_mesh::*};
use evani_render::mesh::{Mesh, MeshLibrary};
use evani_world_engram::contour::{lathe, rounded_box, sweep};
use std::f32::consts::{PI, TAU};

fn tube(m: &mut Mesh, path: &[(P, f32)]) {
    merge(m, sweep(path, 20), [0.; 3])
}
fn pad(m: &mut Mesh, p: P, dims: P, r: f32) {
    merge(m, rounded_box(dims, r, 8), p)
}

// A sleeve turned either about the axle or about a rear-facing light.
fn sleeve(m: &mut Mesh, p: P, profile: &[[f32; 2]], side: f32) {
    let mut part = lathe(profile, 72);
    for v in &mut part.vertices {
        for a in v.as_chunks_mut::<3>().0 {
            let (x, y, z) = (a[0], a[1], a[2]);
            if side == 0. {
                a.copy_from_slice(&[x, z, -y]);
            } else {
                a.copy_from_slice(&[side * y, -side * x, z]);
            }
        }
    }
    merge(m, part, p);
}

fn wheel(rubber: &mut Mesh, metal: &mut Mesh, inner: &mut Mesh, side: f32, z: f32) {
    let p = [0.589 * side, 0.283, z];
    let mut profile = vec![
        [0.189, -0.093],
        [0.209, -0.111],
        [0.245, -0.113],
        [0.267, -0.105],
        [0.278, -0.092],
        [0.283, -0.081],
    ];
    for offset in [-0.054, -0.018, 0.018, 0.054] {
        profile.extend([
            [0.283, offset - 0.005],
            [0.277, offset - 0.002],
            [0.277, offset + 0.002],
            [0.283, offset + 0.005],
        ]);
    }
    profile.extend([
        [0.283, 0.081],
        [0.278, 0.092],
        [0.267, 0.105],
        [0.245, 0.113],
        [0.221, 0.114],
        [0.213, 0.117],
        [0.209, 0.116],
        [0.189, 0.093],
        [0.189, -0.093],
    ]);
    sleeve(rubber, p, &profile, side);
    sleeve(
        metal,
        p,
        &[
            [0.16, -0.09],
            [0.196, -0.09],
            [0.198, 0.098],
            [0.195, 0.106],
            [0.18, 0.107],
            [0.177, 0.098],
            [0.174, 0.082],
            [0.171, -0.08],
        ],
        side,
    );
    sleeve(
        inner,
        p,
        &[
            [0.015, 0.026],
            [0.161, 0.026],
            [0.16, 0.045],
            [0.132, 0.047],
            [0.048, 0.047],
            [0.044, 0.086],
            [0.001, 0.086],
        ],
        side,
    );
    sleeve(
        metal,
        p,
        &[
            [0.028, 0.053],
            [0.051, 0.065],
            [0.05, 0.092],
            [0.034, 0.1],
            [0.002, 0.1],
        ],
        side,
    );
    for i in 0..7 {
        let a = i as f32 * TAU / 7.;
        for branch in [-1., 1.] {
            let at = |d: f32, r: f32, sweep: f32| {
                let (s, c) = (a + branch * sweep).sin_cos();
                add(p, [side * d, r * c, r * s])
            };
            tube(
                metal,
                &[
                    (at(0.08, 0.034, 0.), 0.011),
                    (at(0.081, 0.09, 0.028), 0.009),
                    (at(0.096, 0.151, 0.133), 0.006),
                    (at(0.092, 0.183, 0.173), 0.007),
                ],
            );
        }
        let bolt = add(p, [side * 0.1, 0.032 * a.cos(), 0.032 * a.sin()]);
        sleeve(
            inner,
            bolt,
            &[[0.005, 0.], [0.006, 0.002], [0.005, 0.007], [0.001, 0.007]],
            side,
        );
    }
}

fn shell(body: &mut Mesh, seal: &mut Mesh) {
    // Smooth superelliptic tub, rolling haunches and integral wheel cutouts.
    // The arch is a real opening all the way through the outer quarter.
    let g = |z: f32, c: f32, w: f32| (-((z - c) / w).powi(2)).exp();
    let top = |z: f32| 0.65 + 0.065 * g(z, -0.35, 0.67) - 0.19 * g(z, 1.66, 0.47);
    let extent = |z: f32| {
        0.604 + 0.076 * g(z, -0.56, 0.39) + 0.062 * g(z, 1., 0.43) - 0.066 * g(z, 1.56, 0.18)
    };
    let panel = |u: f32, t: f32| {
        let z = -0.955 + 2.488 * t;
        let y = top(z) - 0.032 * u.powi(2) - 0.08 * u.powi(12)
            + (0.083 * g(z, -0.58, 0.44) + 0.116 * g(z, 0.98, 0.44)) * g(u.abs(), 0.824, 0.2);
        [u * extent(z), y, z + 0.111 * u.powi(4) * (1. - 2. * t)]
    };
    patch(body, 96, 192, true, |u, t| panel(2. * u - 1., t));
    let sill = |z: f32| {
        let d = (z + 0.543).abs().min((z - 0.979).abs());
        let arch = 0.283 + (0.307 * 0.307 - d * d).max(0.).sqrt();
        0.16 + (arch - 0.16) * (1. - ((d - 0.306) / 0.035).clamp(0., 1.))
    };
    let flank = |v: f32| 0.021 * (v * PI).sin() + 0.017 * v;
    for s in [-1., 1.] {
        let edge = |t: f32, v: f32| {
            let [x, y, z] = panel(s, t);
            let base = sill(z);
            [x + s * flank(v), y + (base - y) * v, z]
        };
        patch(body, 192, 32, s < 0., edge);
        patch(seal, 192, 4, s < 0., |t, v| {
            let [x, y, z] = edge(t, 1.);
            [x - s * 0.25 * v, y - 0.012 * v, z]
        });
        // Deep side sills taper into the leading edges of both fenders.
        tube(
            body,
            &[
                ([s * 0.605, 0.183, -0.22], 0.049),
                ([s * 0.619, 0.145, 0.16], 0.042),
                ([s * 0.628, 0.153, 0.61], 0.04),
            ],
        );
        for z in [-0.543, 0.979] {
            let path: Vec<_> = (0..=26)
                .map(|k| {
                    let a = PI * k as f32 / 26.;
                    let w = extent(z + 0.311 * a.cos()) + 0.019;
                    ([s * w, 0.283 + 0.312 * a.sin(), z + 0.312 * a.cos()], 0.011)
                })
                .collect();
            tube(body, &path);
        }
        tube(
            seal,
            &[
                ([s * 0.475, 0.681, -0.275], 0.004),
                ([s * 0.605, 0.61, -0.204], 0.004),
                ([s * 0.634, 0.309, -0.141], 0.004),
                ([s * 0.628, 0.202, -0.027], 0.004),
                ([s * 0.63, 0.199, 0.531], 0.004),
                ([s * 0.646, 0.56, 0.67], 0.004),
            ],
        );
        pad(
            seal,
            [s * 0.635, 0.547, -0.075],
            [0.017, 0.023, 0.121],
            0.008,
        );
    }
    for t in [0., 1.] {
        patch(body, 96, 32, t > 0., |u, v| {
            let lateral = 2. * u - 1.;
            let [x, y, z] = panel(lateral, t);
            // Roll the bumper back into the flanks, sharing every seam
            // vertex with the corresponding front or rear quarter panel.
            let corner = lateral.powi(8);
            let inset = (1. - corner) * v.powi(3);
            let base = 0.17 + corner * (sill(panel(1., t)[2]) - 0.17);
            [
                x * (1. - 0.102 * inset) + lateral * corner * flank(v),
                y + (base - y) * v,
                z + (2. * t - 1.) * (1. - corner) * (0.018 * (PI * v).sin() - 0.067 * v.powi(4)),
            ]
        });
    }
    pad(seal, [0., 0.252, 0.264], [0.936, 0.278, 2.185], 0.069);
    pad(seal, [0., 0.162, -0.879], [1.128, 0.074, 0.174], 0.029);
    for i in -4..=4 {
        pad(
            seal,
            [i as f32 * 0.089, 0.152, -0.911],
            [0.013, 0.105, 0.15],
            0.006,
        );
    }
    for i in 0..6 {
        let y = 0.33 + i as f32 * 0.023;
        tube(
            seal,
            &[
                ([-0.493, y, -0.929], 0.009),
                ([0., y, -0.975], 0.009),
                ([0.493, y, -0.929], 0.009),
            ],
        );
    }
}

fn cabin(body: &mut Mesh, seal: &mut Mesh, glass: &mut Mesh) {
    let roof = |u: f32, t: f32| {
        let v = 2. * u - 1.;
        [
            v * (0.361 - 0.013 * t),
            0.999 - 0.044 * v.powi(4) - 0.016 * (2. * t - 1.).powi(2),
            -0.283 + 0.629 * t + 0.041 * v * v * (1. - 2. * t),
        ]
    };
    patch(body, 52, 36, true, roof);
    patch(seal, 52, 36, false, |u, t| {
        add(roof(u, t), [0., -0.037, 0.])
    });
    for t in [0., 1.] {
        let pane = |u: f32, v: f32| {
            let x = 2. * u - 1.;
            let head = add(roof(u, t), [0., -0.028, 0.]);
            let foot = [
                0.506 * x,
                0.687 - 0.024 * x * x,
                if t == 0. {
                    -0.635 + 0.128 * x * x
                } else {
                    0.828 - 0.118 * x * x
                },
            ];
            add(
                mix(head, foot, v),
                [
                    0.,
                    0.042 * (v * PI).sin(),
                    (2. * t - 1.) * 0.019 * (1. - x * x),
                ],
            )
        };
        patch(glass, 42, 18, t > 0., pane);
        patch(body, 52, 4, t > 0., |u, v| {
            add(roof(u, t), [0., -0.043 * v, 0.])
        });
        let rim: Vec<_> = (0..=17)
            .map(|k| (pane(k as f32 / 17., 0.98), 0.016))
            .collect();
        tube(seal, &rim);
        for u in [0., 1.] {
            let frame: Vec<_> = (0..=8)
                .map(|k| {
                    let v = k as f32 / 8.;
                    (pane(u, v), 0.036 + 0.018 * v)
                })
                .collect();
            tube(body, &frame);
        }
    }
    for u in [0., 1.] {
        let s = 2. * u - 1.;
        patch(body, 32, 3, u == 0., |t, v| {
            add(roof(u, t), [0., -0.048 * v, 0.])
        });
        patch(glass, 28, 12, u == 0., |t, v| {
            let head = add(roof(u, t), [0., -0.036, 0.]);
            let foot = [s * 0.51, 0.676, -0.487 + 1.184 * t];
            mix(head, foot, v)
        });
        tube(
            body,
            &[
                ([s * 0.478, 0.676, 0.094], 0.025),
                ([s * 0.402, 0.808, 0.112], 0.023),
                ([s * 0.353, 0.941, 0.116], 0.02),
            ],
        );
        tube(
            body,
            &[
                ([s * 0.493, 0.683, 0.536], 0.014),
                ([s * 0.559, 0.731, 0.559], 0.011),
                ([s * 0.593, 0.741, 0.559], 0.012),
            ],
        );
        pad(
            body,
            [s * 0.613, 0.761, 0.562],
            [0.119, 0.061, 0.071],
            0.029,
        );
        pad(
            glass,
            [s * 0.611, 0.764, 0.531],
            [0.094, 0.045, 0.009],
            0.004,
        );
        pad(
            seal,
            [s * 0.212, 0.686, -0.081],
            [0.32, 0.316, 0.159],
            0.075,
        );
        pad(
            seal,
            [s * 0.212, 0.828, -0.106],
            [0.162, 0.154, 0.129],
            0.058,
        );
    }
    // Rear-view mirror and steering rim visible through the two sheets.
    tube(
        seal,
        &[([0., 0.953, 0.346], 0.009), ([0., 0.909, 0.301], 0.009)],
    );
    pad(seal, [0., 0.897, 0.299], [0.123, 0.042, 0.034], 0.014);
    let rim: Vec<_> = (0..=40)
        .map(|k| {
            let a = k as f32 * TAU / 40.;
            (
                [
                    0.216 + 0.109 * a.cos(),
                    0.701 + 0.093 * a.sin(),
                    0.367 + 0.048 * a.sin(),
                ],
                0.011,
            )
        })
        .collect();
    tube(seal, &rim);
    tube(
        body,
        &[([0., 0.989, -0.157], 0.009), ([0., 1.029, -0.172], 0.004)],
    );
}

fn aero(body: &mut Mesh, trim: &mut Mesh, dark: &mut Mesh) {
    // Curved wing with a both-sided airfoil, fences, paired swan-neck mounts.
    patch(body, 64, 48, false, |u, v| {
        let x = 2. * u - 1.;
        let (s, c) = (TAU * v).sin_cos();
        [
            0.572 * x,
            0.866 + 0.019 * s - 0.015 * c + 0.012 * x * x,
            -0.817 + 0.097 * c - 0.023 * x * x,
        ]
    });
    for s in [-1., 1.] {
        pad(
            body,
            [s * 0.575, 0.875, -0.842],
            [0.026, 0.129, 0.229],
            0.013,
        );
        tube(
            body,
            &[
                ([s * 0.362, 0.663, -0.679], 0.026),
                ([s * 0.365, 0.768, -0.683], 0.021),
                ([s * 0.373, 0.828, -0.754], 0.019),
                ([s * 0.375, 0.846, -0.831], 0.016),
            ],
        );
        tube(
            dark,
            &[
                ([s * 0.345, 0.68, -0.796], 0.012),
                ([s * 0.366, 0.789, -0.729], 0.012),
            ],
        );
        let outlet = [s * 0.417, 0.258, -0.936];
        sleeve(
            trim,
            outlet,
            &[
                [0.047, -0.044],
                [0.049, 0.011],
                [0.046, 0.034],
                [0.039, 0.034],
                [0.038, 0.023],
                [0.038, -0.023],
            ],
            0.,
        );
        sleeve(
            dark,
            outlet,
            &[[0.04, -0.023], [0.039, 0.013], [0.001, 0.012]],
            0.,
        );
        for x in [0.351, 0.446] {
            let lamp = [s * x, 0.627, -0.957];
            sleeve(
                body,
                lamp,
                &[
                    [0.053, -0.067],
                    [0.052, -0.014],
                    [0.049, 0.004],
                    [0.046, 0.009],
                    [0.034, 0.009],
                    [0.034, -0.012],
                ],
                0.,
            );
            sleeve(
                trim,
                lamp,
                &[
                    [0.043, 0.006],
                    [0.043, 0.011],
                    [0.041, 0.014],
                    [0.036, 0.014],
                    [0.035, 0.004],
                ],
                0.,
            );
        }
        let light = [s * 0.405, 0.418, 1.484];
        pad(trim, light, [0.183, 0.056, 0.055], 0.026);
    }
}

pub fn wheel_axis(index: usize) -> Option<(P, f32)> {
    let axle = index / 3;
    (axle < 4).then(|| {
        (
            [
                if axle < 2 { -0.589 } else { 0.589 },
                0.283,
                if axle.is_multiple_of(2) {
                    -0.543
                } else {
                    0.979
                },
            ],
            0.283,
        )
    })
}
pub fn build(o: &mut Parts, lib: &mut MeshLibrary) -> bool {
    let (mut body, mut dark, mut trim, mut glass) = (
        Mesh::default(),
        Mesh::default(),
        Mesh::default(),
        Mesh::default(),
    );
    shell(&mut body, &mut dark);
    cabin(&mut body, &mut dark, &mut glass);
    aero(&mut body, &mut trim, &mut dark);
    let mut groups = Vec::new();
    for axle in 0..4 {
        let Some(([x, _, z], _)) = wheel_axis(axle * 3) else {
            return false;
        };
        let (mut rubber, mut rim, mut hub) = (Mesh::default(), Mesh::default(), Mesh::default());
        wheel(&mut rubber, &mut rim, &mut hub, x.signum(), z);
        groups.extend([
            (rubber, R::Cloth, 0.81),
            (rim, R::Trim, 0.57),
            (hub, R::Ink, 0.48),
        ]);
    }
    groups.extend([
        (body, R::Ink, 1.48),
        (dark, R::Ink, 0.48),
        (trim, R::Trim, 0.57),
        (glass, R::Glass, 1.35),
    ]);
    if !submit(o, lib, groups) {
        return false;
    }
    if let Some(window) = o.last_mut() {
        window.color[3] = 0.27;
    }
    // These are also the source records for the live reflection shader.
    for side in [-1., 1.] {
        for x in [0.351, 0.446] {
            orb(o, R::Glow, [side * x, 0.627, -0.972], LENS);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_sources_and_grounded_wheels() {
        let mut lib = MeshLibrary::default();
        let mut parts = Vec::new();
        assert!(build(&mut parts, &mut lib));
        assert_eq!(
            parts
                .iter()
                .filter(|m| m.scale == LENS && m.material == R::Glow as u32)
                .count(),
            4
        );
        for m in lib.meshes() {
            assert!(m.indices.iter().all(|i| (*i as usize) < m.vertices.len()));
            assert!(
                m.vertices
                    .iter()
                    .all(|v| v.iter().all(|x| x.is_finite()) && v[1] >= -1e-5)
            );
        }
        for z in [-0.543, 0.979] {
            for s in [-1., 1.] {
                assert!(lib.meshes().iter().any(|m| {
                    m.vertices
                        .iter()
                        .any(|v| v[0] * s > 0.48 && v[1] < 0.0001 && (v[2] - z).abs() < 0.001)
                }));
            }
        }
    }
}
