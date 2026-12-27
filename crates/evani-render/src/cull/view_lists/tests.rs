use super::*;
use crate::{mesh, world::View};
use evani_core::camera::CameraPose;

fn world() -> World {
    let mut w = World::new();
    w.insert_resource(CullStats::default());
    w
}
fn camera(x: f32) -> CameraPose {
    CameraPose {
        eye: [x, 0., 0.],
        target: [x, 0., -1.],
        up: [0., 1., 0.],
        fov_y_deg: 90.,
    }
}
fn item(id: usize, mesh: MeshId, p: [f32; 3]) -> MeshInstance {
    MeshInstance {
        color: [id as f32, 0.2, 0.4, 1.],
        ..MeshInstance::new(mesh, p)
    }
}

fn expand(ranges: &[Run], buffer: &[InstanceRaw]) -> Vec<(usize, InstanceRaw)> {
    let mut unique = vec![false; buffer.len()];
    let mut results = vec![];
    for run in ranges {
        assert!(!run.instances.is_empty());
        for i in run.instances.clone() {
            assert!(
                !std::mem::replace(&mut unique[i as usize], true),
                "duplicate instance {i}"
            );
            results.push((run.slot, buffer[i as usize]));
        }
    }
    results
}

fn ids(ranges: &[Run], raw: &[InstanceRaw]) -> Vec<usize> {
    expand(ranges, raw)
        .iter()
        .map(|(_, m)| m.color[0] as usize)
        .collect()
}

#[cfg(feature = "meshes")]
#[test]
fn sparse_slots_keep_order_across_words_and_reuse_only_active_rows() {
    let w = world();
    let mut lists = ViewLists::default();
    let mut raw = vec![];
    let last = (MESH_SLOTS - 1) as u16;
    let mut rw = RenderWorld {
        camera: camera(0.),
        ..Default::default()
    };
    // Unknown custom IDs are always retained, including the final partial word.
    for (i, slot) in [last, 64, 0, 63, 64, 128, 127].into_iter().enumerate() {
        rw.meshes.push(item(i, MeshId(slot), [0., 0., -2.]));
    }
    rw.decals.push(item(7, MeshId(64), [0., 0., -2.]));
    lists.prepare(&w, &mut rw, [512; 2], Projections::default(), &mut raw);
    assert_eq!(ids(lists.camera(), &raw), [2, 3, 1, 4, 7, 6, 5, 0]);
    let used = lists.camera().len();
    assert_eq!(used, 6);
    eprintln!(
        "slot visits per pass {MESH_SLOTS} -> {used}, reset bytes {} -> {} plus {} occupancy bytes",
        MESH_SLOTS * size_of::<Slot>(),
        used * size_of::<Slot>(),
        size_of::<Occupied>()
    );
    // An unused row must never be swept, reset or submitted.
    lists.cursors[65].ends = [1; 4];
    rw.meshes.clear();
    lists.prepare(&w, &mut rw, [512; 2], Projections::default(), &mut raw);
    assert_eq!(ids(lists.camera(), &raw), [7]);
    assert_eq!(lists.cursors[65].ends, [1; 4]);
    assert_eq!(raw.len(), 1);
}

#[cfg(feature = "lamp-shadows")]
#[test]
fn lamp_bounds_are_consumed_once_and_storage_survives_both_cull_paths() {
    let w = world();
    w.res_mut::<CullStats>().lamps.reserve(24);
    let storage = w.res::<CullStats>().lamps.as_ptr();
    let mut lists = ViewLists::default();
    let mut raw = vec![];
    for split in [true, false] {
        w.res_mut::<CullStats>().lamps.push([0., 0., 4., 1.]);
        for expected in [1, 0] {
            let mut rw = RenderWorld {
                camera: camera(0.),
                ..Default::default()
            };
            rw.meshes.push(item(0, MeshId::CUBE, [0., 0., 4.]));
            if split {
                lists.prepare(&w, &mut rw, [512; 2], Projections::default(), &mut raw);
                assert_eq!(raw.len(), expected);
            } else {
                crate::cull::run(&w, &mut rw, [512; 2], None);
            }
            assert_eq!(rw.meshes.len(), expected);
            let stats = w.res::<CullStats>();
            assert!(stats.lamps.is_empty());
            assert_eq!(stats.lamps.as_ptr(), storage);
        }
    }
}

