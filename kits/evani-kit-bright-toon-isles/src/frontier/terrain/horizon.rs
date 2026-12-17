//! Broader samples continue the actual surrounding land beyond the walking
//! pages. All nodes are surveyed in absolute metres and can later become
//! resident. Shared edge samples close both the smooth and block versions.
use super::super::{Definition, Expanse, Key, MeshInstance, MeshLibrary, Parts, survey};
use super::*;
use std::collections::BTreeMap;

// Include the next watershed across a north/south road. Its farther
// shoulder closes the view down a valley when the near slopes diverge.
const SPAN: i64 = 7;
const SIDE: usize = 16;
const UNIT: i64 = 4;
const SECTOR: usize = (SIDE + 1) * (SIDE + 1);
const AXIS: usize = 2 * SPAN as usize * SIDE;
const COUNT: usize = AXIS + 1;

#[derive(Default)]
pub(in crate::frontier) struct Horizon {
    samples: BTreeMap<Key, Vec<Ground>>,
    parts: BTreeMap<usize, MeshInstance>,
    next: Option<Pending>,
}
struct Pending {
    centre: Key,
    nodes: Vec<Ground>,
    layers: Layers,
    row: usize,
}

fn coarse(p: &[Ground], i: usize, j: usize) -> Point {
    let k = i + j * COUNT;
    let dx = p[k - i.min(1)].height - p[k + (AXIS - i).min(1)].height;
    let dz = p[k - j.min(1) * COUNT].height - p[k + (AXIS - j).min(1) * COUNT].height;
    let m = (dx * dx + dz * dz + 64.).sqrt().recip();
    let g = p[k];
    Point {
        p: [(i * 4) as f32, g.height, (j * 4) as f32],
        n: [dx * m, 8. * m, dz * m],
        d: Point::layers(g, 8. * m),
    }
}

fn patch(out: &mut Layers, points: [Point; 4]) {
    let [a, b, c, d] = points;
    let kind = a.cover();
    if points
        .iter()
        .any(|v| v.d[0] < 0.224 || v.d[1] < 0. || v.d[2] < 0. || v.cover() != kind)
    {
        cut(out, [a, b, c], false);
        cut(out, [a, c, d], false);
    } else {
        let m = &mut out[kind];
        let index = a.push(m);
        b.push(m);
        c.push(m);
        d.push(m);
        m.indices
            .extend([index, index + 1, index + 2, index, index + 2, index + 3]);
    }
}

fn altitude(samples: &[Ground], i: usize, j: usize) -> f32 {
    let k = i + COUNT * j;
    (samples[k].height
        + samples[k + 1].height
        + samples[k + COUNT].height
        + samples[k + COUNT + 1].height)
        .round()
        * 0.25
}

fn step_face(m: &mut Mesh, a: P, b: P, other: f32) {
    let d = b[0] - a[0];
    let e = b[2] - a[2];
    let l = d.hypot(e).recip();
    let low = [a[0], other, a[2]];
    let high = [b[0], other, b[2]];
    if a[1] > other {
        quad(m, [low, high, b, a], [-e * l, 0., d * l]);
    } else if a[1] < other {
        quad(m, [a, b, high, low], [e * l, 0., -d * l]);
    }
}

fn adjacent(i: usize, j: usize) -> Option<usize> {
    let lo = AXIS / 2 - 2 * SIDE;
    let hi = AXIS / 2 + 2 * SIDE;
    if (lo..hi).contains(&j) {
        if i + 1 == lo {
            return Some(2);
        }
        if i == hi {
            return Some(0);
        }
    }
    if (lo..hi).contains(&i) {
        if j + 1 == lo {
            return Some(1);
        }
        if j == hi {
            return Some(3);
        }
    }
    None
}

impl Horizon {
    /// Retain the overlap. In motion, prepare at most two new sectors
    /// per fixed tick. On the first load, sample the complete neighbourhood.
    fn stage(&mut self, centre: Key, land: Expanse, w: &Definition, all: bool) {
        if self.next.as_ref().is_some_and(|p| p.centre == centre) {
            return;
        }
        self.next = None;
        let [a, d] = centre.map(|i| i - SPAN);
        self.samples
            .retain(|[x, z], _| (a..a + 2 * SPAN).contains(x) && (d..d + 2 * SPAN).contains(z));
        let mut prepared = 0;
        for i in 0..2 * SPAN {
            for j in 0..2 * SPAN {
                let key = [a + i, d + j];
                if let std::collections::btree_map::Entry::Vacant(slot) = self.samples.entry(key) {
                    let mut nodes = Vec::with_capacity(SECTOR);
                    for l in 0..=SIDE {
                        let z = key[1] as f64 * TILE + l as f64 * UNIT as f64;
                        for k in 0..=SIDE {
                            let x = key[0] as f64 * TILE + k as f64 * UNIT as f64;
                            let mut node = survey::field(w, land, x, z);
                            // The authored island is culled on distant views
                            // back down the road. Continue the coarse ground
                            // below it, retaining all shared perimeter nodes.
                            if x > -44. && x < 52. && z > -36. && z < 52. {
                                node.height = -1.;
                                node.road = 24.;
                                node.path = 24.;
                                node.pavement = 24.;
                            }
                            nodes.push(node);
                        }
                    }
                    slot.insert(nodes);
                    prepared += 1;
                    if !all && prepared >= 2 {
                        return;
                    }
                }
            }
        }
        let mut nodes = vec![land.sample(0., 0.); COUNT * COUNT];
        for (&[x, z], region) in &self.samples {
            for k in 0..=SIDE {
                let start = (x - a) as usize * SIDE + ((z - d) as usize * SIDE + k) * COUNT;
                let line = k * (SIDE + 1);
                nodes[start..start + SIDE + 1].copy_from_slice(&region[line..line + SIDE + 1]);
            }
        }
        self.next = Some(Pending {
            centre,
            nodes,
            layers: std::array::from_fn(|_| Mesh::default()),
            row: 0,
        });
    }
    pub(in crate::frontier) fn prepare(
        &mut self,
        w: &Definition,
        region: &super::super::Region,
        centre: Key,
    ) {
        self.stage(centre, region.survey, w, false);
        if let Some(job) = self.next.as_mut()
            && job.row < AXIS
        {
            Self::advance(job, w, region, 24);
        }
    }

