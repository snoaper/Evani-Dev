//! Rounded orchard geometry. Plant one shared trunk and crown at each root.
use super::geometry::{dimension, merge, mesh_to_data};
use evani_core::plugin::MeshData;
use evani_procedural::shapes::{blob, rock};
use std::f32::consts::TAU;

/// A deterministic clover-shaped crown. Each individual lobe keeps a smooth
/// highlight and a hanging round silhouette, even in a small tree.
pub fn orchard_tree(seed: u64, height: f32, radius: f32, detail: u32) -> [MeshData; 2] {
    let h = dimension(height);
    let r = dimension(radius);
    let seed = (seed ^ (seed >> 32)) as u32;
    let angle = (seed % 307) as f32 * 0.079;
    let mut bark = MeshData::default();
    let mut crown = MeshData::default();
    let sides = detail.clamp(6, 18);
    let spine = [
        [0.0, 0.0, 0.0, 0.164 * r],
        [-0.045 * r, 0.11 * h, 0.0, 0.122 * r],
        [-0.078 * r, 0.245 * h, 0.011 * r, 0.108 * r],
        [0.028 * r, 0.405 * h, -0.024 * r, 0.135 * r],
        [0.092 * r, 0.51 * h, 0.022 * r, 0.095 * r],
        [0.072 * r, 0.76 * h, 0.0, 0.051 * r],
    ];
    merge(&mut bark, &bough(&spine, sides));
    for i in 0..4 {
        let (s, c) = (angle + i as f32 * TAU / 4.0).sin_cos();
        let limb = [
            [-0.043 * r, h * (0.21 + 0.022 * i as f32), 0.0, r * 0.091],
            [c * r * 0.35, h * 0.355, s * r * 0.35, r * 0.079],
            [c * r * 0.53, h * 0.489, s * r * 0.53, r * 0.068],
            [c * r * 0.60, h * 0.68, s * r * 0.60, r * 0.034],
        ];
        merge(&mut bark, &bough(&limb, sides.min(10)));
    }
    let subdivision = if detail >= 15 {
        3
    } else if detail >= 9 {
        2
    } else {
        1
    };
    let mut lobe = |id: u32, at, size| {
        let m = blob(size, at, 0.043, seed.wrapping_add(id * 137), subdivision);
        merge(&mut crown, &mesh_to_data(&m));
    };
    lobe(0, [0.0, h * 0.795, 0.0], [r * 0.66, h * 0.205, r * 0.68]);
    for i in 0..8 {
        let (s, c) = (angle + (i as f32 + 0.08 * (i as f32 * 2.7).sin()) * TAU / 8.0).sin_cos();
        let k = 1.0 + 0.082 * (i as f32 * 2.46 + angle).cos();
        let spread = r * (0.636 + 0.044 * s);
        let y = h * (0.668 + 0.039 * (angle + i as f32 * 2.0).sin());
        lobe(
            i + 1,
            [c * spread, y, s * spread],
            [r * 0.377 * k, h * 0.182 * k, r * 0.381 * k],
        );
    }
    for i in 0..3 {
        let (s, c) = (angle + 0.31 + i as f32 * TAU / 3.0).sin_cos();
        lobe(
            i + 9,
            [r * 0.40 * c, h * 0.787, r * 0.40 * s],
            [r * 0.447, h * 0.18, r * 0.438],
        );
    }
    let high = crown.positions.iter().map(|p| p[1]).fold(h * 0.1, f32::max);
    for (p, n) in crown.positions.iter_mut().zip(&mut crown.normals) {
        p[1] *= h / high;
        n[1] *= high / h;
        let len = n[0].hypot(n[1]).hypot(n[2]).max(1.0e-6);
        for component in n.iter_mut() {
            *component /= len;
        }
    }
    [bark, crown]
}