/// Native diagnostic for the counting-sort bookkeeping only. Include the
/// per-instance cost of tracking slots, even in a scene with just one mesh.
#[cfg(all(feature = "meshes", not(target_arch = "wasm32")))]
#[test]
#[ignore = "manual release timing probe"]
fn compare_slot_work() {
    use std::{hint::black_box, time::Instant};

    fn sample<const SPARSE: bool>(ids: &[usize], frames: usize) -> (u128, Vec<Run>) {
        let mut rows = vec![Slot::default(); MESH_SLOTS];
        let mut runs = Vec::with_capacity(MESH_SLOTS);
        let begin = Instant::now();
        for _ in 0..frames {
            let mut used = Occupied::new();
            if !SPARSE {
                rows.fill(Slot::default());
            }
            for &id in black_box(ids) {
                if rows[id].count(CAMERA) && SPARSE {
                    used.insert(id);
                }
            }
            let mut total = 0;
            if SPARSE {
                used.visit(|id| {
                    rows[id].offsets(&mut total);
                });
            } else {
                for row in &mut rows {
                    row.offsets(&mut total);
                }
            }
            for &id in ids {
                rows[id].next(0);
            }
            runs.clear();
            let mut start = 0;
            let mut emit = |slot, end| {
                if start < end {
                    runs.push(Run {
                        slot,
                        instances: start..end,
                    });
                    start = end;
                }
            };
            if SPARSE {
                used.visit(|id| {
                    emit(id, std::mem::take(&mut rows[id]).ends[0]);
                });
            } else {
                for (id, row) in rows.iter().enumerate() {
                    emit(id, row.ends[0]);
                }
            }
            black_box(&runs);
        }
        (begin.elapsed().as_nanos() / frames as u128, runs)
    }

    for (count, slots) in [(512, 8), (4096, 256), (65_536, 1), (MESH_SLOTS, MESH_SLOTS)] {
        let ids: Vec<_> = (0..count)
            .map(|i| (i % slots) * MESH_SLOTS / slots)
            .collect();
        let frames = 2_000_000 / count;
        let (old, reference) = sample::<false>(&ids, frames);
        let (new, runs) = sample::<true>(&ids, frames);
        assert_eq!(runs, reference);
        eprintln!(
            "{count} instances in {slots}/{MESH_SLOTS} slots, bookkeeping {old} -> {new} ns/frame"
        );
    }
}

#[test]
fn coverage_tracks_visible_decals_and_resets_on_reused_uploads() {
    let w = world();
    let far = shaders::light_view_proj([0.; 3], 20., 80., [0., 1., 0.], 1024);
    let mut lists = ViewLists::default();
    let mut raw = vec![];
    for (x, alpha, opaque) in [(0., 0.5, false), (14., 0.5, true), (0., 1., true)] {
        let mut rw = RenderWorld {
            camera: camera(0.),
            ..Default::default()
        };
        let mut decal = item(1, MeshId::CUBE, [x, 0., -2.]);
        decal.color[3] = alpha;
        rw.decals.push(decal);
        let actual = lists.prepare_with_coverage(
            &w,
            &mut rw,
            [512; 2],
            Projections {
                far: Some(&far),
                ..Default::default()
            },
            &mut raw,
        );
        assert_eq!(actual, opaque);
        assert_eq!(raw[0].color, decal.color);
        assert_eq!(raw[0].position, decal.position);
        assert_eq!(ids(lists.far(), &raw), [1]);
    }
}

