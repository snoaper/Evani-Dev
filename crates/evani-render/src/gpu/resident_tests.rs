use super::*;
use bytemuck::Zeroable;

#[test]
fn crossing_the_memory_ceiling_does_not_reallocate_on_each_frame() {
    assert!(!eligible(MIN_ROWS - 1, MIN_ROWS));
    assert!(eligible(MIN_ROWS, 0));
    assert!(eligible(MAX_ROWS, MAX_ROWS));
    assert!(!eligible(MAX_ROWS + 1, MAX_ROWS));
    assert!(!eligible(MAX_ROWS, MAX_ROWS * 2));
    assert!(!eligible(MAX_ROWS - 1, MAX_ROWS * 2));
    assert!(eligible(MAX_ROWS * 3 / 4, MAX_ROWS * 2));
}

fn row(i: u32) -> InstanceRaw {
    let mut a = InstanceRaw::zeroed();
    a.position = [i as f32, 0., -3.];
    a.rotation[3] = 1.;
    a.scale = [1., 2., 3.];
    a.color = [0.2, 0.4, 0.6, 1.];
    a
}

#[test]
fn gather_shader_and_dispatch_width_match_the_cpu_packer() {
    let module = naga::front::wgsl::parse_str(include_str!("instance_gather.wgsl")).unwrap();
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap();
    let entry = &module.entry_points[0];
    assert_eq!(entry.name, "gather");
    assert_eq!(entry.workgroup_size, [GROUP as u32, 1, 1]);
    assert_eq!(size_of::<InstanceRaw>(), 64);
}

#[test]
fn the_handle_is_immutable_counted_and_frame_local() {
    use crate::{MeshId, MeshInstance, RenderWorld, ResidentInstances};
    use evani_core::overlay::RenderStats;
    let m = MeshInstance::new(MeshId::CUBE, [0., 0., -3.]);
    let set = ResidentInstances::new(vec![m; 8]);
    let mut rw = RenderWorld {
        resident_meshes: Some(set.clone()),
        ..Default::default()
    };
    assert!(set.same_source(rw.resident_meshes.as_ref().unwrap()));
    assert!(!set.same_source(&ResidentInstances::new(vec![m; 8])));
    let mut stats = RenderStats::default();
    crate::count_draws(&rw, &mut stats);
    assert_eq!((stats.draw_calls, stats.triangles), (1, 96));
    assert!(
        crate::dropped_3d(false, &rw, false)
            .unwrap()
            .contains("8 mesh instances")
    );
    rw.clear();
    assert!(rw.resident_meshes.is_none());
    assert_eq!(set.as_slice(), &[m; 8]);
}

// Reconstruct the destination independently, including direct writes that
// touch only part of the output and changes with identical object counts.
#[derive(Default)]
struct Fixture {
    cache: History,
    output: Vec<InstanceRaw>,
}

impl Fixture {
    fn submit(&mut self, source: &[InstanceRaw], ids: &[u32], frame: &[InstanceRaw]) -> Update {
        let update = self.cache.plan(frame, ids, source.len());
        self.output.resize(frame.len(), InstanceRaw::zeroed());
        match &update {
            Update::Keep => {}
            Update::Write(span) => self.output[span.clone()].copy_from_slice(&frame[span.clone()]),
            Update::Gather => {
                let patch = &self.cache.patch;
                let padded = frame.len().next_multiple_of(GROUP);
                assert!(patch.len() <= frame.len() * 4);
                assert!(patch[frame.len()..padded].iter().all(|&i| i == UNUSED));
                for (dest, &id) in self.output.iter_mut().zip(patch) {
                    if id & LITERAL == 0 {
                        *dest = source[id as usize];
                    } else {
                        let start = 4 * (id & !LITERAL) as usize;
                        assert!(start >= padded);
                        *dest = bytemuck::pod_read_unaligned(bytemuck::cast_slice(
                            &patch[start..start + 16],
                        ));
                    }
                }
            }
        }
        assert!(
            bytemuck::cast_slice::<_, u8>(&self.output) == bytemuck::cast_slice::<_, u8>(frame)
        );
        update
    }

    fn record(&mut self, source: &[InstanceRaw], ids: &[u32]) -> Update {
        let frame: Vec<_> = ids
            .iter()
            .enumerate()
            .map(|(i, &id)| {
                source
                    .get(id as usize)
                    .copied()
                    .unwrap_or_else(|| row(i as u32 + 99_000))
            })
            .collect();
        self.submit(source, ids, &frame)
    }
}

