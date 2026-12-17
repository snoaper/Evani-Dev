use super::*;
use super::{
    paths::Routes,
    terrain::{Survey, mill, owns},
};
use evani_world_engram::uplands::ease;

/// Exercise sloped meadows, a flat abutment and a recessed stone bed.
fn ground(x: f32, z: f32) -> f32 {
    if x > 31.5 && x < 77.5 && z > 40.25 && z < 83.5 {
        return -0.08;
    }
    let descent = 5. * ease(39., 8., z);
    let wave = (x * 0.238 + z * 0.136).sin() * 0.514 + (x * 0.144 - z * 0.2).cos() * 0.546;
    descent + wave * ease(11., 20., x.abs()) * ease(33., 21., x) * ease(89., 80., z)
}

#[test]
fn the_survey_meets_the_crossing_and_does_not_span_the_void() {
    let s = Survey::new(514263, &ground);
    for x in [-9.36, -11., -12.5, 9.36, 10.25, 12.77, 16.25] {
        let landing = if x > 0. {
            0.26 * ease(16.25, 10.25, x)
        } else {
            0.
        };
        assert!(
            (s.height(x, 66.) - ground(x, 66.) - landing).abs() < 0.002,
            "landing {x}"
        );
    }
    for (x, z) in [
        (-16., 54.),
        (27., 33.),
        (13., 35.),
        (14., 21.),
        (-22., 34.),
        (33., 73.),
    ] {
        assert!(
            (s.height(x, z) - ground(x, z)).abs() < 0.013,
            "walking grade {x}, {z}"
        );
    }
    for x in [39., 57., 68., 117.] {
        for z in [-9., 3., 21., 30.7] {
            let offset = ground(x, z) - s.height(x, z);
            assert!(
                (offset - 0.058).abs() < 0.004,
                "roadbed at {x},{z} clips the road by {offset}"
            );
        }
    }
    for x in [-9., 0., 9.] {
        for z in [42.1, 66., 80.9] {
            assert!(!owns(x, z));
        }
    }
    for z in [94., 112., 190., 367.] {
        assert!((s.height(148., z) + 1.).abs() < 0.002);
    }
    for (dx, dz) in [(-1., 0.), (-0.708, 0.708), (0., 1.)] {
        let summit = (33..277)
            .map(|d| s.height(dx * d as f32, 65. + dz * d as f32))
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(summit > 51., "west/south ridge {dx} {dz} {summit}");
    }
    let seed = Survey::new(541, &ground);
    assert!((s.height(-216., 105.) - seed.height(-216., 105.)).abs() > 0.01);
}

#[test]
fn connector_surfaces_and_contacts_share_the_same_world() -> Result<(), String> {
    // WorldSpec::stream("trail") for Valdora seeds 514263 and 24.
    for seed in [0xb889_4106, 0x0e5f_7dcb] {
        check(seed)?;
    }
    Ok(())
}

fn check(seed: u32) -> Result<(), String> {
    let s = Survey::new(seed, &ground);
    let routes = Routes::new(seed);
    let mut lib = MeshLibrary::default();
    let mut parts = Vec::new();
    let mut contacts = Vec::new();
    install(&mut lib, &mut parts, seed, &ground, &mut contacts)?;
    let mut street = Vec::new();
    crate::village::street_contacts(&mut street, [55., 0., 73.]);
    assert!(contacts.ends_with(&street));
    assert!(contacts.len() > 100);
    for &[x, d, r] in &contacts {
        let z = -d;
        assert!(r.is_finite() && r > 0.);
        assert!(!mill(x, z, 0.), "mill contact {x} {z}");
        assert!(x < 36. || z > 31., "road contact {x} {z}");
        assert!(
            routes.distance(x, z) > r + 0.24,
            "center of lane obstructed at {x},{z} by {r}"
        );
    }
    let mut vertices = 0;
    let mut triangles = 0;
    let mut submitted = 0;
    let mut roots = 0;
    for m in lib.meshes() {
        vertices += m.vertices.len();
        triangles += m.indices.len() / 3;
        assert!(m.indices.iter().all(|i| (*i as usize) < m.vertices.len()));
        for &[x, y, z, nx, ny, nz] in &m.vertices {
            assert!(x.is_finite() && y.is_finite() && z.is_finite());
            assert!(
                (nx * nx + ny * ny + nz * nz - 1.).abs() < 0.002,
                "bad normal {nx} {ny} {nz}"
            );
        }
    }
    for part in &parts {
        let model = lib
            .get(part.mesh)
            .ok_or_else(|| format!("missing installed mesh {:?}", part.mesh))?;
        submitted += model.triangles();
        let [x, y, z] = part.position;
        if x != 0. || z != 0. {
            assert!(x < 36. || z > 31., "root on the circuit at {x},{z}");
            assert!(
                (s.height(x, z) - y).abs() < 0.001,
                "hovering root {x} {y} {z}"
            );
            if part.material == Mat::Wood.slot()
                && part.scale[1] > 0.61
                && model.vertices.iter().any(|v| v[1] > 1.8)
            {
                roots += 1;
                assert!(
                    contacts
                        .iter()
                        .any(|p| (x - p[0]).abs() < 0.0001 && (z + p[1]).abs() < 0.0001)
                );
            }
        }
        if part.material == Mat::Meadow.slot() {
            for tri in model.indices.as_chunks::<3>().0 {
                let [a, b, c] = tri.map(|k| model.vertices[k as usize]);
                let x = (a[0] + b[0] + c[0]) / 3.;
                let z = (a[2] + b[2] + c[2]) / 3.;
                assert!(!mill(x, z, 0.), "terrain extends across mill at {x} {z}");
            }
        }
    }
    assert!(roots > 50);
    assert!(lib.live_count() < 160);
    eprintln!(
        "{} slots, {} instances, {} contacts, {roots} wood instances, {vertices} unique vertices, {triangles} unique triangles, {submitted} submitted",
        lib.live_count(),
        parts.len(),
        contacts.len()
    );
    Ok(())
}
