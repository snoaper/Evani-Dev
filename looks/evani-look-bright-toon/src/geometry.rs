use evani_core::plugin::MeshData;
use evani_procedural::shapes::icosphere;
use evani_procedural::shapes::{blob, trunk};
use evani_render::mesh::Mesh;

#[path = "coachwork.rs"]
pub mod coachwork;

pub(crate) fn mesh_to_data(m: &Mesh) -> MeshData {
    let mut d = MeshData::default();
    for v in &m.vertices {
        d.positions.push([v[0], v[1], v[2]]);
        d.normals.push([v[3], v[4], v[5]]);
    }
    for i in 0..m.vertices.len() {
        let p = d.positions[i];
        d.uvs.push([(p[0] + 1.0) * 0.5, (p[2] + 1.0) * 0.5]);
    }
    d.indices.extend_from_slice(&m.indices);
    d
}

pub(crate) fn merge(dst: &mut MeshData, src: &MeshData) {
    let off = dst.positions.len() as u32;
    dst.positions.extend_from_slice(&src.positions);
    dst.normals.extend_from_slice(&src.normals);
    dst.uvs.extend_from_slice(&src.uvs);
    for &i in &src.indices {
        dst.indices.push(i + off);
    }
}

fn smooth_normals(pos: &[[f32; 3]], idx: &[u32]) -> Vec<[f32; 3]> {
    let mut n = vec![[0.0f32; 3]; pos.len()];
    for w in idx.as_chunks::<3>().0 {
        let (a, b, c) = (pos[w[0] as usize], pos[w[1] as usize], pos[w[2] as usize]);
        let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let fn_ = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        for &vi in w {
            let v = &mut n[vi as usize];
            v[0] += fn_[0];
            v[1] += fn_[1];
            v[2] += fn_[2];
        }
    }
    for v in &mut n {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if l > 1e-12 {
            v[0] /= l;
            v[1] /= l;
            v[2] /= l;
        }
    }
    n
}

fn build(pos: Vec<[f32; 3]>, idx: Vec<u32>) -> MeshData {
    let nrm = smooth_normals(&pos, &idx);
    let uvs = pos
        .iter()
        .map(|p| [(p[0] + 1.0) * 0.5, (p[2] + 1.0) * 0.5])
        .collect();
    MeshData {
        positions: pos,
        normals: nrm,
        uvs,
        indices: idx,
    }
}

pub(crate) fn dimension(size: f32) -> f32 {
    if size.is_finite() {
        size.clamp(0.01, 1000.0)
    } else {
        1.0
    }
}

fn barrel_profile(width: f32, rise: f32, detail: u32) -> Vec<[f32; 3]> {
    let steps = detail.clamp(5, 48) as usize;
    let hw = width * 0.5;
    (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let a = std::f32::consts::PI * t;
            [hw * (1.0 - 2.0 * t), rise * a.sin(), 0.0f32]
        })
        .collect()
}

