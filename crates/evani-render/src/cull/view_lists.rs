//! One instance stream, with independent forward and shadow index ranges.
//!
//! The camera prefix of each mesh is in submission order, meshes before
//! decals. Shadow-only instances follow in far / both / near order. Thus
//! each light-only tail is contiguous, and common instances can be drawn
//! directly from the prefix without changing the order of potentially
//! overlapping camera fragments. A fragmented light can move its casters
//! to the sorted tail instead. Both lights share that copy where possible.
//! Shadow passes only write depth. Their draw order within a slot is immaterial.

use super::{CullStats, MAX_VIEWS, Planes, inside, planes, transformed};
use crate::math::Mat4;
use crate::mesh::{MESH_SLOTS, MeshId, MeshLibrary};
use crate::shaders::{self, InstanceRaw};
use crate::world::{MeshInstance, RenderWorld};
use bytemuck::Zeroable;
use evani_core::ecs::World;
use std::ops::Range;

const CAMERA: u8 = 1;
const FAR: u8 = 2;
const NEAR: u8 = 4;

/// Final shadow projections, after fitting, atlas resizing and snapping.
/// Jitter is the optional camera capture offset in pixels. The unjittered
/// view is also retained because the AO depth prepass uses it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Projections<'a> {
    pub far: Option<&'a Mat4>,
    pub near: Option<&'a Mat4>,
    pub jitter: Option<[f32; 2]>,
}

struct Frusta {
    views: [Planes; MAX_VIEWS * 2],
    len: usize,
    far: Option<Planes>,
    near: Option<Planes>,
    active: u8,
    #[cfg(feature = "lamp-shadows")]
    lamps: Vec<[f32; 4]>,
}

impl Frusta {
    fn new(rw: &RenderWorld, size: [u32; 2], p: Projections<'_>) -> Self {
        let mut f = Self {
            views: [[[0.; 4]; 6]; MAX_VIEWS * 2],
            len: 0,
            #[cfg(feature = "lamp-shadows")]
            lamps: Vec::new(),
            far: p.far.map(planes),
            near: p.near.map(planes),
            active: CAMERA
                | if p.far.is_some() { FAR } else { 0 }
                | if p.near.is_some() { NEAR } else { 0 },
        };
        // Same conservative fallback as cull::run when a game supplies
        // more views than the fixed-size frustum array supports.
        if rw.views.len() > MAX_VIEWS {
            return f;
        }
        let mut add = |camera: &evani_core::camera::CameraPose, extent: [u32; 2]| {
            let vp = shaders::view_proj(camera, extent[0] as f32 / extent[1].max(1) as f32);
            f.views[f.len] = planes(&vp);
            f.len += 1;
            if let Some(jitter) = p.jitter {
                f.views[f.len] = planes(&shaders::jitter_view_proj(&vp, jitter, extent));
                f.len += 1;
            }
        };
        if rw.views.is_empty() {
            add(&rw.camera, size);
        }
        for view in &rw.views {
            let px = view.pixels(size);
            add(&view.camera, [px[2] as u32, px[3] as u32]);
        }
        f
    }

    #[inline]
    fn visibility(&self, c: [f32; 3], r: f32) -> u8 {
        if self.len == 0 {
            return self.active;
        }
        let mut mask = 0;
        if self.views[..self.len].iter().any(|p| inside(p, c, r)) {
            mask |= CAMERA;
        }
        // A lamp caster joins the camera list. A visible item is already there.
        #[cfg(feature = "lamp-shadows")]
        if mask == 0
            && self
                .lamps
                .iter()
                .any(|b| crate::lamp::shadow::touch(*b, [c[0], c[1], c[2], r]))
        {
            mask |= CAMERA;
        }
        if self.far.as_ref().is_some_and(|p| inside(p, c, r)) {
            mask |= FAR;
        }
        if self.near.as_ref().is_some_and(|p| inside(p, c, r)) {
            mask |= NEAR;
        }
        mask
    }