    pub(in crate::frontier) fn emit(&self, out: &mut Parts, centre: Key, origin: Key) {
        let at = centre.map(|i| (i - SPAN) * TILE as i64);
        let offset = [(at[0] - origin[0]) as f32, 0., (at[1] - origin[1]) as f32];
        for &piece in self.parts.values() {
            out.push(MeshInstance {
                position: offset,
                ..piece
            });
        }
    }

    fn advance(job: &mut Pending, w: &Definition, region: &super::super::Region, rows: usize) {
        let nodes = &job.nodes;
        let out = &mut job.layers;
        let [a, d] = job.centre.map(|i| (i - SPAN) as f64 * TILE);
        let lo = AXIS / 2 - 2 * SIDE;
        let hi = AXIS / 2 + 2 * SIDE;
        let end = (job.row + rows).min(AXIS);
        for j in job.row..end {
            for i in 0..AXIS {
                if (lo..hi).contains(&i) && (lo..hi).contains(&j) {
                    continue;
                }
                let x = a + i as f64 * 4.;
                let z = d + j as f64 * 4.;
                // The installed pages cover the centre, so this cap only
                // appears when looking back at the island from a distance.
                let island = hub(x + 2., z + 2.);
                let mut corners = [
                    coarse(nodes, i, j),
                    coarse(nodes, i, j + 1),
                    coarse(nodes, i + 1, j + 1),
                    coarse(nodes, i + 1, j),
                ];
                let sample = nodes[i + j * COUNT];
                let rim = if island { None } else { adjacent(i, j) };
                if region.voxel {
                    let y = altitude(nodes, i, j);
                    let category = voxel_kind(sample, i as i32 * 8, j as i32 * 8);
                    let face = corners.map(|v| [v.p[0], y, v.p[2]]);
                    quad(&mut out[category], face, [0., 1., 0.]);
                    for (edge, (di, dj)) in
                        [(-1, 0), (0, 1), (1, 0), (0, -1)].into_iter().enumerate()
                    {
                        let p = face[edge];
                        let q = face[(edge + 1) % 4];
                        if Some(edge) == rim {
                            for k in 0..8 {
                                let point = |u: usize| {
                                    [
                                        p[0] + (q[0] - p[0]) * u as f32 / 8.,
                                        y,
                                        p[2] + (q[2] - p[2]) * u as f32 / 8.,
                                    ]
                                };
                                let left = point(k);
                                let right = point(k + 1);
                                let x = a + (left[0] + right[0]) as f64 * 0.5 + di as f64 * 0.25;
                                let z = d + (left[2] + right[2]) as f64 * 0.5 + dj as f64 * 0.25;
                                if let Some(neighbour) = region.joining_height(x, z) {
                                    step_face(&mut out[BANK], left, right, neighbour);
                                }
                            }
                        } else if let (Some(u), Some(v)) =
                            (i.checked_add_signed(di), j.checked_add_signed(dj))
                            && u < AXIS
                            && v < AXIS
                        {
                            let other = altitude(nodes, u, v);
                            if y > other {
                                step_face(&mut out[BANK], p, q, other);
                            }
                        }
                    }
                } else if let Some(edge) = rim {
                    // Match all four one-metre intervals at this edge.
                    // Subdivide the opposite edge linearly to preserve it.
                    corners.rotate_left(edge);
                    let [p, q, t, h] = corners;
                    let mut last = p;
                    for k in 1..=4 {
                        let u = k as f32 * 0.25;
                        let mut v = p.mix(q, u);
                        let x = a + v.p[0] as f64;
                        let z = d + v.p[2] as f64;
                        let ground = survey::field(w, region.survey, x, z);
                        v.p[1] = ground.height;
                        v.d = Point::layers(ground, v.n[1]);
                        patch(out, [last, v, h.mix(t, u), h.mix(t, u - 0.25)]);
                        last = v;
                    }
                } else {
                    patch(out, corners);
                }
            }
        }
        job.row = end;
    }
    pub(in crate::frontier) fn refresh(
        &mut self,
        lib: &mut MeshLibrary,
        w: &Definition,
        region: &super::super::Region,
        centre: Key,
    ) -> Result<(), String> {
        self.stage(centre, region.survey, w, true);
        let Some(mut pending) = self.next.take() else {
            return Err("Missing regional survey".into());
        };
        Self::advance(&mut pending, w, region, AXIS);
        let out = pending.layers;
        for (i, m) in out.into_iter().enumerate() {
            if m.indices.is_empty() {
                if let Some(old) = self.parts.remove(&i) {
                    lib.remove(old.mesh);
                }
            } else if let Some(old) = self.parts.get(&i) {
                if !lib.replace(old.mesh, m) {
                    return Err("Lost horizon mesh".into());
                }
            } else {
                let id = lib.try_add(m).map_err(|e| e.to_string())?;
                let (material, [r, g, b]) = region.palette[i];
                let piece = MeshInstance {
                    material,
                    color: [r, g, b, 1.],
                    ..MeshInstance::new(id, [0.; 3])
                };
                self.parts.insert(i, piece);
            }
        }
        Ok(())
    }
}
