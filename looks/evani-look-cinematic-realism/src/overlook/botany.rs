//! Geometry shared by the shelter belt, orchard, verges and riverbanks.
//! Lengths are metres. Leaf outlines follow a bent and twisted midrib.
//! The material already draws two sides, so each blade is a single membrane.
use super::*;

pub(super) fn radial(angle: f32) -> P {
    let (s, c) = angle.sin_cos();
    [c, 0., s]
}

pub(super) fn lift(p: P, y: f32) -> P {
    [p[0], p[1] + y, p[2]]
}

pub(super) fn length(p: P) -> f32 {
    dot(p, p).sqrt()
}

/// Independent streams for individual plants, with an avalanche step before
/// the LCG so neighbouring grid coordinates do not share their first draws.
pub(super) fn hash(mut x: u32) -> u32 {
    x = (x ^ (x >> 16)).wrapping_mul(0x7feb_352d);
    x = (x ^ (x >> 15)).wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Form {
    Pedunculate,
    Holm,
    Pear,
    Olive,
    Alder,
    Petal,
    Dock,
}

impl Form {
    /// Stations along the stalk, and half-width relative to the widest lobe.
    /// The two margins are staggered below, leaving an asymmetric outline.
    fn stations(self) -> &'static [(f32, f32)] {
        match self {
            Self::Pedunculate => &[
                (0.059, 0.041),
                (0.094, 0.33),
                (0.135, 0.47),
                (0.184, 0.34),
                (0.247, 0.66),
                (0.315, 0.76),
                (0.372, 0.52),
                (0.456, 0.92),
                (0.531, 0.97),
                (0.591, 0.71),
                (0.685, 1.),
                (0.744, 0.93),
                (0.788, 0.64),
                (0.859, 0.83),
                (0.895, 0.65),
                (0.933, 0.42),
                (0.966, 0.32),
            ],
            Self::Holm => &[
                (0.084, 0.049),
                (0.184, 0.48),
                (0.292, 0.84),
                (0.343, 0.73),
                (0.508, 1.),
                (0.593, 0.85),
                (0.705, 0.94),
                (0.765, 0.76),
                (0.868, 0.62),
            ],
            Self::Pear => &[
                (0.111, 0.042),
                (0.205, 0.57),
                (0.34, 0.93),
                (0.501, 1.),
                (0.66, 0.84),
                (0.811, 0.49),
                (0.925, 0.156),
            ],
            Self::Olive => &[
                (0.084, 0.075),
                (0.278, 0.71),
                (0.472, 0.97),
                (0.726, 0.84),
                (0.905, 0.36),
            ],
            Self::Alder => &[
                (0.106, 0.065),
                (0.174, 0.52),
                (0.286, 0.78),
                (0.332, 0.71),
                (0.499, 0.93),
                (0.669, 1.),
                (0.788, 0.92),
                (0.896, 0.68),
                (0.96, 0.34),
            ],
            Self::Petal => &[(0.105, 0.18), (0.421, 0.51), (0.79, 1.), (0.94, 0.78)],
            Self::Dock => &[
                (0.078, 0.082),
                (0.14, 0.68),
                (0.234, 0.91),
                (0.289, 0.81),
                (0.367, 1.),
                (0.454, 0.83),
                (0.527, 0.93),
                (0.615, 0.72),
                (0.723, 0.77),
                (0.832, 0.57),
                (0.923, 0.23),
            ],
        }
    }
}