#[test]
fn reordered_scenery_costs_one_word_per_row_then_reuses_the_output() {
    let source: Vec<_> = (0..65_536).map(row).collect();
    let mut ids: Vec<_> = (0..65_536).collect();
    let mut f = Fixture::default();
    assert_eq!(f.record(&source, &ids), Update::Gather);
    assert_eq!(f.record(&source, &ids), Update::Keep);
    ids.rotate_left(21_007);
    assert_eq!(f.record(&source, &ids), Update::Gather);
    assert_eq!(f.cache.patch.len() * 4, 262_144);
    assert_eq!(f.record(&source, &ids), Update::Keep);
    for i in (0..655).map(|i| i * 100) {
        ids[i] = UNUSED;
    }
    assert_eq!(f.record(&source, &ids), Update::Gather);
    assert_eq!(f.cache.patch.len() * 4, 304_064);
    f.cache.invalidate();
    let replacement: Vec<_> = (65_536..131_072).map(row).collect();
    assert_eq!(f.record(&replacement, &ids), Update::Gather);
}

#[test]
fn dynamic_records_never_alias_scenery_even_when_their_indices_do_not_move() {
    let source: Vec<_> = (0..4_103).map(row).collect();
    let mut ids: Vec<_> = (0..4_103).collect();
    ids[30] = ids[20];
    ids[0] = UNUSED;
    ids[2500] = UNUSED;
    let mut frame = source.clone();
    frame[30] = frame[20];
    frame[0].pad = -0.;
    frame[2500].color[1] = f32::from_bits(0x7fc0_0001);
    let mut f = Fixture::default();
    assert_eq!(f.submit(&source, &ids, &frame), Update::Gather);
    frame[0].pad = 0.;
    frame[2500].color[1] = f32::from_bits(0x7fc0_0002);
    assert_eq!(f.submit(&source, &ids, &frame), Update::Gather);
    ids[0] = 0;
    assert_eq!(f.submit(&source, &ids, &frame), Update::Gather);
    frame[2500] = row(8);
    assert_eq!(f.submit(&source, &ids, &frame), Update::Write(2500..2501));
    ids[2500] = 8;
    assert_eq!(f.submit(&source, &ids, &frame), Update::Write(2500..2501));
    assert_eq!(f.submit(&source, &ids, &frame), Update::Keep);
    frame.extend([row(15), row(16)]);
    assert_eq!(f.submit(&source, &ids, &frame), Update::Gather);
    frame[4103] = row(22);
    assert_eq!(f.submit(&source, &ids, &frame), Update::Write(4103..4105));
}

#[test]
fn dynamic_frames_cutovers_and_missing_sources_fall_back_to_direct_uploads() {
    let source: Vec<_> = (0..4096).map(row).collect();
    let mut f = Fixture::default();
    let mut ids: Vec<_> = (0..4096).collect();
    assert_eq!(f.record(&source, &ids), Update::Gather);
    ids.fill(UNUSED);
    assert_eq!(f.record(&source, &ids), Update::Write(0..4096));
    assert!(f.cache.patch.is_empty());
    assert_eq!(f.submit(&source, &[], &source), Update::Write(0..4096));
    assert_eq!(f.submit(&source, &[0], &source), Update::Write(0..4096));
    assert_eq!(f.record(&source, &[]), Update::Write(0..0));
    ids.fill(0);
    assert_eq!(f.record(&source, &ids), Update::Gather);
    assert_eq!(f.record(&source, &ids[..4095]), Update::Write(0..4095));
    assert_eq!(f.record(&source, &ids), Update::Gather);
    assert_eq!(f.record(&[], &ids), Update::Write(0..4096));
}

#[test]
fn randomized_visibility_and_edits_reconstruct_the_direct_stream() {
    let mut f = Fixture::default();
    let mut seed = 26_122_026u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        seed
    };
    let source: Vec<_> = (0..5_000).map(row).collect();
    let mut gathers = 0;
    for tick in 0..72 {
        let mut ids: Vec<_> = (0..5_000).filter(|_| next() % 19 != 0).collect();
        let cut = (next() as usize) % ids.len();
        ids.rotate_left(cut);
        for id in &mut ids {
            if next() % 100 < tick % 31 {
                *id = UNUSED;
            }
        }
        gathers += usize::from(f.record(&source, &ids) == Update::Gather);
    }
    assert!(gathers > 0 && gathers < 72);
}
