//! Per-frame model draw lookup. Keep the original indices because LOD
//! hysteresis, skin palettes and see-through tie breaking use draw order.

use super::{ModelInstance, Models, Part};
#[cfg(all(feature = "material-recipes-blend", not(feature = "relief")))]
use evani_material_recipes::blend::SortKey;

/// One indexed draw can cover consecutive instances of the same run in
/// the already sorted list. Never reorder, close gaps or reverse a pair.
#[cfg(all(feature = "material-recipes-blend", not(feature = "relief")))]
pub(crate) fn blend_batches(order: &[SortKey]) -> impl Iterator<Item = &[SortKey]> {
    order.chunk_by(|a, b| {
        let (run, instance, mode) = a.id;
        b.id.0 == run && b.id.2 == mode && instance.checked_add(1) == Some(b.id.1)
    })
}

/// One word per draw, plus one per GPU slot and a sentinel. No references
/// to the models survive a frame. Single-model and tiny lists scan directly.
#[derive(Default)]
pub(crate) struct DrawIndex {
    starts: Vec<usize>,
    order: Vec<usize>,
}

impl DrawIndex {
    pub(crate) fn build(&mut self, slots: usize, draws: &[ModelInstance]) {
        self.starts.clear();
        if slots < 2 || draws.len() < 2 {
            return;
        }
        self.starts.resize(slots + 1, 0);
        for d in draws {
            if let Some(n) = self.starts[..slots].get_mut(d.model.0 as usize) {
                *n += 1;
            }
        }
        // Prefix sums are initially the exclusive ends. Fill backwards
        // so each end becomes its start without a separate cursor array.
        let mut total = 0;
        for n in &mut self.starts {
            total += *n;
            *n = total;
        }
        self.order.resize(total, 0);
        for (k, d) in draws.iter().enumerate().rev() {
            if let Some(start) = self.starts[..slots].get_mut(d.model.0 as usize) {
                *start -= 1;
                self.order[*start] = k;
            }
        }
    }

    fn indices(&self, mi: usize) -> Option<&[usize]> {
        let [first, end] = self.starts.get(mi..)?.first_chunk::<2>()?;
        Some(&self.order[*first..*end])
    }

    pub(crate) fn contains(&self, mi: usize, draws: &[ModelInstance]) -> bool {
        self.indices(mi).map_or_else(
            || draws.iter().any(|d| d.model.0 as usize == mi),
            |group| !group.is_empty(),
        )
    }

