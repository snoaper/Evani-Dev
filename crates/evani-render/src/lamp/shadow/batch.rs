//! Physical shadow layers for the visible, nonempty subset of the tier's
//! planned faces. Keep the logical order for the shader, including cube sides
//! that have no casters, without allocating or clearing maps for them.

use super::{
    Caster, Face, Lamp, Layers, Mat4, NO_MAP, Setup, face_key, face_view_proj, mix, mix_words,
};

#[derive(Default)]
pub(crate) struct FaceBatch {
    // Logical face index -> layer or NO_MAP, in planner order.
    at: Vec<u32>,
    // Only the occupied faces need keys, assignments and projections.
    keys: Vec<u64>,
    assigned: Vec<u32>,
    occupied: Vec<(usize, Face, Mat4, u64)>,
}

impl FaceBatch {
    pub(crate) fn clear(&mut self) {
        self.at.clear();
        self.keys.clear();
        self.occupied.clear();
    }

    pub(crate) fn push(
        &mut self,
        lamp: &Lamp,
        seen: bool,
        setup: &Setup,
        meshes: &[Caster],
        models: &[Caster],
    ) {
        let start = self.at.len();
        let count = lamp.faces();
        self.at.resize(start + count as usize, NO_MAP);
        if !seen {
            return;
        }
        let ball = lamp.ball();
        for side in 0..count {
            let vp = face_view_proj(lamp, side, setup);
            let face = Face::new(0, &vp, ball);
            let (mesh_hash, mesh_count) = face.caster_hash(0, meshes);
            let (model_hash, model_count) = face.caster_hash(0, models);
            let counts = mesh_count | (model_count << 32);
            if counts != 0 {
                let content = mix(mix(mix_words(counts, &vp), mesh_hash), model_hash) | 1;
                self.keys.push(face_key(lamp, side));
                self.occupied
                    .push((start + side as usize, face, vp, content));
            }
        }
    }

    pub(crate) fn needed(&self) -> u32 {
        self.keys.len() as u32
    }

    pub(crate) fn layers(&self) -> &[u32] {
        &self.at
    }

    /// An empty face never consults a layer. If it later returns, reuse a
    /// cached picture only when both the key and its caster content match.
    pub(crate) fn assign(&mut self, cache: &mut Layers, mut draw: impl FnMut(Face, &Mat4)) {
        cache.assign(&self.keys, &mut self.assigned);
        for ((index, face, vp, content), &layer) in self.occupied.iter().zip(&self.assigned) {
            self.at[*index] = layer;
            if cache.stale(layer, *content) {
                draw(Face { layer, ..*face }, vp);
            }
        }
    }
}
