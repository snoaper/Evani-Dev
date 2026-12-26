//! GPU side of per-level asset groups (feature `level-groups`, S7-7; the CPU
//! side and the rules are `crate::model::handle::level`).
//!
//! Once a frame the renderer drops the GPU copies of the models a released
//! group held (textures, vertex and index buffers, bind groups go with the
//! `GpuModel`) and takes their texture bytes off the tier's budget, so the
//! next level's textures fit under `max_texture_memory`.

use crate::model::Models;
use crate::model::handle::level::clear_slot;

use super::ModelGpu;

impl ModelGpu {
    /// Drop what released models still hold, whether uploaded or still on
    /// their way, and give back their texture bytes.
    pub(super) fn sweep_released(&mut self, models: &mut Models) {
        let (ids, freed) = models.stream.levels.take_sweep();
        if ids.is_empty() {
            return;
        }
        let levels = &models.stream.levels;
        self.reads.discard_released(levels);
        self.loading.retain(|l| !levels.is_held(l.id));
        for id in ids {
            clear_slot(&mut self.ready, id);
            #[cfg(all(feature = "material-recipes", not(feature = "relief")))]
            self.recipes.release(id);
            #[cfg(all(feature = "shadows", any(feature = "material-recipes-cut", feature = "material-recipes-blend"), not(feature = "relief")))]
            self.cut.release(id);
            #[cfg(all(feature = "material-recipes-blend", not(feature = "relief")))]
            self.blend.release(id);
        }
        self.resident = self.resident.saturating_sub(freed);
    }
}
