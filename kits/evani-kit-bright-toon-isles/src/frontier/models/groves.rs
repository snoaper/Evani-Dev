//! Regional species share the settlement batcher, not extra terrain slots.
//! Local coordinates are scaled uniformly by the survey at placement.
use super::{MeshId, MeshInstance, P, Parts, Role as R};
use evani_world_engram::style::{beam, place};

pub(super) fn grow(style: &str, cultivar: usize, parts: &mut Parts) {
    match (style, cultivar) {
        ("WK01", 1 | 3) => orchard(parts, cultivar),
        ("WK04" | "WK14", 2) => cypress(parts, style == "WK04"),
        ("WK08", 1 | 3) => oak(parts, cultivar == 3),
        ("WK22", 1 | 3) => moss(parts, cultivar),
        _ => {}
    }
}

fn orchard(o: &mut Parts, cut: usize) {
    // Use the rounded tree's actual lobe radius. Fruits hang in small
    // asymmetric clusters from the underside of the outer crown.
    let radius = 1.42 + 0.111 * cut as f32;
    for k in 0..7 {
        let angle = k as f32 * 2.39 + cut as f32;
        let (s, c) = angle.sin_cos();
        let x = radius * c * 0.68;
        let z = radius * s * 0.68;
        let h = 1.51 + 0.144 * (angle * 2.08).sin();
        for (mesh, slot, p, size) in [
            (
                MeshId::CYLINDER,
                5,
                [x, (2.274 + h) * 0.5, z],
                [0.036, 2.274 - h, 0.036],
            ),
            (
                MeshId::LOW_SPHERE,
                if cut == 1 { 1 } else { 11 },
                [x, h, z],
                [0.239, 0.254, 0.229],
            ),
            (
                MeshId::LOW_SPHERE,
                3,
                [x + 0.081, h + 0.152, z],
                [0.227, 0.069, 0.123],
            ),
        ] {
            o.push(MeshInstance {
                material: slot,
                scale: size,
                ..MeshInstance::new(mesh, p)
            });
        }
    }
}

fn cypress(o: &mut Parts, iris: bool) {
    o.clear();
    let rake = if iris { 0.146 } else { -0.304 };
    let axis = |t: f32| [rake * t * t, 4.4 * t, 0.094 * (t * 3.).sin()];
    beam(o, R::Wood, [0., -0.18, 0.], axis(0.52), 0.417, 0.404);
    beam(o, R::Wood, axis(0.47), axis(0.96), 0.212, 0.226);
    for k in 0..9 {
        let a = k as f32 * 2.39996;
        let (s, c) = a.sin_cos();
        let t = k as f32 / 8.;
        let [x, y, z] = axis(0.366 + t * 0.552);
        let r = 0.46 - 0.348 * t;
        place(
            o,
            MeshId::SPHERE,
            R::Leaf,
            [x, y, z],
            [r * 2.1, 1.311 - 0.38 * t, r * 2.254],
            0.72 + t * 0.36,
        );
        for sign in [-1., 1.] {
            let at = [
                x + sign * c * r,
                y + 0.031 * (a * 5.).sin(),
                z + sign * s * r,
            ];
            let end = [
                at[0] + c * sign * 0.126,
                y + 0.811 - 0.25 * t,
                at[2] + s * sign * 0.126,
            ];
            beam(
                o,
                if iris && k % 4 == 1 { R::Roof } else { R::Leaf },
                [x, y - 0.369, z],
                end,
                r * 1.292,
                r * 1.457,
            );
            if let Some(q) = o.last_mut() {
                q.mesh = MeshId::LOW_SPHERE;
                q.color = [0.78 + t * 0.442, 0.99 + t * 0.295, 0.88 + t * 0.242, 1.];
            }
        }
    }
}

fn moss(o: &mut Parts, cut: usize) {
    // Sample existing fork tips so the hanging tendrils always meet a
    // branch, including trees generated from another seed.
    let count = o.len();
    let mut seen = 0;
    for i in 0..count {
        let b = o[i];
        if b.material != R::Leaf as u32 || b.scale[0] < 0.5 {
            continue;
        }
        seen += 1;
        if seen % 4 != cut {
            continue;
        }
        let mut a = b.position;
        for j in 0..7 {
            let t = seen as f32 + j as f32 * 1.28;
            let p = [a[0] + t.sin() * 0.061, a[1] - 0.121, a[2] + t.cos() * 0.067];
            beam(o, R::Wood, a, p, 0.019, 0.027);
            if j % 3 != 1 {
                beam(
                    o,
                    R::Leaf,
                    p,
                    [p[0] + 0.136 * t.cos(), p[1] - 0.155, p[2] + 0.118 * t.sin()],
                    0.074,
                    0.039,
                );
                if let Some(q) = o.last_mut() {
                    q.mesh = MeshId::LOW_SPHERE;
                }
            }
            a = p;
        }
    }
}

/// Whole, non-overlapping runs on the Fine lattice. Irregular notches
/// interrupt the lower crown and two offset boughs carry the upper dome.
fn oak(o: &mut Parts, high: bool) {
    o.clear();
    let mut run = |role: R, base: [i32; 3], size: [i32; 3], t: f32| {
        let p: P = std::array::from_fn(|i| (base[i] as f32 + size[i] as f32 * 0.5) / 16.);
        place(o, MeshId::CUBE, role, p, size.map(|v| v as f32 / 16.), t);
    };
    let h = if high { 42 } else { 34 };
    run(R::Wood, [-4, -3, -4], [8, h + 3, 8], 1.);
    for s in [-1, 1] {
        let lo = if s < 0 { -11 } else { 4 };
        run(R::Wood, [lo, h - 8, -2], [7, 4, 4], 0.91);
        run(
            R::Wood,
            [if s < 0 { -11 } else { 7 }, h - 4, -2],
            [4, 4, 4],
            1.,
        );
    }
    for (j, r) in [13i32, 17, 15, 11, 6].into_iter().enumerate() {
        let y = h + j as i32 * 6;
        let tint = 0.753 + 0.112 * j as f32;
        let offset = if high { j as i32 - 1 } else { 2 - j as i32 };
        let role = if j < 3 { R::Leaf } else { R::Ground };
        run(role, [offset - r, y, -r + 5], [2 * r, 6, 2 * r - 10], tint);
        for s in [-1, 1] {
            let a = if s < 0 { -r } else { r - 5 };
            let edge = if s < 0 && j == 1 { 3 } else { 4 };
            run(
                role,
                [offset - r + edge, y, a],
                [2 * r - edge - 4, 6, 5],
                tint,
            );
        }
    }
}
