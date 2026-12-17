use super::*;
use evani_render::math::{look_at, perspective, transform_point};

fn points<'a>(lib: &'a MeshLibrary, parts: &'a Parts) -> impl Iterator<Item = P> + 'a {
    parts.iter().flat_map(|m| {
        lib.get(m.mesh).unwrap().vertices.iter().map(move |v| {
            add(
                m.position,
                motion::rotate(m.rotation, std::array::from_fn(|i| v[i] * m.scale[i])),
            )
        })
    })
}

fn bounds(pts: impl Iterator<Item = P>) -> [P; 2] {
    pts.fold(
        [[f32::INFINITY; 3], [f32::NEG_INFINITY; 3]],
        |[lo, hi], p| {
            [
                std::array::from_fn(|i| lo[i].min(p[i])),
                std::array::from_fn(|i| hi[i].max(p[i])),
            ]
        },
    )
}

#[test]
fn mesh_budget_and_normals() {
    let mut lib = MeshLibrary::default();
    let w = Walker::new(&mut lib, 733).unwrap();
    let mut parts = vec![];
    w.draw(&mut parts, [0.; 3], 0., 0., 0., None);
    let [low, high] = bounds(points(&lib, &parts));
    let faces: u32 = lib.meshes().iter().map(Mesh::triangles).sum();
    let mut colours: Vec<_> = parts
        .iter()
        .map(|m| (m.material, m.color.map(f32::to_bits)))
        .collect();
    colours.sort_unstable();
    colours.dedup();
    println!(
        "height {low:?}..{high:?}, {} groups, {} pigments, {faces} tris",
        lib.live_count(),
        colours.len()
    );
    assert!(lib.live_count() <= 230);
    assert!(colours.len() <= 50);
    assert!((1.77..1.80).contains(&high[1]));
    assert!(low[1].abs() < 0.001);
    for m in lib.meshes() {
        assert!(m.indices.len().is_multiple_of(3));
        assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
        for &[x, y, z, n, u, v] in &m.vertices {
            assert!([x, y, z].iter().all(|v| v.is_finite()));
            assert!((n * n + u * u + v * v - 1.).abs() < 0.002);
        }
        check_winding(m);
    }
}

fn check_winding(m: &Mesh) {
    for tri in m.indices.as_chunks::<3>().0 {
        let [a, b, c] = tri.map(|i| m.vertices[i as usize]);
        let pos = |v: [f32; 6]| [v[0], v[1], v[2]];
        let dir = |v: [f32; 6]| [v[3], v[4], v[5]];
        let n = cross(sub(pos(b), pos(a)), sub(pos(c), pos(a)));
        let outward = add(dir(a), add(dir(b), dir(c)));
        assert!(dot(n, n) > 1e-22, "degenerate triangle at {a:?}");
        assert!(dot(n, outward) > 0., "inverted face at {a:?}");
    }
}

#[test]
fn locks_keep_their_winding_around_the_temples() {
    for seed in (0..96).chain([121, 539, 733, 2591, 1234567, u32::MAX]) {
        let mut lib = MeshLibrary::default();
        head::head(seed).install(&mut lib).unwrap();
        for m in lib.meshes() {
            check_winding(m);
        }
    }
}

#[test]
fn leap_has_reach_and_clearance() {
    // Diagnostic projection uses the same camera as the mill comparison.
    // It does not participate in building or drawing any part of the rig.
    let mut lib = MeshLibrary::default();
    let w = Walker::new(&mut lib, 733).unwrap();
    let mut parts = vec![];
    w.draw(&mut parts, [0.02, 0.46, 0.], 0., 0., 7.65, Some(0.5));
    let camera = look_at([-0.26, 1.20, 9.20], [-0.26, 0.59, 0.], [0., 1., 0.]);
    let proj = perspective(34_f32.to_radians(), 1.799, 0.05, 100.);
    let view = evani_render::math::mul(&proj, &camera);
    let frame = |p: P| {
        let [x, y, z] = transform_point(&view, p);
        [(x + 1.) * 394., (1. - y) * 219., z]
    };
    let [min, max] = bounds(points(&lib, &parts).map(frame));
    println!("Projected silhouette {min:?}..{max:?}");
    for (name, subset) in [
        ("head", &w.head),
        ("torso", &w.torso),
        ("pelvis", &w.pelvis),
        ("satchel", &w.satchel),
        ("right arm", &w.sides[0].arm),
        ("right cuff", &w.sides[0].forearm),
        ("left arm", &w.sides[1].arm),
        ("left cuff", &w.sides[1].forearm),
        ("right hand", &w.sides[0].hand),
        ("left hand", &w.sides[1].hand),
        ("right knee", &w.sides[0].calf),
        ("left knee", &w.sides[1].calf),
        ("right boot", &w.sides[0].foot),
        ("left boot", &w.sides[1].foot),
    ] {
        let local: Vec<_> = parts
            .iter()
            .copied()
            .filter(|m| subset.iter().any(|v| v.mesh == m.mesh))
            .collect();
        let [a, b] = bounds(points(&lib, &local).map(frame));
        println!(
            "{name}: {:0.1},{:0.1} to {:0.1},{:0.1}, joint {:?}",
            a[0],
            a[1],
            b[0],
            b[1],
            frame(local[0].position)
        );
    }
    // Approximate silhouette extrema on the 788 x 438 art reference.
    for (got, target) in [
        (min[0], 348.),
        (min[1], 102.),
        (max[0], 484.),
        (max[1], 236.),
    ] {
        assert!((got - target).abs() < 8.);
    }
    assert!(bounds(points(&lib, &parts))[0][1] > 0.40);
}

