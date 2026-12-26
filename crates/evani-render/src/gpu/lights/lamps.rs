//! Lamps on the GPU (features `lamps` and `lamp-shadows`; what they are and
//! which get shadow maps is `crate::lamp`). A child of `lights`, because a
//! lamp is a light: record `k` of the lamp list belongs to light `k`, and the
//! light's last float (1) says there is one. The lights' group gains the list
//! (binding 2), the array of depth maps (3) and its sampler (4).

use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamRegistry};

#[cfg(feature = "lamp-shadows")]
use super::super::pipelines::Layouts;
use super::{LightLayouts, MAX_LIGHTS};
use crate::lamp::{self, HEAD_WORDS, LAMP_WORDS};
use crate::world::RenderWorld;

const _: () = assert!(lamp::wgsl::MAX_LAMPS == MAX_LIGHTS);
const WORDS: usize = HEAD_WORDS + MAX_LIGHTS * LAMP_WORDS;

/// The lamp list and, with `lamp-shadows`, the maps.
pub struct LampGpu {
    pub(super) buf: wgpu::Buffer,
    words: Box<[f32; WORDS]>,
    /// `render.lamps.shine`, looked up on the first frame.
    shine: Option<F32Param>,
    #[cfg(feature = "lamp-shadows")]
    pub(in crate::gpu) maps: Maps,
}

impl LampGpu {
    pub(super) fn new(device: &wgpu::Device) -> Self {
        Self {
            buf: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("evani.lamps"),
                size: (WORDS * 4) as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            words: Box::new([0.0; WORDS]),
            shine: None,
            #[cfg(feature = "lamp-shadows")]
            maps: Maps::new(device),
        }
    }

    /// Upload the lamps among the frame's lights (`pick`: indices into
    /// `rw.lights`, in the order of the records in `lights`) and mark them
    /// there.
    pub(super) fn write(&mut self, queue: &wgpu::Queue, world: &World, rw: &RenderWorld, pick: &[usize], lights: &mut [f32]) {
        if rw.lamps.is_empty() {
            return;
        }
        let reg = world.res::<ParamRegistry>();
        if self.shine.is_none() {
            self.shine = reg.f32_handle("render.lamps.shine");
        }
        let shine = self.shine.map_or(lamp::SHINE, |h| reg.f32(h));
        let (head, list) = self.words.split_at_mut(HEAD_WORDS);
        if let Some(head) = head.first_chunk_mut::<HEAD_WORDS>() {
            #[cfg(feature = "lamp-shadows")]
            lamp::shadow::write_head(head, self.maps.setup.as_ref(), shine);
            #[cfg(not(feature = "lamp-shadows"))]
            {
                *head = [0.0; HEAD_WORDS];
                head[5] = shine;
            }
        }
        let records = list.as_chunks_mut::<LAMP_WORDS>().0.iter_mut();
        let mut used = HEAD_WORDS;
        for (slot, ((out, light), &i)) in records.zip(lights.as_chunks_mut::<8>().0).zip(pick).enumerate() {
            let Some(k) = lamp::lamp_of(&rw.lamps, i) else {
                continue;
            };
            light[7] = 1.0;
            used = HEAD_WORDS + (slot + 1) * LAMP_WORDS;
            let l = &rw.lamps[k].1;
            lamp::write_lamp(out, l);
            #[cfg(feature = "lamp-shadows")]
            self.maps.write(out, k, l);
        }
        // The shader tests light[7] before using a lamp record. Plain
        // lights beyond the last selected lamp need no matching upload.
        if used > HEAD_WORDS {
            queue.write_buffer(&self.buf, 0, bytemuck::cast_slice(&self.words[..used]));
        }
    }
}

/// The lights' bind group with the lamps' bindings.
pub(super) fn group(
    device: &wgpu::Device,
    layouts: &LightLayouts,
    lights: &wgpu::Buffer,
    #[cfg(feature = "clustered")] clusters: &wgpu::Buffer,
    lamps: &LampGpu,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("evani.lights"),
        layout: &layouts.lights,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: lights.as_entire_binding() },
            #[cfg(feature = "clustered")]
            wgpu::BindGroupEntry { binding: 1, resource: clusters.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: lamps.buf.as_entire_binding() },
            #[cfg(feature = "lamp-shadows")]
            wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&lamps.maps.array) },
            #[cfg(feature = "lamp-shadows")]
            wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::Sampler(&lamps.maps.cmp) },
        ],
    })
}

#[cfg(feature = "lamp-shadows")]
pub use shadows::{CMP, MAP, Maps};

#[cfg(feature = "lamp-shadows")]
mod shadows {
    use super::{LAMP_WORDS, Layouts, group};
    use crate::cull::Planes;
    use crate::gpu::lights::LightGpu;
    use crate::lamp::shadow::{Caster, Face, FaceBatch, Layers, Planned, Setup, ShadeParams, write_shadow};
    use crate::lamp::Lamp;

