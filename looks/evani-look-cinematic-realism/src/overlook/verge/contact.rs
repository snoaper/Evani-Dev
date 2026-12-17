//! Bind each specimen's actual root perimeter to the triangulated survey.
//! This is done when a patch is admitted to the cache. Walking or turning
//! never incurs a second floor query for an existing plant.
use super::*;

pub(super) struct Footprint {
    ring: [P; 8],
}

impl Footprint {
    pub(super) fn measure(lib: &MeshLibrary, model: &Parts, threshold: f32) -> Self {
        let mut ring = [[0.; 3]; 8];
        let dirs: [P; 8] = std::array::from_fn(|i| radial(i as f32 * TAU / 8.));
        let mut best = [f32::NEG_INFINITY; 8];
        for part in model {
            let Some(mesh) = lib.get(part.mesh) else {
                continue;
            };
            for &[x, y, z, ..] in &mesh.vertices {
                if y > threshold {
                    continue;
                }
                let p = [x, y, z];
                for (i, &axis) in dirs.iter().enumerate() {
                    let reach = dot(p, axis);
                    if reach > best[i] {
                        best[i] = reach;
                        ring[i] = p;
                    }
                }
            }
        }
        Self { ring }
    }

    pub(super) fn anchor(&self, plan: &Country, root: &mut Root) {
        let [x, _, z] = root.at;
        let [i, j, k, w] = root.rotation;
        let rot = [i, j, k];
        let mut soil = root.at[1];
        // Full-grown and thinning plants keep this same horizontal span.
        for point in self.ring {
            let p = std::array::from_fn(|n| point[n] * root.scale[n]);
            let t = mul(cross(rot, p), 2.);
            let [u, y, v] = add(p, add(mul(t, w), cross(rot, t)));
            soil = soil.min(plan.height(x + u, -z - v) - y - 0.0075);
        }
        root.at[1] = soil;
    }
}