#[test]
fn stance_lands_with_unit_rotations_and_no_ground_penetration() {
    let mut lib = MeshLibrary::default();
    let w = Walker::new(&mut lib, 733).unwrap();
    let mut parts = vec![];
    let mut soles = vec![];
    for speed in [0., 1.4, 2.7, 5.2, 7.65] {
        let mut ground = f32::INFINITY;
        let mut peak = 0_f32;
        let mut previous = None;
        let mut step = 0_f32;
        for i in 0..=120 {
            let d = i as f32 * 3.36 / 120.;
            parts.clear();
            w.draw(&mut parts, [0.; 3], 0., d, speed, None);
            for p in &parts {
                assert!((p.rotation.iter().map(|v| v * v).sum::<f32>() - 1.).abs() < 0.001);
            }
            soles.clear();
            soles.extend(parts.iter().copied().filter(|m| {
                w.sides
                    .iter()
                    .any(|s| s.foot.iter().any(|f| f.mesh == m.mesh))
            }));
            let y = points(&lib, &soles)
                .map(|p| p[1])
                .fold(f32::INFINITY, f32::min);
            ground = ground.min(y);
            peak = peak.max(y);
            let foot = soles[0].position;
            if let Some(last) = previous {
                let v = sub(foot, last);
                step = step.max(dot(v, v).sqrt());
            }
            previous = Some(foot);
        }
        println!("speed {speed}, floor {ground}, peak {peak}, step {step}");
        assert!((-0.002..0.001).contains(&ground));
        assert!(step < 0.1);
    }
}

#[test]
fn planted_foot_stays_fixed_over_ground() {
    let mut lib = MeshLibrary::default();
    let w = Walker::new(&mut lib, 733).unwrap();
    let mut parts = vec![];
    for speed in [1.4, 5.2, 7.65] {
        let mut start = None;
        for i in -12..=12 {
            let distance = 0.022 * i as f32;
            parts.clear();
            w.draw(&mut parts, [distance, 0., 0.], 0., distance, speed, None);
            let ankle = parts
                .iter()
                .find(|m| m.mesh == w.sides[0].foot[0].mesh)
                .unwrap()
                .position;
            let delta = sub(ankle, *start.get_or_insert(ankle));
            assert!(dot(delta, delta) < 1e-8, "{delta:?}");
        }
    }
}

#[test]
fn jump_blends_into_both_strides_and_preserves_input_transform() {
    let mut lib = MeshLibrary::default();
    let w = Walker::new(&mut lib, 733).unwrap();
    let mut parts = vec![];
    let mut ground = vec![];
    let yaw = TAU * 0.25;
    for start in [0., 0.57, 1.3, 1.93, 2.52, 2.86] {
        let mut last: Parts = vec![];
        for i in 0..=120 {
            let t = i as f32 / 120.;
            let distance = start + 3.36 * t;
            parts.clear();
            w.draw(&mut parts, [0., 0., 0.], yaw, distance, 7.65, Some(t));
            if i == 0 || i == 120 {
                ground.clear();
                w.draw(&mut ground, [0.; 3], yaw, distance, 7.65, None);
                assert_eq!(parts, ground);
            }
            if i == 60 {
                let lead = parts
                    .iter()
                    .find(|m| m.mesh == w.sides[1].foot[0].mesh)
                    .unwrap();
                assert!(lead.position[2] < -0.4);
            }
            for (prev, now) in last.iter().zip(&parts) {
                let v = sub(now.position, prev.position);
                assert!(dot(v, v) < 0.12 * 0.12, "joint stepped by {v:?}");
            }
            std::mem::swap(&mut last, &mut parts);
        }
    }
}