/// Generate a tapered trunk and overlapping foliage from a caller-owned seed.
pub fn tree(seed: u64, height: f32, radius: f32, detail: u32) -> [MeshData; 2] {
    let height = dimension(height);
    let radius = dimension(radius);
    let s = (seed ^ (seed >> 32)) as u32;
    let sides = detail.clamp(5, 16) * 2;
    let (tm, _) = trunk(
        height * 0.83,
        radius * 0.135,
        radius * 0.065,
        0.18,
        s,
        sides,
    );
    let mut trunk_data = mesh_to_data(&tm);
    let cr = radius * 0.7;
    let cy = height * 0.72;
    let sub = if detail >= 10 { 2 } else { 1 };
    let mut canopy = MeshData::default();

    // 9 varied round lobes arranged in a broad candy crown cluster.
    // Larger top masses, smaller leaves below, with convincing overlap
    // and open negative spaces at the bottom edges.
    let offsets: [[f32; 3]; 9] = [
        // Central top crown mass (largest)
        [0.0, cy + cr * 0.35, 0.0],
        // Upper ring - large top masses
        [cr * 0.45, cy + cr * 0.20, cr * 0.30],
        [-cr * 0.40, cy + cr * 0.25, -cr * 0.25],
        [cr * 0.10, cy + cr * 0.30, -cr * 0.45],
        // Mid ring - medium lobes filling the crown
        [cr * 0.50, cy - cr * 0.05, -cr * 0.15],
        [-cr * 0.45, cy + cr * 0.05, cr * 0.35],
        [-cr * 0.20, cy - cr * 0.10, -cr * 0.40],
        // Lower ring - smaller leaves with open negative spaces
        [cr * 0.35, cy - cr * 0.25, cr * 0.25],
        [-cr * 0.30, cy - cr * 0.20, -cr * 0.20],
    ];
    let radii: [f32; 9] = [
        1.00, // central top
        0.80, // upper ring
        0.75, 0.70, 0.65, // mid ring
        0.60, 0.55, 0.45, // lower ring (smaller)
        0.40,
    ];

    for (i, (off, &r)) in offsets.iter().zip(radii.iter()).enumerate() {
        let hr = cr * r;
        let b = blob(
            [hr, hr * 0.85, hr],
            *off,
            0.15,
            s.wrapping_add(i as u32 + 1),
            sub,
        );
        merge(&mut canopy, &mesh_to_data(&b));
    }

    let (low, high) = trunk_data
        .positions
        .iter()
        .chain(&canopy.positions)
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), point| {
            (low.min(point[1]), high.max(point[1]))
        });
    let scale = height / (high - low).max(0.001);
    for data in [&mut trunk_data, &mut canopy] {
        for (point, normal) in data.positions.iter_mut().zip(&mut data.normals) {
            point[1] = (point[1] - low) * scale;
            normal[1] /= scale;
            let length = normal[0].hypot(normal[1]).hypot(normal[2]);
            for value in normal {
                *value /= length;
            }
        }
    }
    [trunk_data, canopy]
}

/// Generate a closed curved roof, with its ridge along Z and eaves at Y=0.
pub fn curved_roof(width: f32, depth: f32, rise: f32, detail: u32) -> MeshData {
    let (width, depth, rise) = (dimension(width), dimension(depth), dimension(rise));
    let prof = barrel_profile(width, rise, detail);
    let n = prof.len();
    let thick = (width * 0.04).max(0.01);
    let hd = depth * 0.5;
    let mut pos = Vec::new();
    let mut idx = Vec::new();
    for p in &prof {
        pos.push([p[0], p[1], -hd]);
        pos.push([p[0], p[1], hd]);
        pos.push([p[0], p[1] - thick, -hd]);
        pos.push([p[0], p[1] - thick, hd]);
    }
    for i in 0..n - 1 {
        let a = (i * 4) as u32;
        let b = ((i + 1) * 4) as u32;
        idx.extend_from_slice(&[a, b, b + 1, a, b + 1, a + 1]);
        idx.extend_from_slice(&[a + 2, b + 3, b + 2, a + 2, a + 3, b + 3]);
        idx.extend_from_slice(&[a, a + 2, b + 2, a, b + 2, b]);
        idx.extend_from_slice(&[a + 1, b + 1, b + 3, a + 1, b + 3, a + 3]);
    }
    let last = ((n - 1) * 4) as u32;
    idx.extend_from_slice(&[0, 1, 3, 0, 3, 2]);
    idx.extend_from_slice(&[last, last + 2, last + 3, last, last + 3, last + 1]);
    build(pos, idx)
}