/// A flared branch swept through ascending [x, y, z, radius] rings.
/// Use overlapping joints for forks and hide the open tips in the foliage.
pub fn bough(rings: &[[f32; 4]], sides: u32) -> MeshData {
    let mut data = MeshData::default();
    let sides = sides.clamp(5, 28);
    if rings.len() < 2 {
        return data;
    }
    for (row, &[x, y, z, radius]) in rings.iter().enumerate() {
        let a = rings[row.saturating_sub(1)];
        let b = rings[(row + 1).min(rings.len() - 1)];
        let dy = (b[1] - a[1]).max(0.0001);
        for i in 0..=sides {
            let t = i as f32 / sides as f32;
            let (s, c) = (TAU * t).sin_cos();
            let ny = -((b[0] - a[0]) * c + (b[2] - a[2]) * s + b[3] - a[3]) / dy;
            let len = 1.0_f32.hypot(ny);
            data.positions.push([x + c * radius, y, z + s * radius]);
            data.normals.push([c / len, ny / len, s / len]);
            data.uvs.push([t, y]);
            if row > 0 && i < sides {
                let j = (row as u32 - 1) * (sides + 1) + i;
                let k = j + sides + 1;
                data.indices
                    .extend_from_slice(&[j, k, j + 1, j + 1, k, k + 1]);
            }
        }
    }
    data
}

/// Rounded boulders with broad polished planes. The root is the contact point.
pub fn river_stone(seed: u32, size: [f32; 3]) -> MeshData {
    let mut m = rock(size.map(dimension), seed, 0.38, false);
    for v in &mut m.vertices {
        let n = [v[3], v[4], v[5]];
        let snap = |v: f32| (v * 2.3).round() / 2.3;
        let [nx, ny, nz] = n.map(|v| 0.12 * v + 0.88 * snap(v));
        let len = nx.hypot(ny).hypot(nz).max(0.001);
        v[3] = nx / len;
        v[4] = ny / len;
        v[5] = nz / len;
    }
    mesh_to_data(&m)
}

/// A curved, tapering leaf blade with a raised midrib and UVs along its length.
/// The leaf points towards +Z with its root at the origin.
pub fn blade(bend: f32, steps: u32) -> MeshData {
    let steps = steps.clamp(4, 16);
    let mut shape = MeshData::default();
    for row in 0..=steps {
        let t = row as f32 / steps as f32;
        let w = (0.105 + 0.164 * (t * 3.1).sin()) * (1.0 - t * t).sqrt().max(0.017);
        let y = t * (1.17 - bend * t);
        for i in 0..=4 {
            let f = i as f32 * 0.5 - 1.0;
            let nx = f * 0.61;
            let ny = 1.32 * t + 0.04;
            let nz = -(1.17 - 2.0 * bend * t);
            let len = nx.hypot(ny).hypot(nz).max(0.001);
            shape.positions.push([
                w * f,
                y + 0.16 * w * (1.0 - f * f),
                t * t * 0.67 + f * f * w * 0.31,
            ]);
            shape.normals.push([nx / len, ny / len, nz / len]);
            shape.uvs.push([i as f32 / 4.0, t]);
            if row > 0 && i < 4 {
                let a = (row - 1) * 5 + i;
                let b = a + 5;
                shape
                    .indices
                    .extend_from_slice(&[a, b, a + 1, b, b + 1, a + 1]);
            }
        }
    }
    let count = shape.positions.len() as u32;
    shape.positions.extend_from_within(..);
    shape.uvs.extend_from_within(..);
    let back: Vec<_> = shape
        .normals
        .iter()
        .map(|n| [-n[0], -n[1], -n[2]])
        .collect();
    shape.normals.extend(back);
    let back: Vec<_> = shape
        .indices
        .as_chunks::<3>()
        .0
        .iter()
        .flat_map(|t| [count + t[0], count + t[2], count + t[1]])
        .collect();
    shape.indices.extend(back);
    shape
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orchard_parts_keep_contact_and_height_at_both_detail_levels() {
        for detail in [6, 11] {
            let [bark, leaves] = orchard_tree(91, 4.0, 1.8, detail);
            assert!(bark.positions.iter().any(|v| v[1] == 0.0));
            let top = leaves.positions.iter().map(|p| p[1]).fold(0.0, f32::max);
            assert!((top - 4.0).abs() < 0.001);
            for mesh in [bark, leaves, blade(0.64, 9), river_stone(27, [1.0; 3])] {
                assert_eq!(mesh.uvs.len(), mesh.positions.len());
                assert_eq!(mesh.normals.len(), mesh.positions.len());
                assert!(
                    mesh.indices
                        .iter()
                        .all(|i| (*i as usize) < mesh.positions.len())
                );
                for n in mesh.normals {
                    assert!((n[0].hypot(n[1]).hypot(n[2]) - 1.0).abs() < 0.01);
                }
            }
        }
    }
}