#[test]
fn offscreen_casters_and_ground_planes_follow_their_own_pass() {
    let w = world();
    let mut rw = RenderWorld {
        camera: camera(0.),
        ..Default::default()
    };
    // At a depth of two metres the camera sees the origin, not x=5.
    let far = shaders::light_view_proj([0.; 3], 20., 80., [0., 1., 0.], 1024);
    let near = shaders::light_view_proj([0.; 3], 6., 80., [0., 1., 0.], 1024);
    rw.meshes.extend([
        item(0, MeshId::CUBE, [0., 0., -50.]), // camera alone
        item(1, MeshId::CUBE, [0., 0., -2.]),  // all three
        item(2, MeshId::CUBE, [0., 0., -10.]), // camera and far
        item(3, MeshId::CUBE, [5., 0., -2.]),  // both lights
        item(4, MeshId::CUBE, [14., 0., -2.]), // far alone
        item(5, MeshId::CUBE, [450., 0., 1.]), // outside all passes
        item(6, MeshId::PLANE, [0., 0., -2.]),
        item(7, MeshId::PLANE, [13., 0., -2.]), // never a caster
        item(8, MeshId(u16::MAX), [1000.; 3]),  // retained, no mesh slot
    ]);
    rw.decals.push(item(9, MeshId::CUBE, [0., 0., -4.]));
    let mut lists = ViewLists::default();
    let mut raw = vec![];
    lists.prepare(
        &w,
        &mut rw,
        [512; 2],
        Projections {
            far: Some(&far),
            near: Some(&near),
            jitter: None,
        },
        &mut raw,
    );
    assert_eq!(ids(lists.camera(), &raw), [0, 1, 2, 9, 6]);
    let mut shadow = ids(lists.far(), &raw);
    shadow.sort_unstable();
    assert_eq!(shadow, [1, 2, 3, 4, 9]);
    let mut inner = ids(lists.near(), &raw);
    inner.sort_unstable();
    assert_eq!(inner, [1, 3, 9]);
    assert_eq!(raw.len(), 7);
    #[cfg(feature = "resident-instances")]
    assert_eq!(lists.origins.capacity(), 0);
    assert_eq!(
        raw[3].pad,
        crate::depth::toward_camera(shaders::DECAL_DEPTH_OFFSET)
    );
    assert_eq!(rw.meshes.len(), 8);
    assert_eq!(
        (w.res::<CullStats>().judged, w.res::<CullStats>().culled),
        (10, 1)
    );
}

#[cfg(feature = "resident-instances")]
#[test]
fn immutable_source_matches_appended_meshes_across_culling_compaction_and_reuse() {
    let w = world();
    let mut lists = ViewLists::default();
    let mut raw = vec![];
    let far = shaders::light_view_proj([0.; 3], 20., 80., [0., 1., 0.], 1024);
    let near = shaders::light_view_proj([0.; 3], 6., 80., [0., 1., 0.], 1024);
    let projections = Projections {
        far: Some(&far),
        near: Some(&near),
        jitter: None,
    };
    let outside = item(0, MeshId::CUBE, [450., 0., 1.]);
    let plane = item(1, MeshId::PLANE, [0., 0., -2.]);
    let both = item(2, MeshId::CUBE, [0., 0., -2.]);
    let visible = item(3, MeshId::CUBE, [0., 0., -50.]);
    let caster = item(4, MeshId::CUBE, [14., 0., -2.]);
    let mut translucent = both;
    translucent.color[3] = 0.5;
    // Both lights compact four spans split across all three input lists.
    // Include a retained zero-mask ground plane and an invalid mesh slot.
    let source = vec![
        outside,
        plane,
        both,
        visible,
        outside,
        translucent,
        visible,
        caster,
        item(5, MeshId::PLANE, [13., 0., -2.]),
        item(6, MeshId(u16::MAX), [1000.; 3]),
    ];
    let mut rw = RenderWorld {
        camera: camera(0.),
        meshes: vec![outside, both, visible],
        decals: vec![outside, both, caster, outside],
        ..Default::default()
    };
    let mut appended = rw.clone();
    appended.meshes.extend_from_slice(&source);
    let mut direct = ViewLists::default();
    let mut expected = vec![];
    let stats = || (w.res::<CullStats>().judged, w.res::<CullStats>().culled);
    assert!(!direct.prepare_with_coverage(&w, &mut appended, [512; 2], projections, &mut expected));
    assert_eq!(stats(), (17, 5));
    assert!(direct.origins().is_empty());

    rw.resident_meshes = Some(crate::ResidentInstances::new(source.clone()));
    let storage = rw.resident_meshes.as_ref().unwrap().as_slice().as_ptr();
    assert!(!lists.prepare_with_coverage(&w, &mut rw, [512; 2], projections, &mut raw));
    assert_eq!(stats(), (17, 5));
    assert_eq!(rw.meshes, [both, visible]);
    assert_eq!(rw.decals, [both, caster]);
    assert_eq!(rw.resident_meshes.as_ref().unwrap().as_slice(), source);
    assert_eq!(
        rw.resident_meshes.as_ref().unwrap().as_slice().as_ptr(),
        storage
    );
    assert_eq!(raw, expected);
    assert_eq!(lists.camera(), direct.camera());
    assert_eq!(lists.far(), direct.far());
    assert_eq!(lists.near(), direct.near());
    let d = u32::MAX;
    assert_eq!(lists.origins(), [d, d, 2, 3, 5, 6, d, 7, d, d, 2, 5, d, 1]);
    let capacity = lists.origins.capacity();
    rw.meshes.clear();
    rw.decals.clear();
    lists.prepare(&w, &mut rw, [512; 2], Projections::default(), &mut raw);
    assert_eq!(lists.origins(), [2, 3, 5, 6, 1]);
    assert_eq!(lists.origins.capacity(), capacity);
    rw.resident_meshes = None;
    rw.meshes.push(both);
    assert!(lists.prepare_with_coverage(&w, &mut rw, [512; 2], Projections::default(), &mut raw));
    assert_eq!(raw, [shaders::instance_raw(&both)]);
    assert!(lists.origins().is_empty());
    rw.meshes.clear();
    lists.prepare(&w, &mut rw, [512; 2], Projections::default(), &mut raw);
    assert!(lists.origins().is_empty() && raw.is_empty());
}