/// Generate a smoothly rounded shell with a narrower positive-Z nose.
pub fn kart_body(dimensions: [f32; 3], bevel: f32, detail: u32) -> MeshData {
    let half = dimensions.map(|length| dimension(length) * 0.5);
    let bevel = if bevel.is_finite() {
        bevel.max(0.0)
    } else {
        0.0
    };
    let rounded = (bevel / half[1]).clamp(0.0, 1.0);
    let exponent = 0.55 + rounded * 0.30;
    let shell = icosphere(if detail >= 10 { 3 } else { 2 });
    let mut data = mesh_to_data(&shell);
    for (p, n) in data.positions.iter_mut().zip(&mut data.normals) {
        let q = p.map(|x| x.signum() * x.abs().powf(exponent));
        let taper = 0.94 - 0.14 * q[2];
        *p = [q[0] * half[0] * taper, q[1] * half[1], q[2] * half[2]];
        let gradient = q.map(|x| x.signum() * x.abs().powf(2.0 / exponent - 1.0));
        let dx = gradient[0] / (half[0] * taper);
        let dy = gradient[1] / half[1];
        let dz = (gradient[2] + dx * 0.14 * q[0] * half[0]) / half[2];
        let length = dx.hypot(dy).hypot(dz);
        *n = [dx / length, dy / length, dz / length];
    }
    data.uvs = data
        .positions
        .iter()
        .map(|p| [p[0] / (2.0 * half[0]) + 0.5, p[2] / (2.0 * half[2]) + 0.5])
        .collect();
    data
}

// Turn a closed radius/height section around Y. Both seams share vertices so
// the bands catch the same moving highlight all the way around the rim.
fn turned(section: &[[f32; 2]], detail: u32) -> MeshData {
    let count = detail.clamp(16, 144);
    let stride = section.len() as u32;
    let mut positions = Vec::with_capacity((stride * count) as usize);
    let mut indices = Vec::with_capacity((stride * count * 6) as usize);
    for i in 0..count {
        let (s, c) = (std::f32::consts::TAU * i as f32 / count as f32).sin_cos();
        for (j, &[radius, y]) in section.iter().enumerate() {
            positions.push([radius * c, y, radius * s]);
            let j = j as u32;
            let k = (j + 1) % stride;
            let a = i * stride;
            let b = ((i + 1) % count) * stride;
            indices.extend_from_slice(&[a + j, a + k, b + j, b + j, a + k, b + k]);
        }
    }
    build(positions, indices)
}

/// Round bead for inset metalwork. Unit outer diameter and unit axial
/// thickness let the same mesh trim a hub, an exhaust lip or a coin face.
pub fn rolled_rim(detail: u32) -> MeshData {
    let section = std::array::from_fn::<_, 12, _>(|i| {
        let (s, c) = (std::f32::consts::TAU * i as f32 / 12.0).sin_cos();
        [0.444 + 0.056 * c, 0.5 * s]
    });
    turned(&section, detail)
}

/// Unit tyre with a recessed central channel, twin circumferential grooves,
/// convex shoulders and an open hub. The axle follows the cylinder convention.
pub fn racing_tyre(detail: u32) -> MeshData {
    let half = [
        [0.475, 0.0],
        [0.475, 0.016],
        [0.50, 0.030],
        [0.50, 0.196],
        [0.474, 0.212],
        [0.474, 0.238],
        [0.497, 0.254],
        [0.486, 0.375],
        [0.462, 0.45],
        [0.415, 0.494],
        [0.35, 0.50],
        [0.296, 0.472],
        [0.276, 0.428],
        [0.276, 0.0],
    ];
    let mut profile = half.to_vec();
    profile.extend(half[1..half.len() - 1].iter().rev().map(|&[r, y]| [r, -y]));
    turned(&profile, detail)
}

/// Upload adapter for Evani's instanced forward mesh library. Projects
/// exporting or baking textures can keep the original per-vertex UVs.
pub fn render_mesh(data: MeshData) -> Mesh {
    let vertices = data
        .positions
        .into_iter()
        .zip(data.normals)
        .map(|(p, n)| [p[0], p[1], p[2], n[0], n[1], n[2]])
        .collect();
    Mesh {
        vertices,
        indices: data.indices,
    }
}

