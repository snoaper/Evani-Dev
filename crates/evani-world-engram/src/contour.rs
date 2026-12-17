//! Smooth local-space surfaces for hero objects. All are regular Evani
//! indexed meshes and can be registered once, then instanced across a scene.
use evani_procedural::{build, geo, shapes};
use evani_render::mesh::Mesh;
type Point = [f32; 3];

/// Rounded prism about its centre. Existing Evani boxes are bottom-anchored.
pub fn rounded_box(size: Point, radius: f32, segments: usize) -> Mesh {
    if !size.iter().all(|v| v.is_finite() && *v > 0.) || !radius.is_finite() {
        return Mesh::default();
    }
    build::rounded_box(
        size,
        radius,
        segments.clamp(2, 24) as u32,
        [0., -0.5 * size[1], 0.],
    )
}
/// Rotational surface, radius and height from bottom to top. Unify seam
/// normals across the meridian, so continuous glaze has no vertical stripe.
pub fn lathe(profile: &[[f32; 2]], sides: usize) -> Mesh {
    if profile.len() < 2
        || !profile
            .iter()
            .all(|q| q[0] >= 0. && q.iter().all(|x| x.is_finite()))
    {
        return Mesh::default();
    }
    let n = sides.clamp(3, 256);
    let mut m = geo::lathe(profile, n as u32);
    for row in m.vertices.chunks_exact_mut(n + 1) {
        let normal = geo::normalize(std::array::from_fn(|i| row[0][3 + i] + row[n][3 + i]));
        row[0][3..6].copy_from_slice(&normal);
        row[n] = row[0];
    }
    m
}
fn interpolate(a: f32, b: f32, c: f32, d: f32, t: f32) -> f32 {
    b + 0.5 * t * (c - a + t * ((2. * a - 5. * b + 4. * c - d) + t * (3. * (b - c) + d - a)))
}
/// Smoothly varying radius with parallel transported rings on an interpolated
/// centreline. Width varies monotonically between consecutive control points.
pub fn sweep(path: &[(Point, f32)], sides: usize) -> Mesh {
    if path.len() < 2
        || !path
            .iter()
            .all(|(p, r)| r.is_finite() && *r >= 0. && p.iter().all(|x| x.is_finite()))
    {
        return Mesh::default();
    }
    let sides = sides.clamp(3, 64);
    let mut points = Vec::new();
    let mut radii = Vec::new();
    for i in 0..path.len() - 1 {
        let a = path[i.saturating_sub(1)].0;
        let (b, r) = path[i];
        let (c, q) = path[i + 1];
        let d = path[(i + 2).min(path.len() - 1)].0;
        let steps = if path.len() == 2 {
            1
        } else {
            (sides / 4).clamp(4, 12)
        };
        if b == c {
            continue;
        }
        for j in 0..steps {
            let t = j as f32 / steps as f32;
            points.push(std::array::from_fn(|k| {
                interpolate(a[k], b[k], c[k], d[k], t)
            }));
            radii.push(r + (q - r) * t);
        }
    }
    if points.is_empty() {
        return Mesh::default();
    }
    let (end, r) = path[path.len() - 1];
    points.push(end);
    radii.push(r);
    let mut m = shapes::tube(
        &points,
        |t| radii[((radii.len() - 1) as f32 * t).round() as usize],
        sides as u32,
    );
    // Correct the tube normal for the slope of a changing profile. Caps
    // retain their own normals, avoiding a dark band at the cut.
    for i in 0..points.len() {
        let a = i.saturating_sub(1);
        let b = (i + 1).min(points.len() - 1);
        let delta: Point = std::array::from_fn(|k| points[b][k] - points[a][k]);
        let length = delta[0].hypot(delta[1]).hypot(delta[2]);
        if length < 1.0e-6_f32 {
            continue;
        }
        let slope = (radii[b] - radii[a]) / (length * length);
        for j in 0..=sides {
            let v = &mut m.vertices[i * (sides + 1) + j];
            let normal = geo::normalize(std::array::from_fn(|k| v[3 + k] - delta[k] * slope));
            v[3..6].copy_from_slice(&normal);
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    fn valid(m: &Mesh) {
        assert!(!m.vertices.is_empty());
        assert!(m.indices.iter().all(|i| (*i as usize) < m.vertices.len()));
        assert!(m.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())
            && (v[3].hypot(v[4]).hypot(v[5]) - 1.).abs() < 0.001));
    }
    #[test]
    fn curved_surfaces_keep_unit_normals_and_shared_seams() {
        let rim = lathe(&[[0.4, -0.5], [0.65, -0.38], [0.67, 0.2], [0.55, 0.5]], 48);
        valid(&rim);
        for r in rim.vertices.as_chunks::<49>().0 {
            assert_eq!(r[0], r[48]);
        }
        let pipe = sweep(
            &[
                ([0., 0., 0.], 0.1),
                ([0.6, 1., 0.], 0.25),
                ([0.3, 1.2, -0.2], 0.01),
            ],
            24,
        );
        valid(&pipe);
        let toe = rounded_box([1., 2., 3.], 0.19, 16);
        valid(&toe);
        let (lo, hi) = geo::bounds(&toe);
        assert_eq!(lo, [-0.5, -1., -1.5]);
        assert_eq!(hi, [0.5, 1., 1.5]);
        assert!(sweep(&[], 16).indices.is_empty());
    }
}
