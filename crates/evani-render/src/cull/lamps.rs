//! What lamp shadows (feature `lamp-shadows`) ask of the culling: the bounds
//! this frame's culling judged each mesh by.

use super::{CullStats, transformed};
use crate::mesh::BUILTIN_MESH_COUNT;

impl CullStats {
    /// Consume this frame's light bounds and keep their storage for the next plan.
    pub(super) fn recycle_lamps(&mut self, mut lamps: Vec<[f32; 4]>) {
        lamps.clear();
        self.lamps = lamps;
    }

    /// The bounding ball `[x, y, z, r]` of one mesh instance in the world, and
    /// a number that changes when the mesh itself does. No known bound: a ball
    /// round everything.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // the renderer is web-only; the tests call it
    pub(crate) fn mesh_ball(&self, id: u16, pos: [f32; 3], rot: [f32; 4], scale: [f32; 3]) -> ([f32; 4], u64) {
        let rev = usize::from(id).checked_sub(BUILTIN_MESH_COUNT).and_then(|i| self.slot_revs.get(i)).copied().unwrap_or(0);
        let s = self.mesh_sphere(id);
        let (c, r) = if s[3] > 0.0 { transformed(pos, rot, scale, s) } else { (pos, 1e6) };
        ([c[0], c[1], c[2], r], rev << 16 | u64::from(id))
    }
}