/// An irregular rounded mesa as separate cliff and grass meshes.
/// Both pieces share a continuous edge and a unit footprint. Place the base
/// at y=0 and scale the result by [width, height, depth]. `seed` varies the
/// vertical seams without changing the usable crown height.
pub fn terrace(seed: u32, detail: u32) -> [MeshData; 2] {
    let segments = detail.clamp(16, 48) as usize;
    let profile = [
        (0.02, 318.0 / 1000.0),
        (0.09, 0.412),
        (0.32, 0.463),
        (0.63, 0.478),
        (0.80, 0.485),
        (0.89, 0.501),
        (0.963, 0.475),
        (1.0, 0.391),
        (1.0, 0.180),
    ];
    let phase = (seed % 1021) as f32 * 0.024;
    let profile_mesh = |profile: &[(f32, f32)], close_top: bool| {
        let mut points = Vec::new();
        let mut triangles = Vec::new();
        for &(height, radius) in profile {
            for i in 0..segments {
                let angle = std::f32::consts::TAU * i as f32 / segments as f32;
                let (s, c) = angle.sin_cos();
                let rim = 1.0
                    + 0.075 * (3.0 * angle + phase).sin()
                    + 0.042 * (7.0 * angle + phase * 0.56).cos()
                    + 0.027 * (12.0 * angle + phase * 0.72).sin();
                points.push([c * radius * rim, height, s * radius * rim]);
            }
        }
        for row in 0..profile.len() - 1 {
            for i in 0..segments {
                let a = (row * segments + i) as u32;
                let b = (row * segments + (i + 1) % segments) as u32;
                let c = a + segments as u32;
                let d = b + segments as u32;
                triangles.extend_from_slice(&[a, c, b, b, c, d]);
            }
        }
        if close_top {
            let center = points.len() as u32;
            let ring = center - segments as u32;
            points.push([0.0, 1.0, 0.0]);
            for i in 0..segments {
                triangles.extend_from_slice(&[
                    center,
                    ring + ((i + 1) % segments) as u32,
                    ring + i as u32,
                ]);
            }
        } else {
            let center = points.len() as u32;
            points.push([0.0, profile[0].0, 0.0]);
            for i in 0..segments {
                triangles.extend_from_slice(&[center, i as u32, ((i + 1) % segments) as u32]);
            }
        }
        build(points, triangles)
    };
    [
        profile_mesh(&profile[..5], false),
        profile_mesh(&profile[4..], true),
    ]
}

