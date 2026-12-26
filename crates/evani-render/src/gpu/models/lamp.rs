//! Models in the lamps' shadow maps (feature `lamp-shadows`; the passes are
//! `gpu/frame/lamps.rs`). Its own file, so the model pipeline's file only
//! gains one appended declaration.

use super::{GpuPart, INSTANCE_WORDS, ModelGpu, Run};
use crate::lamp::shadow::{Caster, Face, box_ball, mix, mix_words, seen_runs};

/// Words of an instance its shadow depends on: the world rows and the
/// position's scale and offset (the rest is texture and tint).
const SHAPE_WORDS: usize = 19;
/// How far a posed figure's limbs may leave its bind-pose box.
#[cfg(feature = "skinning")]
const POSED_PAD: f32 = 1.5;

impl ModelGpu {
    /// This frame's model instances as casters, in the order of the instance
    /// buffer.
    pub(in crate::gpu) fn lamp_casters(&self, out: &mut Vec<Caster>) {
        out.clear();
        out.resize(self.staging.len() / INSTANCE_WORDS, Caster::NONE);
        for r in &self.runs {
            let (at, n) = (r.first as usize, r.count as usize);
            let (Some(p), Some(out), Some(words)) = (self.part(r), out.get_mut(at..at + n), self.staging.get(at * INSTANCE_WORDS..)) else {
                continue;
            };
            let half = p.part.pos_scale.map(|v| v * 0.5);
            let centre = [0, 1, 2].map(|k| p.part.pos_offset[k] + half[k]);
            let id = mix(r.model as u64, r.part as u64);
            for (c, w) in out.iter_mut().zip(words.as_chunks::<INSTANCE_WORDS>().0) {
                let ball = box_ball(w, centre, half);
                let hash = mix_words(id, &w[..SHAPE_WORDS]);
                #[cfg(feature = "skinning")]
                let (ball, hash) = if p.sb.is_some() {
                    let bones = self.ready[r.model].as_ref().map_or(0, |m| m.skin.bind.len());
                    ([ball[0], ball[1], ball[2], ball[3] * POSED_PAD], self.skin.pose_key(hash, w[SHAPE_WORDS] as usize, bones))
                } else {
                    (ball, hash)
                };
                *c = Caster { ball, hash };
            }
        }
    }

    fn part(&self, r: &Run) -> Option<&GpuPart> {
        self.ready.get(r.model)?.as_ref()?.parts.get(r.part)
    }

    /// Draw the casters one map face sees (shadow uniform at `off`): whole
    /// parts, cut-out parts through their holes, skinned parts in their pose.
    /// Returns the draw count.
    pub(in crate::gpu) fn draw_lamp_face(&self, rp: &mut wgpu::RenderPass<'_>, bg: &wgpu::BindGroup, off: u32, face: &Face, casters: &[Caster]) -> u32 {
        let mut draws = 0;
        // Only walk the runs for pipelines present in this build.
        let kinds = [
            1u8,
            #[cfg(all(any(feature = "material-recipes-cut", feature = "material-recipes-blend"), not(feature = "relief")))]
            2,
            #[cfg(feature = "skinning")]
            3,
        ];
        for want in kinds {
            let mut pipeline_set = false;
            let mut material = super::MaterialBinding::default();
            for r in &self.runs {
                let (Some(p), Some(list)) = (self.part(r), casters.get(r.first as usize..(r.first + r.count) as usize)) else {
                    continue;
                };
                #[cfg(feature = "skinning")]
                let skinned = p.sb.is_some();
                #[cfg(not(feature = "skinning"))]
                let skinned = false;
                #[cfg(all(any(feature = "material-recipes-cut", feature = "material-recipes-blend"), not(feature = "relief")))]
                let cut = self.cut.group(r.model, p.part.material);
                #[cfg(not(all(any(feature = "material-recipes-cut", feature = "material-recipes-blend"), not(feature = "relief"))))]
                let cut: Option<&wgpu::BindGroup> = None;
                let kind = if skinned { 3 } else if cut.is_some() { 2 } else { 1 };
                if kind != want {
                    continue;
                }
                // Bind lazily on the first visible span. The visibility
                // scan now visits each caster only once per face.
                let mut part_set = false;
                seen_runs(face, list, |first, n| {
                    if !part_set {
                        if !pipeline_set {
                            match want {
                                #[cfg(all(any(feature = "material-recipes-cut", feature = "material-recipes-blend"), not(feature = "relief")))]
                                2 => rp.set_pipeline(&self.cut.pipeline),
                                #[cfg(feature = "skinning")]
                                3 => {
                                    rp.set_pipeline(self.skin.shadow_pipe());
                                    rp.set_bind_group(1, self.skin.joints(), &[]);
                                }
                                _ => rp.set_pipeline(&self.shadow),
                            }
                            rp.set_bind_group(0, bg, &[off]);
                            rp.set_vertex_buffer(1, self.instances.slice(..));
                            pipeline_set = true;
                        }
                        if let Some(g) = cut.filter(|_| kind == 2) {
                            material.set(rp, g);
                        }
                        rp.set_vertex_buffer(0, p.vb.slice(..));
                        #[cfg(feature = "skinning")]
                        if let Some(sb) = &p.sb {
                            rp.set_vertex_buffer(2, sb.slice(..));
                        }
                        rp.set_index_buffer(p.ib.slice(..), wgpu::IndexFormat::Uint32);
                        part_set = true;
                    }
                    rp.draw_indexed(0..p.count, 0, r.first + first..r.first + first + n);
                    draws += 1;
                });
            }
        }
        draws
    }
}
