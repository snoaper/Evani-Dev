use super::*;

fn inspect(batch: Batch, budget: usize) -> MeshLibrary {
    let mut lib = MeshLibrary::default();
    let parts = batch.install(&mut lib).unwrap();
    assert!(lib.live_count() <= budget);
    let mut triangles = 0;
    let mut vertices = 0;
    let mut backwards = 0;
    let mut collapsed = 0;
    for (m, part) in lib.meshes().iter().zip(parts) {
        let start = backwards;
        let zero = collapsed;
        assert!(!m.indices.is_empty());
        assert_eq!(m.indices.len() % 3, 0);
        triangles += m.triangles();
        vertices += m.vertices.len();
        for v in &m.vertices {
            assert!(v.iter().all(|x| x.is_finite()));
            let length = v[3].hypot(v[4]).hypot(v[5]);
            assert!((length - 1.).abs() < 0.001, "normal {v:?}");
        }
        for f in m.indices.as_chunks::<3>().0 {
            let mut n = [0.; 3];
            let [a, b, c] = std::array::from_fn(|i| {
                let v = m.vertices[f[i] as usize];
                n = add(n, [v[3], v[4], v[5]]);
                [v[0], v[1], v[2]]
            });
            let tri = cross(sub(b, a), sub(c, a));
            let bad = dot(n, tri) < 0.;
            let flat = dot(tri, tri) < 1e-24;
            if bad && backwards - start < 2 || flat && collapsed - zero < 2 {
                eprintln!(
                    "suspect triangle mat {} colour {:?} area {} facing {} {a:?} {b:?} {c:?}",
                    part.material,
                    part.color,
                    dot(tri, tri),
                    dot(n, tri)
                );
            }
            backwards += usize::from(bad);
            collapsed += usize::from(flat);
        }
        if backwards > start || collapsed > zero {
            eprintln!(
                "{} reversed, {} degenerate",
                backwards - start,
                collapsed - zero
            );
        }
    }
    eprintln!(
        "{} materials, {vertices} vertices, {triangles} triangles. {backwards} reversed, {collapsed} degenerate",
        lib.live_count()
    );
    assert_eq!((backwards, collapsed), (0, 0));
    lib
}

#[test]
fn body_mesh_is_valid_at_real_scale() {
    let mut b = Batch::new();
    body(&mut b, 93);
    let model = inspect(b, 100);
    let mut roof = 0_f32;
    let mut length = [0_f32; 2];
    let mut width = 0_f32;
    for v in model.meshes().iter().flat_map(|m| &m.vertices) {
        roof = roof.max(v[1]);
        width = width.max(v[0].abs());
        length[0] = length[0].min(v[2]);
        length[1] = length[1].max(v[2]);
        assert!(v[1] > 0.12);
    }
    eprintln!(
        "Height {roof}, beam {}, nose to tail {:?}",
        2. * width,
        length
    );
    assert!((1.33..1.34).contains(&roof));
    assert!((width - 1.0093).abs() < 0.001);
    assert!((4.00..4.15).contains(&(length[1] - length[0])));
    assert!(
        (1.982..2.020).contains(&length[1]),
        "exhaust should remain tucked under the valance"
    );
}

#[test]
fn wheels_spin_on_the_local_x_axis_and_touch_the_road() {
    for (i, pair) in hubs().as_chunks::<2>().0.iter().enumerate() {
        let front = i == 0;
        assert_eq!(pair[0][0], -pair[1][0]);
        assert_eq!(pair[0][2], pair[1][2]);
        assert_eq!(pair[0][2] < 0., front);
        let mut b = Batch::new();
        wheel(&mut b, front);
        let model = inspect(b, 15);
        let mut r = 0_f32;
        let mut outer = 0_f32;
        let mut tread_extent = 0_f32;
        for v in model.meshes().iter().flat_map(|m| &m.vertices) {
            r = r.max(v[1].hypot(v[2]));
            outer = outer.max(v[0]);
            if v[1].hypot(v[2]) >= pair[0][1] - 0.002 {
                tread_extent = tread_extent.max(v[0].abs());
            }
        }
        assert!((r - pair[0][1]).abs() < 1e-5);
        assert!(pair[0][0] + outer < 1.0);
        assert!(tread_extent > 0.72 * outer, "shoulder rolls off too early");
    }
}

/// Check the swept tyre envelope against the underside of the actual
/// outer wings. Steering angles are measured on both locks.
#[test]
fn tyres_clear_wheel_well_returns() {
    for hub in [hubs()[0], hubs()[2]] {
        let front = hub[2] < 0.;
        let half = if front { 0.109 } else { 0.139 };
        let lock = if front { 0.50 } else { 0. };
        for steering in [-lock, 0., lock] {
            let (s, c) = f32::sin_cos(steering);
            for j in -5..=5 {
                let x = half * j as f32 / 5.;
                for i in 0..=96 {
                    let t = PI * i as f32 / 96.;
                    let z = hub[1] * t.cos();
                    let p = add(hub, [c * x + s * z, hub[1] * t.sin(), c * z - s * x]);
                    if p[0].abs() < 0.5 {
                        continue;
                    }
                    let lip = coachwork::side(1., 0., p[2]);
                    assert!(p[1] + 0.01 < lip[1], "tyre {p:?}, return {lip:?}");
                }
            }
        }
    }
}