    fn classify(&self, m: &MeshInstance, stats: &CullStats) -> u8 {
        let sphere = stats.mesh_sphere(m.mesh.0);
        if self.len == 0 || sphere[3] <= 0. {
            return self.active;
        }
        let (c, r) = transformed(m.position, m.rotation, m.scale, sphere);
        self.visibility(c, r)
    }
}

/// A non-empty instance range for one indexed mesh in the frame stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub slot: usize,
    pub instances: Range<u32>,
}

// Reserve one draw for the light-only tail, plus three spans in the
// camera prefix. At four distinct spans, copying that light's shared
// casters saves at least three draw calls while preserving exact camera
// order. Never duplicate a record separately for both cascades.
const PREFIX_RUNS: u8 = 3;

// Most frames use only a fraction of the available mesh IDs. Track those
// IDs in at most 520 bytes, and visit them in ascending order in both passes.
struct Occupied([u64; MESH_SLOTS.div_ceil(64)]);

impl Occupied {
    fn new() -> Self {
        Self([0; MESH_SLOTS.div_ceil(64)])
    }

    #[inline]
    fn insert(&mut self, slot: usize) {
        self.0[slot / 64] |= 1 << (slot % 64);
    }

    #[inline]
    fn visit(&self, mut visit: impl FnMut(usize)) {
        for (i, &bits) in self.0.iter().enumerate() {
            let base = i * 64;
            // A full word needs no per-slot bit scan.
            if bits == u64::MAX {
                for slot in base..base + 64 {
                    visit(slot);
                }
            } else {
                let mut word = bits;
                while word != 0 {
                    visit(base + word.trailing_zeros() as usize);
                    word &= word - 1;
                }
            }
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Slot {
    // Camera prefix, far-only tail, shared tail, near-only tail.
    ends: [u32; 4],
    // Potential tail counts for camera casters in a fragmented slot.
    shared: [u32; 3],
    previous: u8,
    starts: [u8; 2],
    compact: u8,
}

impl Slot {
    // Only the first item in each bucket needs to mark the slot occupied.
    // This bounds bitmap writes to four per mesh even for huge instance runs.
    fn count(&mut self, mask: u8) -> bool {
        if mask & CAMERA == 0 {
            let count = &mut self.ends[bucket(mask)];
            *count += 1;
            return *count == 1;
        }
        self.ends[0] += 1;
        if mask != CAMERA {
            self.shared[bucket(mask & !CAMERA) - 1] += 1;
            let starts = mask & !self.previous;
            for (counter, bit) in self.starts.iter_mut().zip([FAR, NEAR]) {
                if starts & bit != 0 {
                    *counter = counter.saturating_add(1);
                }
            }
        }
        self.previous = mask;
        self.ends[0] == 1
    }

    fn offsets(&mut self, total: &mut u32) {
        for (starts, bit) in self.starts.into_iter().zip([FAR, NEAR]) {
            if starts > PREFIX_RUNS {
                self.compact |= bit;
            }
        }
        if self.compact != 0 {
            for (n, mask) in self.shared.into_iter().zip([FAR, FAR | NEAR, NEAR]) {
                if mask & self.compact != 0 {
                    self.ends[bucket(mask & self.compact)] += n;
                }
            }
        }
        for end in &mut self.ends {
            let count = *end;
            *end = *total;
            *total += count;
        }
    }

    #[inline]
    fn next(&mut self, bucket: usize) -> usize {
        let i = self.ends[bucket];
        self.ends[bucket] += 1;
        i as usize
    }
}

/// One upload. A normal instance has one GPU record. A camera-visible
/// caster in a fragmented slot may have one additional copy, shared by
/// the compacted lights. At most four draws per slot per light and one
/// per camera. Reuses all storage between frames.
#[derive(Default)]
pub struct ViewLists {
    camera: Vec<Run>,
    far: Vec<Run>,
    near: Vec<Run>,
    masks: Vec<u8>,
    packed: Vec<u8>,
    cursors: Vec<Slot>,
    #[cfg(feature = "resident-instances")]
    origins: Vec<u32>,
}

impl ViewLists {
    /// Camera union shared by forward views and the AO depth prepass.
    pub fn camera(&self) -> &[Run] {
        &self.camera
    }
    /// Casters for the sole light map or the far cascade of the atlas.
    pub fn far(&self) -> &[Run] {
        &self.far
    }
    /// Casters for the optional second cascade.
    pub fn near(&self) -> &[Run] {
        &self.near
    }

    /// Index into the immutable mesh source per packed row, or u32::MAX
    /// for ordinary meshes and decals. Empty when no source is attached.
    #[cfg(all(feature = "resident-instances", any(target_arch = "wasm32", test)))]
    pub(crate) fn origins(&self) -> &[u32] {
        &self.origins
    }

    /// Cull once and pack all retained meshes and decals. Models still
    /// go through their own packer, with the union of active frusta.
    pub fn prepare(
        &mut self,
        world: &World,
        rw: &mut RenderWorld,
        size: [u32; 2],
        projections: Projections<'_>,
        out: &mut Vec<InstanceRaw>,
    ) {
        self.prepare_with_coverage(world, rw, size, projections, out);
    }

    /// Also return whether all camera-visible uploads are opaque. The
    /// value belongs to this frame, independent of extra caster copies.
    pub(crate) fn prepare_with_coverage(
        &mut self,
        world: &World,
        rw: &mut RenderWorld,
        size: [u32; 2],
        projections: Projections<'_>,
        out: &mut Vec<InstanceRaw>,
    ) -> bool {
        let f = Frusta::new(rw, size, projections);
        let mut stats = world.res_mut::<CullStats>();
        #[cfg(feature = "lamp-shadows")]
        let f = Frusta {
            lamps: core::mem::take(&mut stats.lamps),
            ..f
        };
        if f.len != 0 {
            stats.refresh(world.try_res::<MeshLibrary>().as_deref());
        }
        let before = rw.meshes.len() + rw.decals.len();
        self.masks.clear();
        let mut culled = 0;
        let mut occupied = Occupied::new();
        self.cursors.resize(MESH_SLOTS, Slot::default());
        let mut keep = |m: &MeshInstance, immutable: bool| {
            let mask = f.classify(m, &stats);
            if mask == 0 {
                culled += 1;
                // Ordinary draws are removed by retain. The immutable
                // slice stays intact, so keep its masks aligned by index.
                if immutable {
                    self.masks.push(0);
                }
                return false;
            }
            // Ground planes receive shadows and participate in camera
            // depth. Never upload a plane kept solely for the light.
            let mask = if m.mesh == MeshId::PLANE {
                mask & CAMERA
            } else {
                mask
            };
            self.masks.push(mask);
            let slot = usize::from(m.mesh.0);
            if mask != 0 && slot < MESH_SLOTS && self.cursors[slot].count(mask) {
                occupied.insert(slot);
            }
            true
        };
        rw.meshes.retain(|m| keep(m, false));
        #[cfg(feature = "resident-instances")]
        let before = if let Some(source) = &rw.resident_meshes {
            let meshes = source.as_slice();
            for m in meshes {
                keep(m, true);
            }
            before + meshes.len()
        } else {
            before
        };
        rw.decals.retain(|m| keep(m, false));
        if f.len == 0 {
            stats.judged = 0;
            stats.culled = 0;
        } else {
            stats.judged = before as u32;
            stats.culled = culled;
            #[cfg(feature = "models")]
            super::cull_models(world, &mut stats, &|c, r| f.visibility(c, r) != 0);
        }
        #[cfg(feature = "lamp-shadows")]
        stats.recycle_lamps(f.lamps);
        drop(stats);
        self.pack(rw, out, f.active, &occupied)
    }

    fn pack(
        &mut self,
        rw: &RenderWorld,
        out: &mut Vec<InstanceRaw>,
        active: u8,
        occupied: &Occupied,
    ) -> bool {
        // Counting sort. The same table holds counts, then write cursors
        // and finally the exclusive end of every bucket in slot order.
        let mut total = 0;
        occupied.visit(|slot| {
            self.cursors[slot].offsets(&mut total);
        });
        // All retained slots are assigned below, including compact copies.
        out.resize(total as usize, InstanceRaw::zeroed());
        let mut opaque = true;
        self.packed.resize(total as usize, 0);
        let mut pack = |m: &MeshInstance, mask: u8, pad: f32| {
            let slot = usize::from(m.mesh.0);
            if mask == 0 || slot >= self.cursors.len() {
                return None;
            }
            let row = &mut self.cursors[slot];
            let mut raw = shaders::instance_raw(m);
            raw.pad = pad;
            let index = row.next(bucket(mask));
            out[index] = raw;
            if mask & CAMERA != 0 {
                opaque &= shaders::opaque_instance(m);
                self.packed[index] = mask;
                let copy = mask & row.compact;
                if copy != 0 {
                    let extra = row.next(bucket(copy));
                    out[extra] = raw;
                    return Some((index, Some(extra)));
                }
            }
            Some((index, None))
        };

        let mut masks = self.masks.iter().copied();
        for (m, mask) in rw.meshes.iter().zip(&mut masks) {
            pack(m, mask, 0.);
        }
        #[cfg(feature = "resident-instances")]
        {
            self.origins.clear();
            if let Some(source) = &rw.resident_meshes {
                self.origins.resize(total as usize, u32::MAX);
                for (i, (m, mask)) in source.as_slice().iter().zip(&mut masks).enumerate() {
                    if let Some((index, copy)) = pack(m, mask, 0.) {
                        self.origins[index] = i as u32;
                        if let Some(extra) = copy {
                            self.origins[extra] = i as u32;
                        }
                    }
                }
            }
        }
        let bias = crate::depth::toward_camera(shaders::DECAL_DEPTH_OFFSET);
        for (m, mask) in rw.decals.iter().zip(masks) {
            pack(m, mask, bias);
        }

        self.camera.clear();
        self.far.clear();
        self.near.clear();
        let mut start = 0;
        occupied.visit(|slot| {
            // Reset just the rows used this frame, ready for the next count.
            let row = std::mem::take(&mut self.cursors[slot]);
            let [end, far_only, both, next] = row.ends;
            debug_assert!(start < next);
            if start < end {
                self.camera.push(Run {
                    slot,
                    instances: start..end,
                });
            }
            if active & FAR != 0 {
                caster_runs(
                    &mut self.far,
                    slot,
                    &self.packed,
                    if row.compact & FAR != 0 {
                        end..end
                    } else {
                        start..end
                    },
                    end..both,
                    FAR,
                );
            }
            if active & NEAR != 0 {
                caster_runs(
                    &mut self.near,
                    slot,
                    &self.packed,
                    if row.compact & NEAR != 0 {
                        end..end
                    } else {
                        start..end
                    },
                    far_only..next,
                    NEAR,
                );
            }
            start = next;
        });
        opaque
    }
}

#[inline]
fn bucket(mask: u8) -> usize {
    if mask & CAMERA != 0 {
        0
    } else if mask == FAR {
        1
    } else if mask == NEAR {
        3
    } else {
        2
    }
}

/// Preserve the visible prefix's order, joining adjacent shared casters
/// and merging the last span into the light-only tail when possible.
fn caster_runs(
    dst: &mut Vec<Run>,
    slot: usize,
    masks: &[u8],
    camera: Range<u32>,
    tail: Range<u32>,
    bit: u8,
) {
    let mut at = camera.start;
    while at < camera.end {
        if masks[at as usize] & bit == 0 {
            at += 1;
            continue;
        }
        let start = at;
        at += 1;
        while at < camera.end && masks[at as usize] & bit != 0 {
            at += 1;
        }
        if at == tail.start {
            dst.push(Run {
                slot,
                instances: start..tail.end,
            });
            return;
        }
        dst.push(Run {
            slot,
            instances: start..at,
        });
    }
    if !tail.is_empty() {
        dst.push(Run {
            slot,
            instances: tail,
        });
    }
}

#[cfg(test)]
mod tests;
