//! Indexed compound curves and turned sections shared by the body and running gear.
use super::*;

pub(super) type Finish = (Mat, u32);

fn vertex(m: &mut Mesh, p: P, n: P) {
    m.vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
}

fn cell(m: &mut Mesh, a: u32, b: u32, c: u32, d: u32, reverse: bool) {
    m.indices.extend(if reverse {
        [a, d, c, a, c, b]
    } else {
        [a, b, c, a, c, d]
    });
}

/// Sample the surface, then differentiate in the two parameter directions.
/// This keeps the paint normals smooth across a panel, even where the samples
/// bunch up around a wheel opening. The natural front is du cross dv.
pub(super) fn patch(
    b: &mut Batch,
    finish: Finish,
    resolution: [usize; 2],
    reverse: bool,
    f: impl Fn(f32, f32) -> P,
) {
    let [nx, ny] = resolution;
    let m = b.mesh(finish.0, finish.1);
    let base = m.vertices.len();
    let stride = nx + 1;
    for j in 0..=ny {
        for i in 0..=nx {
            vertex(m, f(i as f32 / nx as f32, j as f32 / ny as f32), [0.; 3]);
        }
    }
    for j in 0..=ny {
        for i in 0..=nx {
            let k = base + j * stride + i;
            let at = |q: usize| {
                let v = m.vertices[q];
                [v[0], v[1], v[2]]
            };
            let u = sub(at(k + usize::from(i < nx)), at(k - usize::from(i > 0)));
            let v = sub(
                at(k + stride * usize::from(j < ny)),
                at(k - stride * usize::from(j > 0)),
            );
            let n = unit(if reverse { cross(v, u) } else { cross(u, v) });
            m.vertices[k][3..6].copy_from_slice(&n);
            if j < ny && i < nx {
                cell(
                    m,
                    k as u32,
                    (k + 1) as u32,
                    (k + stride + 1) as u32,
                    (k + stride) as u32,
                    reverse,
                );
            }
        }
    }
}

pub(super) fn frame(n: P) -> (P, P) {
    let x = unit(cross(
        if n[1].abs() > 0.92 {
            [0., 0., 1.]
        } else {
            [0., 1., 0.]
        },
        n,
    ));
    (x, cross(n, x))
}

/// Revolve [radius, axial position] around a physical axle. Traversing the
/// profile in +axis produces the outer wall, -axis produces the bore.
/// Endpoints at zero radius are single fan vertices, never collapsed quads.
pub(super) fn turn(
    b: &mut Batch,
    finish: Finish,
    at: P,
    axis: P,
    profile: &[[f32; 2]],
    sides: usize,
) {
    let n = unit(axis);
    let (x, y) = frame(n);
    let m = b.mesh(finish.0, finish.1);
    let mut prev = 0;
    for (j, &[r, t]) in profile.iter().enumerate() {
        let start = m.vertices.len() as u32;
        let [ra, ta] = profile[j.saturating_sub(1)];
        let [rb, tb] = profile[(j + 1).min(profile.len() - 1)];
        let centre = add(at, mul(n, t));
        if r == 0. {
            vertex(m, centre, mul(n, (ra - rb).signum()));
        } else {
            for i in 0..sides {
                let (s, c) = (TAU * i as f32 / sides as f32).sin_cos();
                let d = add(mul(x, c), mul(y, s));
                vertex(
                    m,
                    add(centre, mul(d, r)),
                    unit(add(mul(d, tb - ta), mul(n, ra - rb))),
                );
            }
        }
        if j > 0 {
            for i in 0..sides as u32 {
                let k = (i + 1) % sides as u32;
                if ra == 0. {
                    m.indices.extend([prev, start + k, start + i]);
                } else if r == 0. {
                    m.indices.extend([prev + i, prev + k, start]);
                } else {
                    cell(m, prev + i, prev + k, start + k, start + i, false);
                }
            }
        }
        prev = start;
    }
}

pub(super) fn bar(b: &mut Batch, finish: Finish, a: P, end: P, radius: f32, sides: usize) {
    let axis = sub(end, a);
    let length = dot(axis, axis).sqrt();
    if length > 0.00001 {
        turn(
            b,
            finish,
            a,
            axis,
            &[[0., 0.], [radius, 0.], [radius, length], [0., length]],
            sides,
        );
    }
}

/// Transport the cross-section down a seam or a folded trim strip so its
/// azimuth is continuous through a bend. A closed run shares the first ring.
pub(super) fn cord(b: &mut Batch, finish: Finish, path: &[P], radius: f32, sides: usize) {
    if path.len() < 2 {
        return;
    }
    let closed = path[0] == path[path.len() - 1];
    let count = path.len() - usize::from(closed);
    let m = b.mesh(finish.0, finish.1);
    let first = m.vertices.len() as u32;
    let mut basis = frame(unit(sub(path[1], path[0]))).0;
    for (i, p) in path.iter().take(count).enumerate() {
        let a = if i == 0 && closed {
            count - 1
        } else {
            i.saturating_sub(1)
        };
        let end = if i + 1 == count && closed {
            0
        } else {
            (i + 1).min(count - 1)
        };
        let tangent = unit(sub(path[end], path[a]));
        let across = unit(cross(tangent, basis));
        basis = cross(across, tangent);
        for j in 0..sides {
            let (s, c) = (TAU * j as f32 / sides as f32).sin_cos();
            let normal = add(mul(basis, c), mul(across, s));
            vertex(m, add(*p, mul(normal, radius)), normal);
        }
        if i + 1 < count || closed {
            for j in 0..sides {
                let k = (j + 1) % sides;
                let id = |u: usize, v: usize| first + ((v % count) * sides + u) as u32;
                cell(m, id(j, i), id(k, i), id(k, i + 1), id(j, i + 1), false);
            }
        }
    }
}

pub(super) fn line(b: &mut Batch, finish: Finish, n: usize, r: f32, f: impl Fn(f32) -> P) {
    let path = (0..=n).map(|i| f(i as f32 / n as f32)).collect::<Vec<_>>();
    cord(b, finish, &path, r, 8);
}

pub(super) fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub(super) fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) fn bezier(p: [P; 4], t: f32) -> P {
    let [a, b, c, d] = p;
    let e = lerp(b, c, t);
    lerp(lerp(lerp(a, b, t), e, t), lerp(e, lerp(c, d, t), t), t)
}
