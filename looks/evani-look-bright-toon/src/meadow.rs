//! Procedural ground-cover meshes for the optional geometry part of Bright Toon.
use evani_core::plugin::MeshData;
use std::f32::consts::TAU;

/// Tessellate a height function between two XZ points. Every vertex carries a
/// metre-based UV and an analytic central-difference normal. A shared height
/// function can therefore also define the game's walk surface and trail.
pub fn hillside(
    min: [f32; 2],
    max: [f32; 2],
    cells: [u32; 2],
    height: impl Fn(f32, f32) -> f32,
) -> MeshData {
    let [nx, nz] = cells.map(|n| n.clamp(1, 384));
    let mut m = MeshData::default();
    for j in 0..=nz {
        for i in 0..=nx {
            let x = min[0] + (max[0] - min[0]) * i as f32 / nx as f32;
            let z = min[1] + (max[1] - min[1]) * j as f32 / nz as f32;
            let dx = height(x - 0.045, z) - height(x + 0.045, z);
            let dz = height(x, z - 0.045) - height(x, z + 0.045);
            let len = dx.hypot(dz).hypot(0.09);
            m.positions.push([x, height(x, z), z]);
            m.normals.push([dx / len, 0.09 / len, dz / len]);
            m.uvs.push([x, z]);
            if i < nx && j < nz {
                let a = j * (nx + 1) + i;
                let b = a + nx + 1;
                m.indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
            }
        }
    }
    m
}

/// Follow an undulating surface across the full width of a curved trail.
/// Narrow triangles on the cross slope prevent a ribbon cutting into the hill.
pub fn trail(
    points: &[[f32; 3]],
    width: f32,
    steps: u32,
    height: impl Fn(f32, f32) -> f32,
) -> MeshData {
    let edge = super::geometry::path_ribbon(points, width, steps);
    let mut data = MeshData::default();
    let across = 8;
    for (i, pair) in edge.positions.as_chunks::<2>().0.iter().enumerate() {
        for j in 0..=across {
            let t = j as f32 / across as f32;
            let x = pair[0][0] + t * (pair[1][0] - pair[0][0]);
            let z = pair[0][2] + t * (pair[1][2] - pair[0][2]);
            let dx = height(x - 0.04, z) - height(x + 0.04, z);
            let dz = height(x, z - 0.04) - height(x, z + 0.04);
            let len = dx.hypot(dz).hypot(0.08);
            data.positions.push([x, height(x, z) + 0.029, z]);
            data.normals.push([dx / len, 0.08 / len, dz / len]);
            data.uvs.push([t, edge.uvs[i * 2][1]]);
            if j < across && i > 0 {
                let a = (i as u32 - 1) * (across + 1) + j;
                let b = a + across + 1;
                data.indices
                    .extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
            }
        }
    }
    data
}

/// Batch grass into one mesh. A root stores its world position and blade
/// height in metres. Only the supplied roots grow blades, keeping paths bare.
pub fn grass_clumps(roots: &[[f32; 4]], seed: u32) -> MeshData {
    let mut m = MeshData::default();
    for (i, &[x, y, z, h]) in roots.iter().enumerate() {
        let angle =
            ((i as u32).wrapping_mul(2654435761).wrapping_add(seed) >> 16) as f32 * TAU / 65535.0;
        for j in 0..3 {
            let (s, c) = (angle + j as f32 * 2.094395).sin_cos();
            let height = h * (0.78 + 0.17 * j as f32);
            let pos = [x + s * h * 0.14, y - 0.017, z + c * h * 0.14];
            let base = m.positions.len() as u32;
            for [u, v] in [
                [-0.175, 0.0],
                [0.175, 0.0],
                [0.12, 0.61],
                [-0.09, 0.61],
                [0.0, 1.0],
            ] {
                let bend = 0.46 * height * v * v;
                m.positions.push([
                    pos[0] + u * height * c + s * bend,
                    pos[1] + v * height,
                    pos[2] - u * height * s + c * bend,
                ]);
                m.uvs.push([u + 0.5, v]);
                m.normals.push([s * 0.6, 0.8, c * 0.6]);
            }
            for [a, b, c] in [[0, 1, 2], [0, 2, 3], [3, 2, 4]] {
                m.indices.extend_from_slice(&[
                    base + a,
                    base + b,
                    base + c,
                    base + c,
                    base + b,
                    base + a,
                ]);
            }
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slope_and_trail_keep_the_same_height_and_normals() {
        let slope = |x: f32, z: f32| 0.02 * x * x + 0.21 * z;
        let hill = hillside([-4.0, 0.0], [6.0, 10.0], [20, 20], slope);
        let path = trail(
            &[[1.0, 0.0, 1.0], [0.2, 0.0, 4.0], [2.5, 0.0, 8.0]],
            1.8,
            12,
            slope,
        );
        for (m, offset) in [(&hill, 0.0), (&path, 0.029)] {
            assert!(m.indices.iter().all(|i| (*i as usize) < m.positions.len()));
            for (p, n) in m.positions.iter().zip(&m.normals) {
                assert!((p[1] - slope(p[0], p[2]) - offset).abs() < 0.0001);
                assert!(n[1] > 0.0);
                assert!((n[0].hypot(n[1]).hypot(n[2]) - 1.0).abs() < 0.001);
            }
        }
    }
}