#[test]
fn all_mask_combinations_preserve_camera_order_with_at_most_one_shared_copy() {
    // Exercise independent light boxes, including a near box NOT wholly
    // inside the far box. Several slots and alternating masks force gaps.
    let mut rw = RenderWorld::default();
    let mut lists = ViewLists {
        cursors: vec![Slot::default(); MESH_SLOTS],
        ..Default::default()
    };
    let mut wanted: [Vec<(usize, usize)>; 3] = Default::default();
    let mut occupied = Occupied::new();
    for i in 0..1015 {
        let slot = [0usize, 1, 6, 5][i % 4];
        let m = item(i, MeshId(slot as u16), [0.; 3]);
        if i < 970 {
            rw.meshes.push(m);
        } else {
            rw.decals.push(m);
        }
        let mask = (i % 7) as u8 + 1;
        lists.masks.push(mask);
        if lists.cursors[slot].count(mask) {
            occupied.insert(slot);
        }
        for (k, pass) in wanted.iter_mut().enumerate() {
            if mask & (1 << k) != 0 {
                pass.push((slot, i));
            }
        }
    }
    let mut raw = vec![];
    lists.pack(&rw, &mut raw, CAMERA | FAR | NEAR, &occupied);
    assert_eq!(raw.len(), 1015 + 3 * (1015 / 7));
    #[cfg(feature = "resident-instances")]
    assert!(lists.origins().is_empty());
    assert_eq!(lists.camera().len(), 4);
    assert_eq!(lists.far().len(), 4);
    assert_eq!(lists.near().len(), 4);
    for (k, runs) in [lists.camera(), lists.far(), lists.near()]
        .into_iter()
        .enumerate()
    {
        let mut actual = vec![];
        for (slot, record) in expand(runs, &raw) {
            let id = record.color[0] as usize;
            assert_eq!(record.pad != 0., id >= 970);
            actual.push((slot, id));
        }
        wanted[k].sort_unstable();
        if k != 0 {
            actual.sort_unstable();
        }
        assert_eq!(actual, wanted[k]);
    }
}

#[test]
fn the_fourth_span_compacts_only_the_fragmented_light() {
    // All items cast into the first light, alternating items into the
    // other. Even interleaved shadow-only items do not split the camera
    // prefix. Exercise both directions and the exact switching point.
    for (steady, other) in [(FAR, NEAR), (NEAR, FAR)] {
        for spans in 1..=5 {
            let mut lists = ViewLists {
                cursors: vec![Slot::default(); MESH_SLOTS],
                ..Default::default()
            };
            let mut rw = RenderWorld::default();
            let slot = MeshId::CUBE.0 as usize;
            let mut occupied = Occupied::new();
            for i in 0..spans * 3 {
                let mask = [CAMERA | steady | other, steady | other, CAMERA | steady][i % 3];
                rw.meshes.push(item(i, MeshId::CUBE, [0.; 3]));
                lists.masks.push(mask);
                if lists.cursors[slot].count(mask) {
                    occupied.insert(slot);
                }
            }
            let mut raw = vec![];
            lists.pack(&rw, &mut raw, CAMERA | FAR | NEAR, &occupied);
            let (whole, sparse) = if steady == FAR {
                (lists.far(), lists.near())
            } else {
                (lists.near(), lists.far())
            };
            let compacted = spans >= 4;
            assert_eq!(raw.len(), spans * if compacted { 4 } else { 3 });
            // The far-only tail comes first. When far is compacted it
            // separates near's camera prefix from the shared light tail.
            assert_eq!(whole.len(), 1 + usize::from(compacted && steady == NEAR));
            assert_eq!(sparse.len(), if compacted { 1 } else { spans + 1 });
            let expected = 0..spans * 3;
            assert_eq!(
                ids(lists.camera(), &raw),
                expected.clone().filter(|i| i % 3 != 1).collect::<Vec<_>>()
            );
            let mut full = ids(whole, &raw);
            full.sort_unstable();
            assert_eq!(full, expected.clone().collect::<Vec<_>>());
            let mut partial = ids(sparse, &raw);
            partial.sort_unstable();
            assert_eq!(partial, expected.filter(|i| i % 3 != 2).collect::<Vec<_>>());
        }
    }
}