    /// Stage one part for this frame's draws of its model. Build after
    /// culling and before selecting LODs, which never changes draw order.
    pub(crate) fn stage(&self, models: &Models, mi: usize, part: &Part, out: &mut Vec<f32>) {
        if let Some(group) = self.indices(mi) {
            for &k in group {
                models.stage_draw(k, &models.draws[k], part, out);
            }
        } else {
            models.stage(mi, part, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{INSTANCE_WORDS, ModelId, SHARED, trs};

    fn part(lod: u8, tags: u32) -> Part {
        Part {
            vertices: Vec::new(),
            indices: Vec::new(),
            node: trs([0.0, 0.6, 0.0, 0.8], [-0.5, 1.0, 3.0], [1.0, 2.0, -4.0]),
            pos_scale: [1.0, 2.0, 3.0],
            pos_offset: [-3.0, 5.0, 9.0],
            uv: [4.0, 2.0, -0.5, 0.25],
            material: 0,
            tangents: tags & 2 != 0,
            source: [0; 3],
            lod,
            tags,
            #[cfg(feature = "skinning")]
            skin: Vec::new(),
        }
    }

    // Independent full-list scan and field-by-field packing, as used
    // before indexing. Also compare the raw float bits, including -0.0.
    fn reference(models: &Models, mi: usize, p: &Part, out: &mut Vec<f32>) {
        for (k, d) in models.draws.iter().enumerate() {
            if d.model.0 as usize != mi
                || (p.lod != SHARED && p.lod != models.level(k))
                || d.hide & p.tags != 0
            {
                continue;
            }
            let m = evani_gltf::mul(&trs(d.rotation, d.scale, d.position), &p.node);
            for r in 0..3 {
                out.extend([m[r], m[r + 4], m[r + 8], m[r + 12]]);
            }
            out.extend(p.pos_scale);
            out.push(f32::from(u8::from(p.tangents)));
            out.extend(p.pos_offset);
            #[cfg(feature = "skinning")]
            out.push(models.skin.offsets[k] as f32);
            #[cfg(not(feature = "skinning"))]
            out.push(0.0);
            out.extend(p.uv);
            let mut tint = d.tint;
            for &(mask, paint) in models.paints_of(d) {
                if p.tags & mask != 0 {
                    for j in 0..4 {
                        tint[j] *= paint[j];
                    }
                }
            }
            out.extend(tint);
        }
    }

    #[test]
    fn indexed_and_direct_staging_keep_exact_order_and_words_across_frames() {
        let mut index = DrawIndex::default();
        let mut models = Models::default();
        for (slots, n) in [
            (0, 0),
            (1, 1),
            (12, 513),
            (7, 45),
            (9, 0),
            (5, 1),
            (1, 60),
            (3, 250),
        ] {
            models.draws.clear();
            models.levels.clear();
            #[cfg(feature = "skinning")]
            models.skin.offsets.clear();
            for k in 0..n {
                // Include holes in the ready list and not-yet-loaded ids.
                let id = [0, 4, u32::MAX, 1, 0, 8, 1, 4, 3][k % 9];
                let f = k as f32;
                let mut d = ModelInstance::new(ModelId(id), [f, -3.0, 4.0])
                    .scale([-2.0, 1.0, 0.25])
                    .rotation([0.6, 0.0, 0.0, 0.8])
                    .tint([1.0, 0.75, -0.0, 0.9]);
                d.hide = (k % 4) as u32;
                models.draw_with(d, &[(1, [0.2, 0.3, 1.0, 0.4]), (3, [0.6, 0.8, 0.75, 0.5])]);
                models.levels.push((k % 5) as u8);
                #[cfg(feature = "skinning")]
                models.skin.offsets.push(k as u32 * 3);
            }
            index.build(slots, &models.draws);
            let (mut got, mut want) = (Vec::new(), Vec::new());
            for mi in 0..slots {
                assert_eq!(
                    index.contains(mi, &models.draws),
                    models.draws.iter().any(|d| d.model.0 as usize == mi)
                );
                for p in [
                    part(SHARED, 3),
                    part(0, 1),
                    part(1, 2),
                    part(3, 0),
                    part(SHARED, 0),
                ] {
                    index.stage(&models, mi, &p, &mut got);
                    reference(&models, mi, &p, &mut want);
                    assert_eq!(got.len(), want.len());
                }
            }
            assert!(got.len().is_multiple_of(INSTANCE_WORDS));
            assert_eq!(
                bytemuck::cast_slice::<_, u32>(&got),
                bytemuck::cast_slice::<_, u32>(&want)
            );
        }
    }

    #[test]
    fn index_only_grows_for_a_larger_working_set() {
        let mut index = DrawIndex::default();
        let draws: Vec<_> = (0..256)
            .map(|i| ModelInstance::new(ModelId(i % 16), [0.0; 3]))
            .collect();
        index.build(16, &draws[..1]);
        index.build(1, &draws);
        assert_eq!((index.starts.capacity(), index.order.capacity()), (0, 0));
        index.build(16, &draws);
        let cap = (index.starts.capacity(), index.order.capacity());
        for n in [32, 0, 200, 1, 256] {
            index.build(16, &draws[..n]);
            assert_eq!((index.starts.capacity(), index.order.capacity()), cap);
        }
    }

    #[cfg(all(feature = "material-recipes-blend", not(feature = "relief")))]
    #[test]
    fn blend_batches_preserve_the_sorted_instance_sequence() {
        use evani_material_recipes::blend::sort_far_to_near;
        let mut order = Vec::new();
        for (run, mode, distances) in [
            (0, 1, [9, 8, 7, 5, 6]),
            (1, 3, [4, 4, 4, 4, 4]),
            (2, 1, [0, 1, 2, 3, 5]),
        ] {
            for (i, d) in distances.into_iter().enumerate() {
                order.push(SortKey {
                    priority: 0,
                    dist2: d as f32,
                    id: (run, run * 5 + i as u32, mode),
                });
            }
        }
        sort_far_to_near(&mut order);
        let mut actual = Vec::new();
        let mut lengths = Vec::new();
        for batch in blend_batches(&order) {
            lengths.push(batch.len());
            let (run, first, mode) = batch[0].id;
            actual.extend((first..first + batch.len() as u32).map(|i| (run, i, mode)));
        }
        assert_eq!(lengths, [3, 1, 1, 1, 5, 1, 1, 1, 1]);
        assert_eq!(actual, order.iter().map(|k| k.id).collect::<Vec<_>>());
        assert_eq!(blend_batches(&[]).count(), 0);
    }
}
