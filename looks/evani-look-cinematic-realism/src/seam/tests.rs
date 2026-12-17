use super::*;

fn field(x: f32, z: f32) -> f32 {
    5. + ((x - EAST) * 0.079).cos() * 3.2 + (z * 0.118).sin() * 2.49 + 0.001 * x
}
fn plate(b: &mut Batch, y: f32) {
    b.quad(
        Mat::Meadow,
        0x899957,
        [-226., y, -297.],
        [-226., y, 236.],
        [277., y, 236.],
        [277., y, -297.],
    );
}

fn inspect(lib: &MeshLibrary, parts: &Parts, field: Field<'_>) {
    let mut spans: [Vec<(f32, f32)>; 4] = std::array::from_fn(|_| vec![]);
    let edges = [
        (0, WEST, NORTH, SOUTH),
        (0, EAST, NORTH, SOUTH),
        (2, NORTH, WEST, EAST),
        (2, SOUTH, WEST, EAST),
    ];
    let mut seen = BTreeMap::new();
    let mut lip = 0;
    for part in parts {
        if part.material == Mat::Sky.slot() {
            continue;
        }
        let m = lib.get(part.mesh).unwrap();
        let pose = Pose::of(part);
        let bounds = seen
            .entry(part.mesh.0)
            .or_insert_with(|| Bounds::of(m))
            .at(pose);
        if !bounds.touches() {
            continue;
        }
        if !pose.simple
            || ![Mat::Meadow.slot(), Mat::Rock.slot(), Mat::Plaster.slot()].contains(&part.material)
        {
            assert!(!bounds.crosses(), "off-map object {bounds:?}");
            continue;
        }
        let world = |id: u32| {
            let v = m.vertices[id as usize];
            pose.point([v[0], v[1], v[2]])
        };
        for tri in m.indices.as_chunks::<3>().0 {
            let v = tri.map(world);
            for p in v {
                assert!(edge(p[0], p[2]) >= -0.00005, "geometry escaped at {p:?}");
            }
            if v.iter().all(|p| p[0] == EAST && p[2].abs() < 11.01) {
                lip += 1;
                continue;
            }
            if v.iter().all(|p| edge(p[0], p[2]) > 0.) {
                continue;
            }
            for (j, &(axis, edge, _, _)) in edges.iter().enumerate() {
                for i in 0..3 {
                    let a = v[i];
                    let b = v[(i + 1) % 3];
                    if a[axis] != edge || b[axis] != edge || a[2 - axis] == b[2 - axis] {
                        continue;
                    }
                    for [x, y, z] in [a, b] {
                        let expect = boundary(x, z, field, true);
                        assert!(
                            (y - expect).abs() < 0.00013,
                            "knot ({x},{y},{z}) wanted {expect}"
                        );
                    }
                    let (u, w) = (a[2 - axis], b[2 - axis]);
                    let (lo, hi) = (u.min(w), u.max(w));
                    assert!(
                        hi <= lo.floor() + 1.0001,
                        "skipped knot between {lo} and {hi}"
                    );
                    spans[j].push((lo, hi));
                }
            }
        }
    }
    for (j, segments) in spans.iter_mut().enumerate() {
        let (_, _, start, end) = edges[j];
        segments.sort_by(|a, b| a.0.total_cmp(&b.0));
        let total: f32 = segments.iter().map(|(a, b)| b - a).sum();
        let mut last = start;
        for &(lo, hi) in segments.iter() {
            assert!(lo <= last + 0.00025, "open edge {j} gap [{last},{lo}]");
            last = last.max(hi);
        }
        assert!(
            (last - end).abs() < 0.00025,
            "edge {j} ended at {last}, wanted {end}"
        );
        println!(
            "edge {j}: {} intervals, {start}..{end}, submitted edge length={total:.1}",
            segments.len()
        );
    }
    assert!(lip > 0);
}

#[test]
fn clip_giant_surface_and_keep_every_metre_of_all_four_edges() {
    let mut b = Batch::new();
    plate(&mut b, 11.67);
    let mut lib = MeshLibrary::default();
    let mut parts = b.install(&mut lib).unwrap();
    join(&mut lib, &mut parts, &field).unwrap();
    inspect(&lib, &parts, &field);
    let mesh = lib.get(parts[0].mesh).unwrap();
    for &[x, y, z, nx, ny, nz] in &mesh.vertices {
        if x >= 160. && z.abs() <= 3.5 && x < EAST {
            assert!(y <= 4.98);
        }
        if weight(x, z) == 0. && road(x, z) == 0. {
            assert!((y - 11.67).abs() < 1e-4);
        }
        assert!((nx * nx + ny * ny + nz * nz - 1.).abs() < 1e-4);
    }
    for i in 0..241 {
        let x = 160. + 31.995 * i as f32 / 240.;
        let mut rays = [([0., -1., 0.], f32::INFINITY, u32::MAX)];
        let z = 3.499 * (i as f32 * 0.73).sin();
        probe_scene(&lib, &parts, [0.; 3], [x, 25., z], &mut rays);
        assert!(rays[0].1.is_finite() && 25. - rays[0].1 <= 4.98);
    }
}