#[test]
fn split_views_and_capture_jitter_conservatively_cover_both_projections() {
    let w = world();
    let mut rw = RenderWorld {
        camera: camera(800.),
        ..Default::default()
    };
    rw.views.extend([
        View::new(camera(-200.), [0., 0., 0.5, 1.]),
        View::new(camera(200.), [0.5, 0., 0.5, 1.]),
    ]);
    for (id, x) in [-200., 200., 800., 281.6, 119.].into_iter().enumerate() {
        rw.meshes.push(item(id, MeshId::SPHERE, [x, 0., -80.]));
    }
    let mut lists = ViewLists::default();
    let mut raw = vec![];
    // The pixel shift brings x=281.6 into view. The nonjittered view
    // still drives AO and must never lose a visible item.
    rw.meshes.push(item(5, MeshId::SPHERE, [120., 0., -80.]));
    lists.prepare(
        &w,
        &mut rw,
        [128, 64],
        Projections {
            jitter: Some([-1., 0.]),
            ..Default::default()
        },
        &mut raw,
    );
    assert_eq!(ids(lists.camera(), &raw), [0, 1, 3, 5]);
    assert!(lists.far().is_empty() && lists.near().is_empty());
    assert_eq!(w.res::<CullStats>().culled, 2);
    // More than the engine's supported cull-view count: submit every
    // drawable instance without retaining classifications from last frame.
    rw.views.resize(MAX_VIEWS + 1, rw.views[0]);
    rw.meshes.clear();
    rw.meshes.push(item(6, MeshId::CUBE, [700.; 3]));
    lists.prepare(&w, &mut rw, [128, 64], Projections::default(), &mut raw);
    assert_eq!(ids(lists.camera(), &raw), [6]);
    assert_eq!(w.res::<CullStats>().judged, 0);
}

#[test]
fn stable_camera_stream_matches_original_packer_and_cull_stats() {
    let w = world();
    let mut input = RenderWorld {
        camera: camera(1.),
        ..Default::default()
    };
    for i in 0..3900 {
        let p = [
            ((i * 71) % 257) as f32 - 128.,
            (i % 31) as f32 - 15.,
            64. - ((i * 43) % 192) as f32,
        ];
        let mut m = item(i, MeshId((i % mesh::BUILTIN_MESH_COUNT) as u16), p);
        m.rotation = crate::math::quat_axis_angle([0., 1., 0.], i as f32 * 0.1);
        m.material = (i % 32) as u32;
        m.scale = [1. + (i % 7) as f32, -2., 0.3];
        if i % 7 == 0 {
            input.decals.push(m);
        } else {
            input.meshes.push(m);
        }
    }
    let size = [1260, 700];
    let mut visible = input.clone();
    crate::cull::run(&w, &mut visible, size, None);
    let mut camera_raw = vec![];
    let mut counts = [0; MESH_SLOTS];
    shaders::pack_instances_with_decals(
        &visible.meshes,
        &visible.decals,
        &mut camera_raw,
        &mut counts,
    );
    let light = shaders::light_view_proj([11., 0., 7.], 49., 108., [-0.42, 0.4, -0.81], 2048);
    let mut old = input.clone();
    crate::cull::run(&w, &mut old, size, Some(&light));
    let expected = w.res::<CullStats>().culled;
    let mut lists = ViewLists::default();
    let mut raw = vec![];
    lists.prepare(
        &w,
        &mut input,
        size,
        Projections {
            far: Some(&light),
            ..Default::default()
        },
        &mut raw,
    );
    assert_eq!(input.meshes, old.meshes);
    assert_eq!(input.decals, old.decals);
    assert_eq!(w.res::<CullStats>().culled, expected);
    assert_eq!(w.res::<CullStats>().judged, 3900);
    let camera_stream: Vec<_> = expand(lists.camera(), &raw)
        .into_iter()
        .map(|(_, m)| m)
        .collect();
    assert_eq!(camera_raw, camera_stream);
    assert!(lists.near().is_empty());
    assert_eq!(
        lists.camera().len(),
        counts.iter().filter(|&&n| n > 0).count()
    );
    // Frame-to-frame tier changes and stale mesh masks.
    lists.prepare(&w, &mut input, size, Projections::default(), &mut raw);
    assert_eq!(raw, camera_raw);
    assert!(lists.far().is_empty());
    input.meshes.clear();
    input.decals.clear();
    lists.prepare(&w, &mut input, size, Projections::default(), &mut raw);
    assert!(raw.is_empty() && lists.camera().is_empty() && lists.far().is_empty());
}