#[test]
fn no_partial_registration_when_scene_is_full() {
    let mut lib = MeshLibrary::default();
    for _ in 0..evani_render::mesh::MAX_CUSTOM_MESHES - 20 {
        lib.try_add(Mesh::default()).unwrap();
    }
    let before = lib.revision();
    assert!(Walker::new(&mut lib, 733).is_err());
    assert_eq!(lib.revision(), before);
}

#[test]
fn leather_and_coat_stay_attached_as_they_swing() {
    let mut lib = MeshLibrary::default();
    let w = Walker::new(&mut lib, 733).unwrap();
    let mut parts = vec![];
    let mut angles = vec![];
    for frame in 0..=120 {
        let t = frame as f32 / 120.;
        parts.clear();
        w.draw(
            &mut parts,
            [0.2, 0.46 * 4. * t * (1. - t), 0.],
            0.62,
            t * 3.36,
            7.65,
            Some(t),
        );
        let joint = |group: &Parts| *parts.iter().find(|p| p.mesh == group[0].mesh).unwrap();
        let hip = joint(&w.pelvis);
        let bag = joint(&w.satchel);
        let strap = joint(&w.cinch);
        let hem = joint(&w.skirts);
        let check_anchor = |base: MeshInstance, child: MeshInstance, offset: P| {
            let actual = sub(child.position, base.position);
            let error = sub(actual, motion::rotate(base.rotation, offset));
            assert!(dot(error, error) < 1e-10);
        };
        check_anchor(hip, bag, [-0.112, 0.083, 0.153]);
        check_anchor(hip, hem, [-0.124, 0.154, 0.]);
        check_anchor(bag, strap, [-0.088, -0.076, 0.054]);
        let pitch = |base: MeshInstance, child: MeshInstance| {
            let axis = motion::rotate(base.rotation, [1., 0., 0.]);
            let vertical = motion::rotate(child.rotation, [0., -1., 0.]);
            dot(axis, vertical)
        };
        angles.push([pitch(hip, bag), pitch(bag, strap), pitch(hip, hem)]);
    }
    let [lo, hi] = bounds(angles.iter().copied());
    println!("Relative swing {lo:?} to {hi:?}");
    assert!(hi[0] - lo[0] > 0.4 && hi[1] - lo[1] > 0.25 && hi[2] - lo[2] > 0.18);
    for pair in angles.windows(2) {
        let delta = sub(pair[1], pair[0]);
        assert!(dot(delta, delta) < 0.02);
    }
}

#[test]
fn suspended_gear_settles_without_moving_a_planted_boot() {
    let mut lib = MeshLibrary::default();
    let w = Walker::new(&mut lib, 733).unwrap();
    let bag = w.satchel[0].mesh;
    let mut max_angle = 0f32;
    for stride in 0..96 {
        let mut last = None::<[f32; 4]>;
        for tick in 24..=37 {
            let flight = (tick as f32 * 13. / 60.) / 7.12;
            let gear = if tick < 27 {
                flight
            } else {
                27. * 13. / 60. / 7.12 + (tick - 27) as f32 * 1.72 / 60.
            };
            let phases = [(tick < 27).then_some(flight), (gear < 1.).then_some(gear)];
            let distance = (stride as f32 / 96.) * 3.1 + tick as f32 * 7.65 / 60.;
            let mut out = vec![];
            w.draw_motion(&mut out, [0.; 3], 0., distance, 7.65, phases);
            let q = out.iter().find(|p| p.mesh == bag).unwrap().rotation;
            if let Some(old) = last {
                let dot = old.iter().zip(q).map(|(a, b)| a * b).sum::<f32>();
                max_angle = max_angle.max(2. * dot.abs().min(1.).acos());
            }
            last = Some(q);
            if tick == 27 {
                let mut plant = vec![];
                w.draw(&mut plant, [0.; 3], 0., distance, 7.65, None);
                assert_eq!(out.last(), plant.last());
            }
        }
    }
    println!(
        "GEAR maximum rotation across landing {:.2} degrees",
        max_angle.to_degrees()
    );
    assert!(max_angle.to_degrees() < 18.);
}