/// A continuous ribbon through horizontal path points. Width is in metres
/// and output positions are in world space. Endpoints remain fixed.
pub fn path_ribbon(points: &[[f32; 3]], width: f32, steps: u32) -> MeshData {
    if points.len() < 2 {
        return MeshData::default();
    }
    let steps = steps.clamp(2, 24);
    let half_width = dimension(width) * 0.5;
    let mut samples = Vec::new();
    for i in 0..points.len() - 1 {
        let [a, b, c, d] = [
            points[i.saturating_sub(1)],
            points[i],
            points[i + 1],
            points[(i + 2).min(points.len() - 1)],
        ];
        for j in 0..steps {
            let t = j as f32 / steps as f32;
            let t2 = t * t;
            let t3 = t2 * t;
            samples.push(std::array::from_fn::<_, 3, _>(|k| {
                0.5 * (2.0 * b[k]
                    + (c[k] - a[k]) * t
                    + (2.0 * a[k] - 5.0 * b[k] + 4.0 * c[k] - d[k]) * t2
                    + (3.0 * b[k] - a[k] - 3.0 * c[k] + d[k]) * t3)
            }));
        }
    }
    samples.push(points[points.len() - 1]);
    let mut vertices = Vec::with_capacity(samples.len() * 2);
    let mut triangles = Vec::with_capacity((samples.len() - 1) * 6);
    let mut uvs = Vec::with_capacity(samples.len() * 2);
    let mut distance = 0.0;
    for (i, &p) in samples.iter().enumerate() {
        let a = samples[i.saturating_sub(1)];
        let b = samples[(i + 1).min(samples.len() - 1)];
        let (x, z) = (b[0] - a[0], b[2] - a[2]);
        let len = x.hypot(z).max(0.0001);
        distance += (p[0] - a[0]).hypot(p[2] - a[2]);
        for (u, side) in [(0.0, 1.0), (1.0, -1.0)] {
            let w = side * half_width / len;
            vertices.push([p[0] + z * w, p[1], p[2] - x * w]);
            uvs.push([u, distance]);
        }
        if i > 0 {
            let a = ((i - 1) * 2) as u32;
            triangles.extend_from_slice(&[a, a + 1, a + 2, a + 1, a + 3, a + 2]);
        }
    }
    let mut path = build(vertices, triangles);
    path.uvs = uvs;
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turned_profiles_have_outward_shoulders_and_open_centres() {
        for m in [racing_tyre(32), rolled_rim(32)] {
            assert!(m.indices.iter().all(|&i| (i as usize) < m.positions.len()));
            for (p, n) in m.positions.iter().zip(&m.normals) {
                let r = p[0].hypot(p[2]);
                assert!((0.275..=0.501).contains(&r));
                assert!((n[0].hypot(n[1]).hypot(n[2]) - 1.0).abs() < 0.001);
                if r > 0.499 {
                    assert!(p[0] * n[0] + p[2] * n[2] > 0.0);
                }
            }
        }
    }

    #[test]
    fn tree_returns_two_meshes() {
        let [trunk, canopy] = tree(42, 3.0, 1.5, 4);
        assert!(!trunk.positions.is_empty());
        assert!(!canopy.positions.is_empty());
        assert!(trunk.positions.iter().all(|p| p[1] >= -0.01));
        assert!(canopy.positions.iter().any(|p| p[1] > 0.5));
    }

    #[test]
    fn tree_normals_unit_length() {
        let [t, c] = tree(1, 2.0, 1.0, 3);
        for n in t.normals.iter().chain(c.normals.iter()) {
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            assert!((l - 1.0).abs() < 0.05, "normal len {l}");
        }
    }

    #[test]
    fn roof_eaves_at_zero() {
        let r = curved_roof(4.0, 3.0, 1.5, 8);
        let min_y = r.positions.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        assert!(min_y < 0.01, "eaves y={min_y}");
        let max_y = r.positions.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        assert!(max_y > 1.0);
    }

    #[test]
    fn roof_indices_valid() {
        let r = curved_roof(2.0, 2.0, 1.0, 6);
        assert!(r.indices.iter().all(|&i| (i as usize) < r.positions.len()));
        assert_eq!(r.indices.len() % 3, 0);
    }

    #[test]
    fn kart_centered_at_origin() {
        let k = kart_body([1.0, 0.5, 2.0], 0.1, 3);
        assert!(!k.positions.is_empty());
        let cx: f32 = k.positions.iter().map(|p| p[0]).sum::<f32>() / k.positions.len() as f32;
        assert!(cx.abs() < 0.1);
    }

    #[test]
    fn kart_tapers_front() {
        let k = kart_body([1.0, 0.5, 2.0], 0.1, 3);
        let front: Vec<f32> = k
            .positions
            .iter()
            .filter(|p| p[2] > 0.76)
            .map(|p| p[0].abs())
            .collect();
        let rear: Vec<f32> = k
            .positions
            .iter()
            .filter(|p| p[2] < -0.76)
            .map(|p| p[0].abs())
            .collect();
        if !front.is_empty() && !rear.is_empty() {
            let fa = front.iter().sum::<f32>() / front.len() as f32;
            let ra = rear.iter().sum::<f32>() / rear.len() as f32;
            assert!(fa < ra, "front {fa} should be narrower than rear {ra}");
        }
    }

    #[test]
    fn kart_normals_unit() {
        let k = kart_body([1.0, 0.5, 2.0], 0.1, 2);
        for n in &k.normals {
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            assert!((l - 1.0).abs() < 0.05);
        }
    }
}