/// Repeatedly switch between a busy shadow atlas and a frame with no
/// casters. The fragmented prefix must never allocate a separate copy
/// for each light, even when both lights are fragmented.
#[test]
fn one_stream_reuses_storage_at_dense_instance_counts() {
    let w = world();
    let mut scene = RenderWorld {
        camera: camera(0.),
        ..Default::default()
    };
    let light = shaders::light_view_proj([0.; 3], 21., 80., [0., 1., 0.], 1024);
    let near = shaders::light_view_proj([0.; 3], 6., 80., [0., 1., 0.], 1024);
    let views = Projections {
        far: Some(&light),
        near: Some(&near),
        jitter: None,
    };
    let n = 65536;
    // Contiguous groves of shared trees alternate with sky-facing and
    // shadow-only groves. This exercises the gaps between caster runs.
    let points = [[0., 0., -50.], [0., 0., -3.], [14., 0., -1.], [4., 0., -1.]];
    for i in 0..n {
        scene
            .meshes
            .push(item(i, MeshId::CUBE, points[(i / 128) % 4]));
    }
    let mut lists = ViewLists::default();
    let mut raw = Vec::new();
    let mut rw = scene.clone();
    lists.prepare(&w, &mut rw, [1920, 1080], views, &mut raw);
    let caps = |l: &ViewLists, raw: &Vec<InstanceRaw>| {
        [
            l.masks.capacity(),
            l.packed.capacity(),
            l.cursors.capacity(),
            l.camera.capacity(),
            l.far.capacity(),
            l.near.capacity(),
            raw.capacity(),
            #[cfg(feature = "resident-instances")]
            l.origins.capacity(),
        ]
    };
    let retained = caps(&lists, &raw);
    let count = |list: &[Run]| list.iter().map(|r| r.instances.len()).sum::<usize>();
    assert_eq!(count(lists.camera()), n / 2);
    assert_eq!(count(lists.far()), 3 * n / 4);
    assert_eq!(count(lists.near()), n / 2);
    assert_eq!(lists.camera().len(), 1);
    assert_eq!(lists.far().len(), 1);
    assert_eq!(lists.near().len(), 1);
    assert_eq!(raw.len(), n + n / 4);
    assert_eq!(std::mem::size_of_val(raw.as_slice()), (n + n / 4) * 64);
    assert_eq!(
        std::mem::size_of_val(lists.cursors.as_slice()),
        MESH_SLOTS * 32
    );
    assert_eq!(lists.packed.len() + lists.masks.len(), 2 * n + n / 4);
    let buffers = 6 + usize::from(cfg!(feature = "resident-instances"));
    assert!(std::mem::size_of::<ViewLists>() <= buffers * std::mem::size_of::<Vec<u8>>());
    let bytes = retained[0]
        + retained[1]
        + retained[2] * 32
        + (retained[3] + retained[4] + retained[5]) * std::mem::size_of::<Run>();
    #[cfg(feature = "resident-instances")]
    let bytes = bytes + retained[7] * std::mem::size_of::<u32>();
    eprintln!(
        "{} slots, {n} retained, {bytes} bytes auxiliary capacity, camera/far/near runs {}/{}/{}",
        MESH_SLOTS,
        lists.camera().len(),
        lists.far().len(),
        lists.near().len()
    );
    for shadows in [false, true, true, false, true] {
        rw.meshes.clone_from(&scene.meshes);
        lists.prepare(
            &w,
            &mut rw,
            [1920, 1080],
            if shadows {
                views
            } else {
                Projections::default()
            },
            &mut raw,
        );
        assert_eq!(raw.len(), if shadows { n + n / 4 } else { n / 2 });
        assert_eq!(caps(&lists, &raw), retained);
    }
}

