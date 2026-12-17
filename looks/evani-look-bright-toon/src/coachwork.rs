//! Bodywork and turned details. Coordinates are in metres. The section axis
//! runs from tail to nose (+Z), or from foot to crown (+Y) for vertical forms.
use super::{build, render_mesh, turned};
use evani_render::mesh::Mesh;
use std::f32::consts::TAU;

type Station = [f32; 5];

// Monotonic cubic widths avoid the pinched highlights of piecewise-linear
// sections and keep tight lip radii from overshooting at either end.
fn station(curve: &[Station], i: usize, t: f32) -> Station {
    let a = curve[i];
    let b = curve[i + 1];
    let before = curve[i.saturating_sub(1)];
    let after = curve[(i + 2).min(curve.len() - 1)];
    let slope = |l: f32, r: f32| {
        if l * r > 0.0 {
            2.0 * l * r / (l + r)
        } else {
            0.0
        }
    };
    std::array::from_fn(|j| {
        let v = b[j] - a[j];
        let m = if i == 0 {
            v
        } else {
            slope(a[j] - before[j], v)
        };
        let n = if i + 2 == curve.len() {
            v
        } else {
            slope(v, after[j] - b[j])
        };
        a[j] + t * (m + t * (3.0 * v - 2.0 * m - n + t * (m + n - 2.0 * v)))
    })
}

/// Loft a closed skin from [axis, centre X, centre Y (or Z), half width,
/// half height (or depth)]. A roundness exponent of 2 gives an ellipse.
pub fn loft(curve: &[Station], exponent: f32, upright: bool) -> Mesh {
    if curve.len() < 2 {
        return Mesh::default();
    }
    const SIDES: usize = 96;
    const STEPS: usize = 7;
    let rows = (curve.len() - 1) * STEPS;
    let mut pos = Vec::with_capacity((rows + 1) * SIDES + 2);
    let mut idx = Vec::with_capacity((rows + 1) * SIDES * 6);
    let place = |x: f32, y: f32, z: f32| if upright { [x, z, -y] } else { [x, y, z] };
    let section: [[f32; 2]; SIDES] = std::array::from_fn(|i| {
        let (s, c) = (TAU * i as f32 / SIDES as f32).sin_cos();
        let k = (c.abs().powf(exponent) + s.abs().powf(exponent)).powf(-1.0 / exponent);
        [k * c, k * s]
    });
    for j in 0..=rows {
        let k = (j / STEPS).min(curve.len() - 2);
        let [z, x, y, w, h] = station(curve, k, (j - k * STEPS) as f32 / STEPS as f32);
        let y = if upright { -y } else { y };
        for (i, [u, v]) in section.iter().copied().enumerate() {
            pos.push(place(x + w * u, y + h * v, z));
            let a = (j * SIDES + i) as u32;
            let b = (j * SIDES + (i + 1) % SIDES) as u32;
            let c = a + SIDES as u32;
            let d = b + SIDES as u32;
            if j < rows {
                idx.extend([a, b, c, b, d, c]);
            }
        }
    }
    for (row, [z, x, y, _, _]) in [(0, curve[0]), (rows, curve[curve.len() - 1])] {
        let pole = pos.len() as u32;
        pos.push(if upright { [x, z, y] } else { [x, y, z] });
        for i in 0..SIDES {
            let a = (row * SIDES + i) as u32;
            let b = (row * SIDES + (i + 1) % SIDES) as u32;
            idx.extend(if row == 0 { [pole, b, a] } else { [pole, a, b] });
        }
    }
    render_mesh(build(pos, idx))
}

/// A closed, hollow section on the axle (+Y), with exterior radii
/// specified in ascending axial order and the return along the bore.
pub fn barrel(profile: &[[f32; 2]]) -> Mesh {
    render_mesh(turned(profile, 112))
}

/// Crown, shoulders, rounded tread lands and the two deep circumferential
/// rain channels are all on one connected skin. Axial width and outside
/// diameter are one, so each axle can take a different wheel size.
pub fn slick() -> Mesh {
    let half = [
        [0.5000, 0.0],
        [0.4998, 0.067],
        [0.4990, 0.119],
        [0.4985, 0.139],
        [0.4970, 0.145],
        [0.4930, 0.148],
        [0.4790, 0.150],
        [0.4710, 0.153],
        [0.4690, 0.159],
        [0.4690, 0.168],
        [0.4720, 0.173],
        [0.4920, 0.176],
        [0.4960, 0.179],
        [0.4970, 0.184],
        [0.4969, 0.224],
        [0.4960, 0.309],
        [0.4940, 0.350],
        [0.4910, 0.375],
        [0.4840, 0.405],
        [0.4740, 0.432],
        [0.4610, 0.455],
        [0.4470, 0.471],
        [0.4260, 0.486],
        [0.4020, 0.496],
        [0.3780, 0.500],
        [0.3550, 0.498],
        [0.3420, 0.495],
        [0.3390, 0.490],
        [0.3350, 0.489],
        [0.3300, 0.493],
        [0.3210, 0.494],
        [0.3060, 0.487],
        [0.2960, 0.473],
        [0.2930, 0.447],
        [0.2930, 0.0],
    ];
    let mut rings = half.to_vec();
    rings.extend(half[1..half.len() - 1].iter().rev().map(|&[r, d]| [r, -d]));
    barrel(&rings)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coachwork_has_outward_normals_and_no_unwelded_edges() {
        let lofted = loft(
            &[
                [-1., 0., 0., 0.3, 0.2],
                [0., 0., 0., 0.7, 0.4],
                [1., 0., 0., 0.3, 0.2],
            ],
            3.8,
            false,
        );
        assert!(lofted.vertices[96 * 7][3] > 0.999);
        for mesh in [lofted, slick()] {
            let mut edges = std::collections::BTreeMap::new();
            for tri in mesh.indices.as_chunks::<3>().0 {
                for i in 0..3 {
                    let a = tri[i];
                    let b = tri[(i + 1) % 3];
                    *edges.entry((a.min(b), a.max(b))).or_insert(0_u32) += 1;
                }
            }
            assert!(edges.values().all(|n| *n == 2));
            assert!(
                mesh.vertices
                    .iter()
                    .all(|v| (v[3].hypot(v[4]).hypot(v[5]) - 1.).abs() < 0.001)
            );
        }
    }
}