#[test]
fn sky_and_core_remain_identical_and_whole_instances_follow_the_grade() {
    let mut lib = MeshLibrary::default();
    let sky = crate::assembly::sky(&mut lib).unwrap();
    let mut b = Batch::new();
    b.block(Mat::Wood, 0x641937, [3., 1., -5.], [1., 2., 1.], 0.);
    for x in [-203., -191.9, -181., 0., 170., 191.9, 204.] {
        b.grove(27, [x, 7., 41.], 0.7, [1., 1.3, 1.], 0xffffff, |tree| {
            tree.block(Mat::Wood, 0x564738, [0., 1., 0.], [0.12, 2., 0.12], 0.);
            tree.block(Mat::Leaf, 0x328129, [0., 3., 0.], [2., 2., 1.5], 0.);
        });
    }
    let mut parts = b.install(&mut lib).unwrap();
    let core = parts[0];
    parts.push(sky);
    let before = lib.revision();
    join(&mut lib, &mut parts, &field).unwrap();
    assert_eq!(lib.revision(), before);
    assert_eq!(parts[0], core);
    assert_eq!(*parts.last().unwrap(), sky);
    assert_eq!(parts.len(), 8);
    for p in &parts[1..7] {
        let [x, y, z] = p.position;
        assert!(x.abs() <= 181.);
        assert_eq!(y, grade(x, z, 7., &field));
    }
}

#[test]
fn a_shared_transformed_field_gets_one_cut_for_each_pose() {
    let mut b = Batch::new();
    b.quad(
        Mat::Meadow,
        0x456148,
        [-40., 0., -40.],
        [-40., 0., 40.],
        [40., 0., 40.],
        [40., 0., -40.],
    );
    let mut lib = MeshLibrary::default();
    let core = b.install(&mut lib).unwrap()[0];
    let mut shift = core;
    shift.position = [185., 6., -141.];
    shift.scale = [0.89, 1., 1.12];
    shift.rotation = evani_render::math::quat_axis_angle([0., 1., 0.], 0.428);
    let mut parts = vec![core, shift, shift];
    let stored = lib.get(core.mesh).unwrap().clone();
    join(&mut lib, &mut parts, &field).unwrap();
    assert_eq!(lib.live_count(), 2);
    assert_eq!(lib.get(core.mesh), Some(&stored));
    assert_ne!(parts[1].mesh, core.mesh);
    assert_eq!(parts[1].mesh, parts[2].mesh);
    for &[x, _, z, ..] in &lib.get(parts[1].mesh).unwrap().vertices {
        assert!(edge(x, z) >= 0.);
    }
}

#[test]
fn installed_district_edges_share_the_expanse_field() {
    let seed = 514263u32;
    let stream = |s: &str| {
        s.bytes().fold(seed ^ 0x811c9dc5, |k, v| {
            (k ^ u32::from(v)).wrapping_mul(16777619)
        })
    };
    let mut lib = MeshLibrary::default();
    let mut parts = vec![crate::assembly::sky(&mut lib).unwrap()];
    let mut trunks = vec![];
    let land = evani_world_engram::uplands::Country::new(seed, &|x, z| 0.044 * x + 0.03 * z);
    let terrain = |x: f32, z: f32| {
        if x <= -48. && z <= 16. {
            16. + land.height(x, -z)
        } else if x >= 36. && z <= 28. {
            5.
        } else {
            0.
        }
    };
    let _ = crate::connections::install_surveyed(
        &mut lib,
        &mut parts,
        stream("trail"),
        &terrain,
        &mut trunks,
    )
    .unwrap();
    let mut a = Batch::new();
    crate::overlook::build_plan(&mut a, &land, &mut trunks);
    crate::assembly::install_batch(&mut lib, &mut parts, a, [0., 16., 0.]).unwrap();
    let mut b = Batch::new();
    crate::bend::build_east(&mut b, stream("pass"), &terrain);
    crate::bend::build_north(&mut b, stream("pass"));
    crate::assembly::install_batch(&mut lib, &mut parts, b, [60., 5., -14.]).unwrap();
    let world = evani_world_engram::expanse::Expanse::new(seed);
    let field = |x: f32, z: f32| 5. + world.sample((x - EAST) as f64, z as f64).height;
    let count = |lib: &MeshLibrary| lib.meshes().iter().map(|m| m.vertices.len()).sum::<usize>();
    assert_eq!(footings(&lib, &parts, &field).len(), 4);
    let original = (parts.len(), lib.live_count(), count(&lib));
    let started = std::time::Instant::now();
    join(&mut lib, &mut parts, &field).unwrap();
    println!(
        "join {:?} -> {:?} in {:?}",
        original,
        (parts.len(), lib.live_count(), count(&lib)),
        started.elapsed()
    );
    inspect(&lib, &parts, &field);
    assert!(count(&lib) < original.2);
}

#[test]
fn sloping_rock_reaches_the_edge_and_water_buries_its_end() {
    let mut batch = Batch::new();
    for mat in [Mat::Rock, Mat::Water] {
        let rise = if mat == Mat::Rock { 2.1 } else { 0. };
        batch.quad(
            mat,
            0xab9a84,
            [181., 0., 12.4],
            [181., 0., 26.2],
            [207., rise, 26.2],
            [207., rise, 12.4],
        );
    }
    let mut lib = MeshLibrary::default();
    let mut parts = batch.install(&mut lib).unwrap();
    join(&mut lib, &mut parts, &field).unwrap();
    let mut count = 0;
    for p in &parts {
        for &[x, y, z, ..] in &lib.get(p.mesh).unwrap().vertices {
            assert!(x <= EAST);
            if p.material == Mat::Water.slot() {
                assert!(x <= EAST - 5. && y <= 0.);
            } else if x == EAST {
                assert!((y - boundary(x, z, &field, false)).abs() < 0.0001);
                count += 1;
            }
        }
    }
    assert!(count >= 14);
}