#[cfg(feature = "meshes")]
#[test]
fn scaled_rotated_custom_bounds_follow_replaced_and_recycled_slots() {
    let mut w = world();
    let mut library = MeshLibrary::default();
    let mut displaced = mesh::cube();
    for v in &mut displaced.vertices {
        v[0] += 15.;
    }
    let id = library.try_add(displaced.clone()).unwrap();
    w.insert_resource(library);
    let mut tree = item(0, id, [0., 0., 0.]);
    tree.scale = [-2., 1., 1.];
    tree.rotation = crate::math::quat_axis_angle([0., 1., 0.], -std::f32::consts::FRAC_PI_2);
    // The local centre moves to world -Z after the negative scale.
    let mut lists = ViewLists::default();
    let mut raw = vec![];
    let mut sample = |m: MeshInstance| {
        let mut rw = RenderWorld {
            camera: camera(0.),
            meshes: vec![m],
            ..Default::default()
        };
        lists.prepare(&w, &mut rw, [512; 2], Projections::default(), &mut raw);
        raw.len()
    };
    assert_eq!(sample(tree), 1);
    for v in &mut displaced.vertices {
        v[0] -= 30.;
    }
    assert!(w.res_mut::<MeshLibrary>().replace(id, displaced));
    assert_eq!(sample(tree), 0);
    assert!(w.res_mut::<MeshLibrary>().remove(id));
    // An unresolved bound is conservatively retained, as in cull::run.
    assert_eq!(sample(tree), 1);
    let recycle = w.res_mut::<MeshLibrary>().try_add(mesh::cube()).unwrap();
    assert_eq!(recycle, id);
    tree.position = [90., 0., -2.];
    assert_eq!(sample(tree), 0);
}

#[cfg(feature = "shadow-cascades")]
#[test]
fn atlas_uses_final_snapped_light_boxes_including_nondefault_width() {
    use crate::{shadow::ShadowPlan, shadow_ext};
    use evani_core::{params::ParamRegistry, tiers::Tiers};
    let mut tiers = Tiers::builtin().unwrap();
    assert!(tiers.set_active("ultra"));
    let reg = ParamRegistry::default();
    let w = world();
    let mut rw = RenderWorld {
        camera: camera(0.113),
        ..Default::default()
    };
    let light = [-0.414, 0.414, -0.810];
    let centre = rw.camera.target;
    let original = ShadowPlan {
        res: 4096,
        light_vp: shaders::light_view_proj(centre, 59., 80., light, 4096),
        strength: 1.,
        bias: 0.0001,
        normal_offset: 0.06,
        pcf_radius: 2,
    };
    let mut words = vec![0.; shaders::FRAME_WORDS];
    let (plan, near) = shadow_ext::split(
        &reg,
        &tiers,
        &rw,
        light,
        Some(original),
        1024,
        words.as_mut_slice().try_into().unwrap(),
    );
    let far = plan.unwrap().light_vp;
    let near = near.unwrap();
    assert_ne!(far, original.light_vp);
    assert_ne!(near, far);
    let mut sun_ids = Vec::new();
    let mut inner_ids = Vec::new();
    for i in 0..5000 {
        let at = [
            (i * 53 % 187) as f32 - 93.,
            (i * 19 % 37) as f32 - 18.,
            (i * 7 % 211) as f32 - 105.,
        ];
        let ball = item(i, MeshId::SPHERE, at);
        if inside(&planes(&far), at, 0.5) {
            sun_ids.push(i);
        }
        if inside(&planes(&near), at, 0.5) {
            inner_ids.push(i);
        }
        rw.meshes.push(ball);
    }
    let mut lists = ViewLists::default();
    let mut raw = vec![];
    lists.prepare(
        &w,
        &mut rw,
        [2048, 1024],
        Projections {
            far: Some(&far),
            near: Some(&near),
            jitter: None,
        },
        &mut raw,
    );
    let mut actual = ids(lists.far(), &raw);
    actual.sort_unstable();
    assert_eq!(actual, sun_ids);
    let mut actual = ids(lists.near(), &raw);
    actual.sort_unstable();
    assert_eq!(actual, inner_ids);
    assert!(!inner_ids.is_empty() && inner_ids.len() < sun_ids.len());
}