    const fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
        wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::FRAGMENT, ty, count: None }
    }

    /// The depth maps, one layer a face.
    pub const MAP: wgpu::BindGroupLayoutEntry = entry(
        3,
        wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Depth,
            view_dimension: wgpu::TextureViewDimension::D2Array,
            multisampled: false,
        },
    );
    /// Their comparison sampler.
    pub const CMP: wgpu::BindGroupLayoutEntry = entry(4, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison));

    /// The lamps' shadow maps, and this frame's plan for them (filled by
    /// `gpu/frame/lamps.rs`; every list keeps its storage between frames).
    pub struct Maps {
        pub(super) cmp: wgpu::Sampler,
        /// Every layer, as the shader reads it (a 1x1 map until a lamp casts).
        pub(super) array: wgpu::TextureView,
        /// Each layer, as it is drawn into.
        pub(in crate::gpu) targets: Vec<wgpu::TextureView>,
        res: u32,
        pub(in crate::gpu) params: Option<ShadeParams>,
        /// This frame's settings (`None`: no lamp shadows).
        pub(in crate::gpu) setup: Option<Setup>,
        pub(in crate::gpu) plan: Vec<Planned>,
        /// Is anything the lamp lights on screen? One a planned lamp.
        pub(in crate::gpu) seen: Vec<bool>,
        pub(in crate::gpu) eyes: Vec<[f32; 3]>,
        pub(in crate::gpu) views: Vec<Planes>,
        pub(in crate::gpu) layers: Layers,
        pub(in crate::gpu) batch: FaceBatch,
        /// What may cast: the frame's mesh instances and model instances.
        pub(in crate::gpu) meshes: Vec<Caster>,
        #[cfg(feature = "models")]
        pub(in crate::gpu) models: Vec<Caster>,
        /// Faces to draw this frame, each with its uniform's offset.
        pub(in crate::gpu) draw: Vec<(Face, u32)>,
    }

    fn texture(device: &wgpu::Device, res: u32, layers: u32) -> (wgpu::Texture, wgpu::TextureView) {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("evani.lamp_maps"),
            size: wgpu::Extent3d { width: res, height: res, depth_or_array_layers: layers },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let array = tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
        (tex, array)
    }

    impl Maps {
        pub(super) fn new(device: &wgpu::Device) -> Self {
            Self {
                cmp: device.create_sampler(&wgpu::SamplerDescriptor {
                    label: Some("evani.lamp_cmp"),
                    mag_filter: wgpu::FilterMode::Linear,
                    min_filter: wgpu::FilterMode::Linear,
                    compare: Some(wgpu::CompareFunction::LessEqual),
                    ..Default::default()
                }),
                array: texture(device, 1, 1).1,
                targets: Vec::new(),
                res: 0,
                params: None,
                setup: None,
                plan: Vec::new(),
                seen: Vec::new(),
                eyes: Vec::new(),
                views: Vec::new(),
                layers: Layers::default(),
                batch: FaceBatch::default(),
                meshes: Vec::new(),
                #[cfg(feature = "models")]
                models: Vec::new(),
                draw: Vec::new(),
            }
        }

        /// Room for `faces` maps of the setup's size. They are made in
        /// doubling steps up to what the tier allows, so a game with one torch
        /// holds one map. True when they were made anew (and are empty).
        pub(in crate::gpu) fn ensure(&mut self, device: &wgpu::Device, s: &Setup, faces: u32) -> bool {
            if self.res == s.res && self.targets.len() as u32 >= faces && self.targets.len() as u32 <= s.faces {
                return false;
            }
            let n = faces.next_power_of_two().min(s.faces).max(faces);
            let (tex, array) = texture(device, s.res, n);
            self.targets = (0..n)
                .map(|i| {
                    tex.create_view(&wgpu::TextureViewDescriptor {
                        dimension: Some(wgpu::TextureViewDimension::D2),
                        base_array_layer: i,
                        array_layer_count: Some(1),
                        ..Default::default()
                    })
                })
                .collect();
            self.array = array;
            self.res = s.res;
            self.layers.reset(n);
            true
        }

        /// A lower tier can turn maps off altogether. In that case there is
        /// no next `ensure` to replace the old depth array. Keep compatible
        /// maps when lamps are merely out of view.
        pub(in crate::gpu) fn release_if_over_budget(&mut self, device: &wgpu::Device, tier: &evani_core::tiers::TierPreset) -> bool {
            if self.layers.fits_tier(self.res, tier) {
                return false;
            }
            self.array = texture(device, 1, 1).1;
            self.targets.clear();
            self.res = 0;
            self.layers.reset(0);
            true
        }

        /// Lamp `k`'s shadow into its record, if it has one this frame.
        pub(super) fn write(&self, out: &mut [f32; LAMP_WORDS], k: usize, l: &Lamp) {
            let Some(s) = &self.setup else {
                return;
            };
            let mut first = 0;
            for p in &self.plan {
                let next = first + p.faces as usize;
                if p.lamp == k {
                    if let Some(at) = self.batch.layers().get(first..next) {
                        write_shadow(out, l, p, at, s);
                    }
                    return;
                }
                first = next;
            }
        }
    }

    impl LightGpu {
        /// Bind the maps made anew.
        pub(in crate::gpu) fn rebind(&mut self, device: &wgpu::Device, layouts: &Layouts) {
            self.bg = group(device, &layouts.lights, &self.buf, #[cfg(feature = "clustered")] &self.bin.clusters, &self.lamps);
        }
    }
}
