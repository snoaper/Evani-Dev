//! Finished voxel steps are different from a smooth height query. Bake a
//! compact top map from the actual emitted quads, including the path blocks.
use super::{
    CROSSING_Z, Definition, Interpretation, LEDGES, Mesh, MeshInstance, MeshLibrary, ScenerySolids,
};
const STRIDE: usize = 384;
const ROWS: usize = 352;

pub(crate) struct DeckLevel {
    finish: fn(f32, f32, f32) -> f32,
    steps: Vec<f32>,
    bridge: [f32; 3],
}

impl DeckLevel {
    pub(super) fn new<T: Interpretation>(w: &Definition) -> Self {
        let [[_, west], [_, east]] = w.crossing().landings(w.river);
        Self {
            finish: T::walk_floor,
            steps: if T::BLOCKS {
                vec![f32::NEG_INFINITY; STRIDE * ROWS]
            } else {
                vec![]
            },
            bridge: [west, east, w.bridge.width * 0.5],
        }
    }
    fn col(x: f32) -> usize {
        ((x + 44.) * 4.).floor() as usize
    }
    fn row(z: f32) -> usize {
        ((z + 36.) * 4.).floor() as usize
    }
    fn rect(&mut self, x: f32, z: f32, u: f32, v: f32, y: f32) {
        for j in Self::row(z)..Self::row(v).min(ROWS) {
            for i in Self::col(x)..Self::col(u).min(STRIDE) {
                let top = &mut self.steps[j * STRIDE + i];
                *top = top.max(y);
            }
        }
    }
    pub(super) fn record_ground(&mut self, mesh: &Mesh) {
        if self.steps.is_empty() {
            return;
        }
        for q in mesh.vertices.as_chunks::<4>().0 {
            let [x, y, z, _, up, _] = q[0];
            if up == 1. {
                self.rect(x, z, q[2][0], q[2][2], y);
            }
        }
    }
    pub(super) fn record_pavers(&mut self, paving: &[MeshInstance]) {
        if self.steps.is_empty() {
            return;
        }
        for p in paving {
            let [x, y, z] = p.position;
            let [a, b, c] = p.scale.map(|s| s * 0.5);
            self.rect(x - a, z - c, x + a, z + c, y + b);
        }
    }
    pub(super) fn surface(&self, x: f32, z: f32, base: f32) -> f32 {
        self.ground(x, z, Some(base)).unwrap_or(base)
    }
    pub(crate) fn ground(&self, x: f32, z: f32, base: Option<f32>) -> Option<f32> {
        let [west, east, half] = self.bridge;
        if (west..=east).contains(&x) && z.abs() <= half
            || LEDGES
                .iter()
                .any(|b| (b.west..=b.east).contains(&x) && (z - CROSSING_Z).abs() <= b.half_depth)
        {
            return base;
        }
        let i = Self::col(x);
        let j = Self::row(z);
        let ground = if !self.steps.is_empty() && i < STRIDE && j < ROWS {
            let y = self.steps[j * STRIDE + i];
            y.is_finite().then_some(y)
        } else {
            base
        };
        ground.map(|y| (self.finish)(x, z, y))
    }
}

/// The voxel guild porch can extend into the next parcel. Derive additional
/// contacts from the actual vertical faces of the joined walls, stall and well.
pub(super) fn market(solids: &mut ScenerySolids, lib: &MeshLibrary, parts: &[MeshInstance]) {
    for p in parts {
        let Some(mesh) = lib.get(p.mesh) else {
            continue;
        };
        for q in mesh.vertices.as_chunks::<4>().0 {
            if q[0][4] != 0. {
                continue;
            }
            let center = std::array::from_fn(|i| (q[0][i] + q[2][i]) * 0.5 + p.position[i]);
            let size = std::array::from_fn(|i| (q[0][i] - q[2][i]).abs());
            if center[1] - size[1] * 0.5 < 1.66
                && center[1] + size[1] * 0.5 > 0.24
                && size[1] >= 0.20
            {
                solids.add(center, size);
            }
        }
    }
}