#[test]
fn independently_offset_lights_and_high_mesh_slot_are_kept() {
    let w = world();
    let mut rw = RenderWorld {
        camera: camera(0.),
        ..Default::default()
    };
    let far = shaders::light_view_proj([60., 0., 0.], 10., 80., [0., 1., 0.], 512);
    let near = shaders::light_view_proj([-40., 0., 0.], 6., 80., [0., 1., 0.], 512);
    let id = MeshId((MESH_SLOTS - 1) as u16);
    rw.meshes.extend([
        item(1, MeshId::CUBE, [60., 0., 0.]),
        item(2, MeshId::CUBE, [-40., 0., 0.]),
        item(3, id, [0., 0., -4.]),
    ]);
    let mut lists = ViewLists::default();
    let mut raw = vec![];
    lists.prepare(
        &w,
        &mut rw,
        [1024; 2],
        Projections {
            far: Some(&far),
            near: Some(&near),
            jitter: None,
        },
        &mut raw,
    );
    assert_eq!(ids(lists.camera(), &raw), [3]);
    assert_eq!(lists.camera()[0].slot, MESH_SLOTS - 1);
    assert_eq!(lists.far()[0].slot, 0);
    assert_eq!(lists.near()[0].slot, 0);
    assert_eq!(ids(lists.far(), &raw)[0], 1);
    assert_eq!(ids(lists.near(), &raw)[0], 2);
    if cfg!(feature = "meshes") {
        // Unregistered custom shape: all passes must be conservative.
        assert_eq!(ids(lists.far(), &raw), [1, 3]);
        assert_eq!(ids(lists.near(), &raw), [2, 3]);
    }
    assert_eq!(raw.len(), 3);
}

/// A repeatable CPU workload with spatially ordered rows of instanced
/// foliage. Count the actual submissions including the AO prepass, not an
/// estimate of frame time. Every item has the same triangle count here.
#[test]
fn planted_rows_reuse_near_casters_without_resubmitting_the_whole_district() {
    let w = world();
    let mut scene = RenderWorld {
        camera: CameraPose {
            eye: [0., 3.1, 8.],
            target: [0., 1.4, -5.],
            up: [0., 1., 0.],
            fov_y_deg: 40.,
        },
        ..Default::default()
    };
    for row in -128..128 {
        for column in -128..128 {
            let at = [column as f32 * 1.67, 1., row as f32 * 1.67];
            let mut m = MeshInstance::new(MeshId::CUBE, at);
            m.scale = [1., 3., 1.];
            scene.meshes.push(m);
        }
    }
    let light = [-0.42, 0.354, -0.836];
    let far = shaders::light_view_proj(scene.camera.target, 42., 80., light, 2048);
    let near = shaders::light_view_proj(scene.camera.target, 12.6, 80., light, 2048);
    let mut lists = ViewLists::default();
    let mut raw = vec![];
    lists.prepare(
        &w,
        &mut scene,
        [1632, 660],
        Projections {
            far: Some(&far),
            near: Some(&near),
            jitter: None,
        },
        &mut raw,
    );
    let n = |runs: &[Run]| runs.iter().map(|r| r.instances.len()).sum::<usize>();
    let retained = scene.meshes.len();
    let original = 4 * retained;
    let selected = 2 * n(lists.camera()) + n(lists.far()) + n(lists.near());
    assert!(n(lists.camera()) < retained);
    assert!(n(lists.near()) < n(lists.far()) && n(lists.far()) < retained);
    assert!(raw.len() <= retained + retained / 4);
    assert!(lists.far().len() <= 4 && lists.near().len() <= 4);
    assert!(selected < original);
    assert_eq!(lists.camera().len(), 1);
    eprintln!(
        "65,536 spatial instances: retained {retained}, uploaded {}, camera {}, far {}, near {}, submissions {} -> {}, calls {} -> {}",
        raw.len(),
        n(lists.camera()),
        n(lists.far()),
        n(lists.near()),
        original,
        selected,
        4,
        2 * lists.camera().len() + lists.far().len() + lists.near().len()
    );
}