/// A convex or cupped leaf with a rolled margin and a narrow basal petiole.
/// The fold and twist change continuously from the stalk to the terminal point.
pub(super) fn leaf(mesh: &mut Mesh, base: P, end: P, curl: P, wide: P, form: Form, phase: f32) {
    let axis = sub(end, base);
    let len = length(axis);
    let width = length(wide);
    if len < 1.0e-5 || width < 1.0e-6 {
        return;
    }
    let dir = mul(axis, 1. / len);
    let mut side = unit(sub(wide, mul(dir, dot(wide, dir))));
    if cross(side, dir)[1] < 0. {
        side = mul(side, -1.);
    }
    let twist = 0.78 * phase.sin();
    let fold = 0.109 + 0.208 * (phase * 1.41).cos();
    let bias = 0.066 * (phase * 1.13).cos();
    let n = unit(cross(side, unit(add(axis, mul(curl, 4.)))));
    let first = vertex(mesh, base, n);
    let mut last_n = n;
    for &(t, w) in form.stations() {
        let centre = add(lerp(base, end, t), mul(curl, 4. * t * (1. - t)));
        let fwd = unit(add(axis, mul(curl, 4. - 8. * t)));
        let roll = (t - 0.14) * twist;
        let edge = unit(add(
            mul(side, roll.cos()),
            mul(cross(dir, side), roll.sin()),
        ));
        let n = unit(cross(edge, fwd));
        let offset = 0.012 * len * (t * 3. + phase).sin();
        let arch = fold + 0.12 * (t * 8. + phase).sin();
        let shift = (t * 19. + phase).cos() * 0.06;
        let wing = mul(edge, width * w);
        let rise = mul(n, width * w * arch);
        let stagger = mul(fwd, w * offset);
        let left = add(
            sub(centre, mul(wing, 1. + bias + shift)),
            add(rise, stagger),
        );
        let right = add(
            add(centre, mul(wing, 1. - bias - shift)),
            sub(rise, stagger),
        );
        let a = vertex(mesh, left, unit(add(n, mul(edge, arch + 0.19))));
        vertex(mesh, centre, n);
        vertex(mesh, right, unit(sub(n, mul(edge, arch + 0.19))));
        if a == first + 1 {
            mesh.indices.extend([first, a + 1, a, first, a + 2, a + 1]);
        } else {
            mesh.indices.extend([
                a - 3,
                a - 2,
                a,
                a,
                a - 2,
                a + 1,
                a - 2,
                a - 1,
                a + 1,
                a + 1,
                a - 1,
                a + 2,
            ]);
        }
        last_n = n;
    }
    let tip = vertex(mesh, end, last_n);
    mesh.indices
        .extend([tip - 3, tip - 2, tip, tip - 2, tip - 1, tip]);
}

/// Very small grass blades receive light from the whole sheath. Blend the
/// surface normal toward its exposed upper side, preserving the geometric
/// roll without alternating black and gold pixels at grazing angles.
pub(super) fn sheath_normal(geometric: P, t: f32) -> P {
    let n = unit(geometric);
    let lift = 0.56 + 0.18 * t;
    unit([n[0] * 0.64, n[1].abs() * 0.54 + lift, n[2] * 0.64])
}

/// Arched narrow blades. The shoot starts upright at its sheath, then rolls
/// around its own axis as its weight bends the tip away from the stem.
pub(super) fn blade(
    mesh: &mut Mesh,
    root: P,
    end: P,
    bow: P,
    half_width: f32,
    twist: f32,
    steps: usize,
) {
    let axis = sub(end, root);
    if dot(axis, axis) < 1.0e-10 {
        return;
    }
    let mut edge = unit(cross(axis, UP));
    if edge[1].abs() > 0.99 {
        edge = radial(twist * 4.);
    }
    let mut last = UP;
    for i in 0..steps {
        let t = i as f32 / steps as f32;
        let p = add(lerp(root, end, t), mul(bow, 4. * t * (1. - t)));
        let fwd = unit(add(axis, mul(bow, 4. - 8. * t)));
        let (s, c) = ((0.2 + t) * twist).sin_cos();
        let side = unit(add(mul(edge, c), mul(cross(fwd, edge), s)));
        let geometric = unit(cross(side, fwd));
        let n = sheath_normal(geometric, t);
        let w = half_width * (0.72 + 0.37 * (PI * t).sin()) * (1. - t * t * t);
        let wing = mul(side, w);
        let rim = add(p, mul(geometric, w * (0.23 - 0.45 * t)));
        let a = vertex(mesh, sub(rim, wing), unit(add(n, mul(side, 0.13))));
        vertex(mesh, p, n);
        vertex(mesh, add(rim, wing), unit(sub(n, mul(side, 0.13))));
        if i != 0 {
            mesh.indices.extend([
                a - 3,
                a - 2,
                a,
                a,
                a - 2,
                a + 1,
                a - 2,
                a - 1,
                a + 1,
                a + 1,
                a - 1,
                a + 2,
            ]);
        }
        last = n;
    }
    let tip = vertex(mesh, end, last);
    mesh.indices
        .extend([tip - 3, tip - 2, tip, tip - 2, tip - 1, tip]);
}

