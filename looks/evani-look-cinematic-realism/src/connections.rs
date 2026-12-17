//! The saddle and orchards between Cambria, the mill and Bell Yard. The
//! terrain is surveyed once. Paths, root collars and dry walls read the
//! very same triangles, including where the ground falls across a slope.
use crate::atelier::*;

#[cfg(feature = "sculpt")]
mod paths;
#[cfg(feature = "sculpt")]
mod stone;
#[cfg(feature = "sculpt")]
mod terrain;
#[cfg(all(test, feature = "sculpt"))]
mod tests;
#[cfg(feature = "sculpt")]
mod woods;

#[cfg(feature = "sculpt")]
pub fn connectors(batch: &mut Batch, seed: u32, ground: &dyn Fn(f32, f32) -> f32) {
    with_contacts(batch, seed, ground, &mut Vec::new());
}

/// Contact coordinates match Country::groves [east, north, radius]. Include
/// the walking clearance once, at the same time as the corresponding object.
#[cfg(feature = "sculpt")]
pub fn with_contacts(
    batch: &mut Batch,
    seed: u32,
    ground: &dyn Fn(f32, f32) -> f32,
    contacts: &mut Vec<P>,
) {
    let survey = terrain::Survey::new(seed, ground);
    let routes = paths::Routes::new(seed);
    survey.emit(batch, &routes);
    paths::lanes(batch, &survey, &routes, contacts);
    woods::populate(batch, &survey, &routes, contacts);
}

/// Install in world coordinates before the market, mill and circuit. Defer
/// publishing contacts until every surface and prototype has installed.
#[cfg(feature = "sculpt")]
pub fn install(
    lib: &mut MeshLibrary,
    out: &mut Parts,
    seed: u32,
    ground: &dyn Fn(f32, f32) -> f32,
    trunks: &mut Vec<P>,
) -> Result<(), String> {
    install_surveyed(lib, out, seed, ground, trunks).map(|_| ())
}

#[cfg(feature = "sculpt")]
pub struct DistrictGround {
    grade: terrain::Survey,
    lanes: paths::Routes,
}
#[cfg(feature = "sculpt")]
impl DistrictGround {
    /// Sample the fitted centrelines, including the junction and orchard forks.
    pub fn path_edge(&self, x: f32, z: f32) -> f32 {
        if !(-40. ..58.).contains(&x) || !(-10. ..83.).contains(&z) {
            return 4.;
        }
        self.lanes.edge(x, z)
    }
    /// Height and walking-lane distance in metres, within the emitted patch.
    pub fn sample(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        if !(-400. ..=148.).contains(&x)
            || !(-93. ..=380.).contains(&z)
            || !terrain::owns(x, z)
            || terrain::market(x, z, 0.)
        {
            return None;
        }
        let d = self.path_edge(x, z) + 1.;
        Some((self.grade.height(x, z), d))
    }
}
#[cfg(feature = "sculpt")]
pub fn install_surveyed(
    lib: &mut MeshLibrary,
    out: &mut Parts,
    seed: u32,
    ground: &dyn Fn(f32, f32) -> f32,
    trunks: &mut Vec<P>,
) -> Result<DistrictGround, String> {
    let mut batch = Batch::new();
    let mut contacts = Vec::new();
    let grade = terrain::Survey::new(seed, ground);
    let lanes = paths::Routes::new(seed);
    grade.emit(&mut batch, &lanes);
    paths::lanes(&mut batch, &grade, &lanes, &mut contacts);
    woods::populate(&mut batch, &grade, &lanes, &mut contacts);
    out.extend(batch.install(lib)?);
    crate::village::street_contacts(&mut contacts, [55., 0., 73.]);
    trunks.extend(contacts);
    Ok(DistrictGround { grade, lanes })
}

#[cfg(feature = "sculpt")]
fn stream(seed: u32, domain: u32) -> Rng {
    let a = (seed ^ domain.wrapping_mul(0x9e3779b9)).wrapping_mul(0x85ebca6b);
    Rng((a ^ (a >> 16)).wrapping_mul(0xc2b2ae35))
}

#[cfg(feature = "sculpt")]
const UP: P = [0., 1., 0.];