/// Joined rings with parallel transport through bends. Bark hollows and
/// shoulders twist slowly around the branch, following longitudinal grain.
pub(super) fn bough(mesh: &mut Mesh, path: &[(P, f32)], sides: usize, phase: f32) {
    let start = mesh.vertices.len() as u32;
    let initial = unit(sub(path[1].0, path[0].0));
    let mut e = unit(cross(
        initial,
        if initial[1].abs() > 0.92 { EAST } else { UP },
    ));
    for (i, &(p, r)) in path.iter().enumerate() {
        let (a, ra) = path[i.saturating_sub(1)];
        let (c, rc) = path[(i + 1).min(path.len() - 1)];
        let forward = sub(c, a);
        let tangent = unit(forward);
        let taper = (ra - rc) / length(forward).max(0.0001);
        e = unit(sub(e, mul(tangent, dot(e, tangent))));
        let v = cross(tangent, e);
        let fraction = i as f32 / (path.len() - 1) as f32;
        for j in 0..sides {
            let theta = TAU * j as f32 / sides as f32;
            let turn = theta + 0.44 * fraction;
            let out = add(mul(e, turn.cos()), mul(v, turn.sin()));
            let across = add(mul(e, -turn.sin()), mul(v, turn.cos()));
            let crease = theta * 5. + phase + fraction * 1.77;
            let lobe = theta * 3. + phase + fraction * 0.86;
            let bulge = 1. + 0.065 * lobe.sin() + 0.049 * crease.cos();
            let lifted = add(p, mul(out, r * bulge));
            let normal = unit(add(
                add(out, mul(tangent, taper)),
                mul(across, 0.22 * crease.sin() - 0.18 * lobe.cos()),
            ));
            let ix = vertex(mesh, lifted, normal);
            if i > 0 {
                let w = sides as u32;
                let next = start + (i * sides + (j + 1) % sides) as u32;
                mesh.indices
                    .extend([ix - w, next - w, ix, ix, next - w, next]);
            }
        }
    }
    let end = mesh.vertices.len() as u32 - sides as u32;
    for j in 1..sides as u32 - 1 {
        mesh.indices
            .extend([start, start + j + 1, start + j, end, end + j, end + j + 1]);
    }
}

/// A break in the joint line, flared buttresses and short secondary roots
/// bury the foot in the slope instead of ending in a straight saw cut.
pub(super) fn roots(mesh: &mut Mesh, r: &mut Rng, origin: P, radius: f32) {
    let phase = r.range(-PI, PI);
    for j in 0..7 {
        let angle = phase + j as f32 * 2.39 + r.range(-0.15, 0.12);
        let side = radial(angle);
        let reach = radius * r.range(2.4, 4.35);
        let foot = add(origin, mul(side, radius * 0.64));
        let knee = lift(
            add(origin, mul(side, reach * 0.52)),
            radius * r.range(-0.31, 0.46),
        );
        let out = lift(add(origin, mul(radial(angle + 0.18), reach)), -reach * 0.37);
        let end = lift(
            add(out, mul(radial(angle + 0.23), radius * 0.78)),
            -reach * 0.84,
        );
        bough(
            mesh,
            &[
                (lift(foot, radius * r.range(1.34, 2.77)), radius * 0.44),
                (lift(foot, radius * 0.59), radius * 0.67),
                (knee, radius * 0.54),
                (out, radius * 0.31),
                (end, radius * 0.053),
            ],
            9,
            angle,
        );
        if j % 2 == 0 {
            let twig = lift(
                add(knee, mul(radial(angle - 0.48), reach * 0.68)),
                -0.43 * reach,
            );
            bough(
                mesh,
                &[
                    (knee, radius * 0.31),
                    (twig, radius * 0.17),
                    (lift(twig, -reach), radius * 0.034),
                ],
                6,
                angle,
            );
        }
    }
}