#[cfg(not(feature = "sculpt"))]
pub fn connectors(batch: &mut Batch, seed: u32, ground: &dyn Fn(f32, f32) -> f32) {
    // Leave the mill void open and step down to the road lake.
    let mut rng = Rng(seed);
    let bounds: [[f32; 4]; 6] = [
        [-48., 36., 16., 42.],
        [-48., -9.36, 42., 126.],
        [9.36, 36., 42., 126.],
        [36., 148., -17.15, 126.],
        [55.67, 148., -93., -17.15],
        [-9.36, 9.36, 81., 126.],
    ];
    for [left, right, start, end] in bounds {
        let mut mesh = Mesh::default();
        let nx = ((right - left) / 0.55).ceil() as u32;
        let nz = ((end - start) / 0.55).ceil() as u32;
        let y = |x: f32, z: f32| {
            let h = ground(x, z);
            let rise = if (9.36..18.).contains(&x) && z >= 42. {
                0.26 * (1. - ((x - 10.) / 6.).clamp(0., 1.))
            } else {
                0.
            };
            let shoulder = if x > 36. && z <= 31. { -0.058 } else { 0. };
            h + rise + shoulder
        };
        for j in 0..=nz {
            for i in 0..=nx {
                let x = left + (right - left) * i as f32 / nx as f32;
                let z = start + (end - start) * j as f32 / nz as f32;
                let [u, v, w] = unit([
                    y(x - 0.15, z) - y(x + 0.15, z),
                    0.3,
                    y(x, z - 0.15) - y(x, z + 0.15),
                ]);
                mesh.vertices.push([x, y(x, z), z, u, v, w]);
                if i < nx && j < nz {
                    let a = j * (nx + 1) + i;
                    let b = a + nx + 1;
                    mesh.indices.extend([a, b, a + 1, a + 1, b, b + 1]);
                }
            }
        }
        batch.put(Mat::Meadow, 0x797548, mesh);
    }
    {
        for j in -123..40 {
            for i in -120..90 {
                let a = |i: i32, j: i32| {
                    let x = i as f32 * 0.4;
                    let z = j as f32 * 0.4;
                    [x, ground(x, z), z]
                };
                batch.quad(
                    Mat::Meadow,
                    0x82804e,
                    a(i, j),
                    a(i, j + 1),
                    a(i + 1, j + 1),
                    a(i + 1, j),
                );
            }
        }
        for sign in [-1., 1.] {
            let y = if sign > 0. { 0.26 } else { 0.0 };
            batch.block(
                Mat::Wood,
                0x604737,
                [5.61 * sign, y - 0.25, 66.],
                [8.78, 0.5, 3.10],
                0.,
            );
        }
    }
    let east: &[[f32; 2]; 8] = &[
        [0., 0.],
        [2.5, -4.],
        [12., -4.],
        [18., -3.1],
        [27., -5.],
        [36., -4.],
        [46., -4.],
        [56.5, -5.],
    ];
    let north = &[
        [55., -4.],
        [47., 4.],
        [41., 11.],
        [36., 20.],
        [30., 27.],
        [22., 32.],
        [9., 34.],
        [-5., 34.],
        [-13., 36.],
        [-16., 43.],
        [-16., 53.],
        [-14., 62.],
        [-10.15, 66.],
    ];
    let village = &[[10., 66.], [17., 66.2], [24., 69.], [33.5, 73.]];
    for (n, nodes) in [east.as_slice(), north.as_slice(), village.as_slice()]
        .into_iter()
        .enumerate()
    {
        let mut m = Mesh::default();
        for (i, pair) in nodes.windows(2).enumerate() {
            let [ax, az] = pair[0];
            let [bx, bz] = pair[1];
            let angle = (bx - ax).atan2(bz - az);
            let (s, c) = angle.sin_cos();
            let steps = ((ax - bx).hypot(az - bz) * 6.).ceil() as u32;
            for step in 0..=steps {
                if i > 0 && step == 0 {
                    continue;
                }
                let f = step as f32 / steps as f32;
                let at = |side: f32| {
                    let x = ax + (bx - ax) * f + c * side;
                    let z = az + (bz - az) * f - s * side;
                    let y = ground(x, z)
                        + 0.033
                        + if n == 2 {
                            0.27 * (1. - ((x - 10.) / 6.).clamp(0., 1.))
                        } else {
                            0.
                        };
                    [x, y, z]
                };
                let idx = m.vertices.len() as u32;
                for k in 0..5 {
                    let [x, y, z] = at((2. - k as f32) * 0.396);
                    m.vertices.push([x, y, z, 0., 1., 0.]);
                    if idx > 0 && k > 0 {
                        let j = idx + k;
                        m.indices.extend([j - 6, j - 5, j - 1, j - 5, j, j - 1]);
                    }
                }
                if step % 5 == 1 && !(n == 0 && i < 2) {
                    for sign in [-1., 1.] {
                        let [x, y, z] = at(sign * rng.range(0.75, 1.23));
                        let d = rng.range(0.04, 0.21);
                        batch.ellipsoid(
                            Mat::Rock,
                            0x978672,
                            [x, y - 0.03, z],
                            [d, 0.54 * d, d * 0.8],
                            10,
                        );
                    }
                }
            }
        }
        batch.put(Mat::Meadow, 0x9d845e, m);
    }
    for (x, z, dx, dz) in [
        (7., -4., 1., 0.),
        (44., 1., -0.6, 0.8),
        (-15., 40., 0., 1.),
        (20., 69., 1., 0.),
    ] {
        let y = ground(x, z);
        batch.block(
            Mat::Wood,
            0x705238,
            [x, y + 0.85, z],
            [0.136, 1.75, 0.135],
            0.014,
        );
        batch.beam(
            Mat::Wood,
            0x906843,
            [x - dx * 0.36, y + 1.53, z - dz * 0.36],
            [x + dx * 0.61, y + 1.53, z + dz * 0.61],
            0.095,
            0.22,
        );
    }
}
