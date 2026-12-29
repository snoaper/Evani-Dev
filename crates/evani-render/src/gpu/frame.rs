//! One live GPU device and everything built on it: surface, layouts,
//! uniform ring, meshes, atlas, graph targets, pipelines and timing, plus
//! the per-frame graph walk.

use bytemuck::Pod;
use evani_core::ecs::World;
use evani_core::overlay::{ErrorLog, RenderStats};
use evani_core::params::ParamRegistry;
use evani_core::plugin::LookData;
use evani_core::quality::QualityState;
use evani_core::tiers::Tiers;

use super::pipelines::{self, Formats, Layouts, Pipelines};
use super::timing::Timer;
use super::Init;
use crate::atlas::{SHEET_ORIGIN, atlas_size, build_atlas};
use crate::control::{QualityDriver, render_size, render_size_exact};
use crate::graph::{RenderGraph, TargetKind};
#[cfg(feature = "forward")]
use crate::mesh::{self, MESH_SLOTS};
use crate::post::{Blend, PostEffect, PostEffects, PostRecorder};
use crate::shaders::{self, FRAME_WORDS, SpriteRaw};
#[cfg(feature = "forward")]
use crate::shaders::{InstanceRaw, Shading};
#[cfg(feature = "forward")]
use crate::shadow::{self, ShadowParams};
use crate::world::{RenderWorld, SpriteSheet};
use crate::RenderParams;

#[cfg(feature = "resident-instances")]
mod resident;

/// Uniform ring: three regions (one per frame in flight), 256-byte slots.
const REGION: usize = 64 * 1024;
const REGIONS: usize = 3;
const ALIGN: usize = 256;
/// Binding window of the post/engine uniforms (`MAX_UNIFORM_WORDS` floats).
const SMALL_BINDING: u64 = 256;
const FRAME_BINDING: u64 = (FRAME_WORDS * 4) as u64;

struct Ring {
    buf: wgpu::Buffer,
    staging: Vec<u8>,
    region: usize,
    overflowed: bool,
}

impl Ring {
    fn new(device: &wgpu::Device) -> Self {
        Self {
            buf: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("evani.uniforms"),
                size: (REGION * REGIONS) as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            staging: Vec::with_capacity(REGION),
            region: 0,
            overflowed: false,
        }
    }

    fn begin(&mut self) {
        self.region = (self.region + 1) % REGIONS;
        self.overflowed = false;
        self.staging.clear();
    }

    /// Append one uniform struct; returns its dynamic offset.
    fn push(&mut self, words: &[f32]) -> u32 {
        let start = self.staging.len();
        let need = (words.len() * 4).div_ceil(ALIGN).max(1) * ALIGN;
        // Room for the largest binding window after the last slot.
        if start + need + FRAME_BINDING as usize > REGION {
            self.overflowed = true;
            return (self.region * REGION) as u32;
        }
        self.staging.extend_from_slice(bytemuck::cast_slice(words));
        self.staging.resize(start + need, 0);
        (self.region * REGION + start) as u32
    }

    /// Tone is reserved first. Only after recording the scene and post
    /// draws do we know whether it can skip the fade resolve.
    fn mark_tone_opaque(&mut self, offset: u32) {
        if !self.overflowed {
            let start = offset as usize - self.region * REGION;
            self.staging[start + 8..start + 12].copy_from_slice(&1f32.to_ne_bytes());
        }
    }

    fn upload(&self, queue: &wgpu::Queue) {
        if !self.staging.is_empty() {
            queue.write_buffer(&self.buf, (self.region * REGION) as u64, &self.staging);
        }
    }
}

/// A growable vertex buffer filled from a reused CPU staging vector of `Pod`
/// instances.
struct Stream<T> {
    buf: wgpu::Buffer,
    cap: u64,
    /// Instances of the current frame; reused, so a steady scene allocates
    /// nothing.
    staging: Vec<T>,
    label: &'static str,
}

impl<T: Pod> Stream<T> {
    fn new(device: &wgpu::Device, label: &'static str, cap: u64) -> Self {
        Self {
            buf: Self::make(device, label, cap),
            cap,
            staging: Vec::with_capacity(cap as usize / size_of::<T>()),
            label,
        }
    }

    fn make(device: &wgpu::Device, label: &'static str, cap: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: cap,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// One `write_buffer` of the whole staging vector as bytes; the buffer
    /// grows geometrically (next power of two) when the frame needs more.
    fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        let bytes: &[u8] = bytemuck::cast_slice(&self.staging);
        let n = bytes.len() as u64;
        if n == 0 {
            return;
        }
        if n > self.cap {
            self.cap = n.next_power_of_two();
            self.buf = Self::make(device, self.label, self.cap);
        }
        queue.write_buffer(&self.buf, 0, bytes);
    }
}

/// One graph target's texture.
struct Target {
    name: &'static str,
    transient: bool,
    key: PoolKey,
    tex: wgpu::Texture,
    view: wgpu::TextureView,
    size: [u32; 2],
    /// Layout-A bind group sampling it (colour targets only).
    bg: Option<wgpu::BindGroup>,
    /// Layout-AD bind group: the same plus the scene depth (colour targets
    /// only, when a depth target exists).
    bg_depth: Option<wgpu::BindGroup>,
}

/// 4x MSAA forward targets at the `hdr` size: colour (resolved into
/// `hdr`) and depth (resolved into `depth` only when an effect reads it).
#[cfg(feature = "forward")]
struct Msaa {
    size: [u32; 2],
    _color: wgpu::Texture,
    color: wgpu::TextureView,
    _depth: wgpu::Texture,
    depth: wgpu::TextureView,
    /// The 4x depth for the depth-resolve pass (layout DMS).
    depth_bg: wgpu::BindGroup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PoolKey {
    w: u32,
    h: u32,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
}

pub struct Gpu {
    _instance: wgpu::Instance,
    pub device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    pub adapter_name: String,
    max_dim: u32,
    encode_srgb: bool,
    formats: Formats,
    layouts: Layouts,
    sampler: wgpu::Sampler,
    ring: Ring,
    /// Forward frame uniform (layout B, 656-byte window).
    #[cfg(feature = "forward")]
    #[cfg_attr(feature = "shadows", allow(dead_code))]
    frame_bg: wgpu::BindGroup,
    /// Uniform-only effects (layout B, 256-byte window).
    small_bg: wgpu::BindGroup,
    /// Uniform plus scene depth (layout BD), rebuilt with the targets.
    small_depth_bg: Option<wgpu::BindGroup>,
    // The 3D path (feature `forward`): views, meshes, instances, MSAA,
    // the frame uniform and the per-mesh counts.
    /// This frame's forward views: frame-uniform offset and pixel viewport.
    #[cfg(feature = "forward")]
    views: Vec<(u32, [f32; 4])>,
    #[cfg(feature = "forward")]
    mesh_vb: wgpu::Buffer,
    #[cfg(feature = "forward")]
    mesh_ib: wgpu::Buffer,
    /// (first index, index count, base vertex) per mesh slot.
    #[cfg(feature = "forward")]
    mesh_ranges: [(u32, u32, i32); MESH_SLOTS],
    #[cfg(feature = "forward")]
    mesh_tris: [u32; MESH_SLOTS],
    /// Where every mesh lives in `mesh_vb` / `mesh_ib`.
    #[cfg(feature = "meshes")]
    mesh_store: mesh::MeshStore,
    #[cfg(feature = "forward")]
    instances: Stream<InstanceRaw>,
    #[cfg(feature = "resident-instances")]
    resident: resident::Resident,
    sprites: Stream<SpriteRaw>, #[cfg(feature = "msdf")] msdf: super::msdf::GpuMsdf, #[cfg(all(feature = "lights2d", not(feature = "msdf")))] lights2d: super::lights2d::GpuLights2d, #[cfg(feature = "pseudo3d")] road: super::pseudo3d::GpuRoad,
    nearest: wgpu::Sampler,
    atlas: Atlas,
    targets: Vec<Target>,
    /// Present while the active tier asks for MSAA and its pipelines are
    /// built; the forward pass then draws 4x and resolves into `hdr`.
    #[cfg(feature = "forward")]
    msaa: Option<Msaa>,
    pool: Vec<(PoolKey, wgpu::Texture)>,
    size: [u32; 2],
    pub pipes: Pipelines,
    timer: Timer,
    #[cfg(feature = "gpu-pacing")]
    pacing: crate::pacing::Backlog,
    #[cfg(feature = "forward")]
    frame_words: Box<[f32; FRAME_WORDS]>,
    /// Instances per mesh this frame, and where each run starts.
    #[cfg(all(feature = "forward", not(feature = "view-lists")))]
    counts: [u32; MESH_SLOTS],
    #[cfg(feature = "view-lists")]
    view_lists: crate::cull::view_lists::ViewLists,
    pub last_size: [u32; 2],
    ring_warned: bool, #[cfg(feature = "models")] models: super::models::ModelGpu, #[cfg(feature = "point-lights")] lights: super::lights::LightGpu, #[cfg(feature = "kit-material")] kit: pipelines::kit_material::KitGpu, #[cfg(feature = "kit-figures")] figures: pipelines::kit_figures::FigureGpu, #[cfg(feature = "kit-figures")] hand: Option<(u32, [f32; 4])>, #[cfg(feature = "view-model")] vm: view_model::VmGpu, #[cfg(feature = "ambient")] ambient: super::ambient::AmbientGpu, #[cfg(feature = "game-passes")] game: game_pass::GameGpu, #[cfg(feature = "swatches")] swatch: swatch::SwatchGpu,
    /// Live capture readbacks (feature `capture`, live builds only).
    #[cfg(feature = "capture")]
    pub readbacks: super::capture::Readbacks,
    /// The canvas hold during live trial runs (feature `capture`).
    #[cfg(feature = "capture")]
    hold: super::capture::CanvasHold,
    /// `fx.shadows.*` handles (absent params use the defaults).
    #[cfg(feature = "forward")]
    shadow_params: ShadowParams,
    /// Shadow map (feature `shadows`).
    #[cfg(feature = "shadows")]
    shadows: Shadows,
    /// The shared particle system's buffers and pipelines (feature
    /// `particles`).
    #[cfg(feature = "particles")]
    particles: super::particles::GpuParticles, #[cfg(feature = "trails")] trails: super::trails::GpuTrails,
}

/// Binding 2 gathers raw depth for receiver-plane comparisons in stable PCSS.
/// All other variants use the hardware's linear depth comparison.
#[cfg(feature = "shadows")]
pub(super) const SHADOW_SAMPLER: wgpu::SamplerBindingType = if cfg!(feature = "pcss-stable") {
    wgpu::SamplerBindingType::NonFiltering
} else {
    wgpu::SamplerBindingType::Comparison
};

/// The shadow map's GPU side: depth pipeline, the map (made at the tier's
/// size on first use), a 1x1 stand-in and the forward bind group that
/// samples whichever is current.
#[cfg(feature = "shadows")]
struct Shadows {
    pipe: wgpu::RenderPipeline,
    cmp: wgpu::Sampler,
    _dummy: wgpu::Texture,
    dummy_view: wgpu::TextureView,
    map: Option<(u32, wgpu::Texture, wgpu::TextureView)>,
    /// Forward bind group (layout `fwd`): frame uniform, map, sampler.
    fwd_bg: wgpu::BindGroup,
    words: Box<[f32; shaders::SHADOW_WORDS]>, #[cfg(feature = "shadow-cascades")] near: Option<u32>,
}

#[cfg(feature = "shadows")]
impl Shadows {
    fn new(device: &wgpu::Device, layouts: &Layouts, ring: &wgpu::Buffer) -> Self {
        #[cfg(feature = "pcss-stable")]
        let cmp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("evani.shadow_depth"),
            ..Default::default()
        });
        #[cfg(not(feature = "pcss-stable"))]
        let cmp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("evani.shadow_cmp"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let dummy = depth_texture(device, 1, "evani.shadow_dummy");
        let dummy_view = dummy.create_view(&wgpu::TextureViewDescriptor::default());
        let fwd_bg = fwd_group(device, layouts, ring, &dummy_view, &cmp);
        Self {
            pipe: super::pipelines::shadow_pipeline(device, layouts),
            cmp,
            _dummy: dummy,
            dummy_view,
            map: None,
            fwd_bg,
            words: Box::new([0.0; shaders::SHADOW_WORDS]), #[cfg(feature = "shadow-cascades")] near: None,
        }
    }

    /// The map at `res` texels (made or remade as needed).
    fn ensure(&mut self, device: &wgpu::Device, layouts: &Layouts, ring: &wgpu::Buffer, res: u32) -> &wgpu::TextureView {
        if self.map.as_ref().is_none_or(|m| m.0 != res) {
            let tex = depth_texture(device, res, "evani.shadow_map");
            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            self.fwd_bg = fwd_group(device, layouts, ring, &view, &self.cmp);
            self.map = Some((res, tex, view));
        }
        match &self.map {
            Some((_, _, v)) => v,
            None => &self.dummy_view,
        }
    }
}

/// Draw only this pass's runs from the one uploaded instance stream.
/// As on the shared path, the triangle counter covers forward views only.
#[cfg(feature = "view-lists")]
fn draw_mesh_runs(
    rp: &mut wgpu::RenderPass<'_>,
    ranges: &[(u32, u32, i32); MESH_SLOTS],
    runs: &[crate::cull::view_lists::Run],
    counts: Option<&[u32; MESH_SLOTS]>,
) -> (u32, u32) {
    let mut triangles = 0u32;
    for run in runs {
        let (first, count, base) = ranges[run.slot];
        rp.draw_indexed(first..first + count, base, run.instances.clone());
        if let Some(counts) = counts {
            let n = run.instances.end - run.instances.start;
            triangles = triangles.saturating_add(n.saturating_mul(counts[run.slot]));
        }
    }
    (runs.len() as u32, triangles)
}

#[cfg(feature = "shadows")]
fn depth_texture(device: &wgpu::Device, size: u32, label: &'static str) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            #[cfg(not(feature = "shadow-cascades"))] width: size, #[cfg(feature = "shadow-cascades")] width: cascade::width(size),
            #[cfg(not(feature = "shadow-cascades"))] height: size, #[cfg(feature = "shadow-cascades")] height: cascade::height(size),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
}

#[cfg(feature = "shadows")]
fn fwd_group(
    device: &wgpu::Device,
    layouts: &Layouts,
    ring: &wgpu::Buffer,
    map: &wgpu::TextureView,
    cmp: &wgpu::Sampler,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("evani.forward_shadows"),
        layout: &layouts.fwd,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: ring,
                    offset: 0,
                    size: wgpu::BufferSize::new(FRAME_BINDING),
                }),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(map),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(cmp),
            },
        ],
    })
}

impl Gpu {
    pub fn new(init: Init, world: &World, epoch: u32) -> Self {
        let Init {
            instance,
            surface,
            adapter,
            device,
            queue,
            timestamps,
            adapter_label,
        } = init;
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .first()
            .copied()
            .unwrap_or(wgpu::TextureFormat::Bgra8Unorm);
        let max_dim = device.limits().max_texture_dimension_2d;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: Default::default(),
            width: 1,
            height: 1,
            present_mode: wgpu::PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Opaque,
            view_formats: vec![],
        };
        let formats = Formats { surface: format };
        let layouts = Layouts::new(&device);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("evani.linear"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            // Sprite art builds a mip chain: blend between levels. Every
            // other texture this sampler reads has one level.
            mipmap_filter: if cfg!(feature = "sprite-art") {
                wgpu::MipmapFilterMode::Linear
            } else {
                wgpu::MipmapFilterMode::Nearest
            },
            ..Default::default()
        });
        let ring = Ring::new(&device);
        let ring_bg = |size: u64| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &layouts.b,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &ring.buf,
                        offset: 0,
                        size: wgpu::BufferSize::new(size),
                    }),
                }],
            })
        };
        #[cfg(feature = "forward")]
        let frame_bg = ring_bg(FRAME_BINDING);
        let small_bg = ring_bg(SMALL_BINDING);

        // Built-in meshes (and custom ones, feature `meshes`), concatenated.
        // With `meshes` the layout lives in a `MeshStore` that later changes
        // update range by range; without it the buffers never change.
        #[cfg(feature = "meshes")]
        let (mesh_store, mesh_vb, mesh_ib, mesh_ranges, mesh_tris) = {
            let lib = world.try_res::<mesh::MeshLibrary>();
            let mut store = mesh::MeshStore::new();
            let sync = store.sync(lib.as_deref());
            let vb = mesh_gpu_buffer(&device, "evani.meshes.vb", sync.vb_size, wgpu::BufferUsages::VERTEX);
            let ib = mesh_gpu_buffer(&device, "evani.meshes.ib", sync.ib_size, wgpu::BufferUsages::INDEX);
            write_mesh_ranges(&queue, &vb, &ib, &sync);
            let (ranges, tris) = mesh_tables(&store);
            (store, vb, ib, ranges, tris)
        };
        #[cfg(all(feature = "forward", not(feature = "meshes")))]
        let (mesh_vb, mesh_ib, mesh_ranges, mesh_tris) = {
            let bufs = mesh::mesh_buffers(None);
            let (vb, ib) = mesh_gpu_buffers(&device, &queue, &bufs);
            (vb, ib, bufs.ranges, bufs.tris)
        };

        // Sprite atlas (cell 0 = the look's checker; a kit's sheet below).
        let nearest = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("evani.nearest"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        #[cfg(not(feature = "sprite-art"))]
        let atlas = {
            let look = world.res::<LookData>();
            let sheet = world.try_res::<SpriteSheet>();
            Atlas::build(&device, &queue, &layouts, [&sampler, &nearest], &ring.buf, &look, sheet.as_deref())
        };
        #[cfg(feature = "sprite-art")]
        let atlas = Atlas::build_art(&device, &queue, &layouts, [&sampler, &nearest], &ring.buf, world, max_dim);

        let timer = Timer::new(&device, &queue, timestamps);
        #[cfg(feature = "shadows")]
        let shadows = Shadows::new(&device, &layouts, &ring.buf);
        #[cfg(feature = "forward")]
        let shadow_params = ShadowParams::lookup(&world.res::<ParamRegistry>());
        let mut pipes = Pipelines::new(epoch); #[cfg(feature = "kit-material")] pipelines::kit_material::sync_wgsl(world);
        pipes.launch_all(&device, &layouts, formats, world);

        Self {
            _instance: instance,
            #[cfg(feature = "forward")]
            instances: Stream::new(&device, "evani.instances", 64 * 1024),
            #[cfg(feature = "resident-instances")]
            resident: resident::Resident::new(&device),
            sprites: Stream::new(&device, "evani.sprites", 32 * 1024), #[cfg(all(feature = "lights2d", not(feature = "msdf")))] lights2d: Default::default(), #[cfg(feature = "msdf")] msdf: super::msdf::GpuMsdf::new(&device, &layouts.msdf), #[cfg(feature = "models")] models: super::models::ModelGpu::new(&device, &queue, &layouts), #[cfg(feature = "point-lights")] lights: super::lights::LightGpu::new(&device, &layouts), #[cfg(feature = "kit-material")] kit: pipelines::kit_material::KitGpu::new(&device, &layouts, world), #[cfg(feature = "kit-figures")] figures: pipelines::kit_figures::FigureGpu::new(&device, &layouts), #[cfg(feature = "kit-figures")] hand: None, #[cfg(feature = "view-model")] vm: view_model::VmGpu::new(), #[cfg(feature = "ambient")] ambient: super::ambient::AmbientGpu::new(&device), #[cfg(feature = "pseudo3d")] road: Default::default(), #[cfg(feature = "game-passes")] game: game_pass::GameGpu::new(&device), #[cfg(feature = "swatches")] swatch: Default::default(),
            device,
            queue,
            surface,
            config,
            adapter_name: adapter_label,
            max_dim,
            encode_srgb: !format.is_srgb(),
            formats,
            layouts,
            sampler,
            ring,
            #[cfg(feature = "forward")]
            frame_bg,
            small_bg,
            small_depth_bg: None,
            #[cfg(feature = "forward")]
            views: Vec::with_capacity(4),
            #[cfg(feature = "forward")]
            mesh_vb,
            #[cfg(feature = "forward")]
            mesh_ib,
            #[cfg(feature = "forward")]
            mesh_ranges,
            #[cfg(feature = "forward")]
            mesh_tris,
            #[cfg(feature = "meshes")]
            mesh_store,
            nearest,
            atlas,
            targets: Vec::new(),
            #[cfg(feature = "forward")]
            msaa: None,
            pool: Vec::new(),
            size: [0, 0],
            pipes,
            timer,
            #[cfg(feature = "gpu-pacing")]
            pacing: Default::default(),
            #[cfg(feature = "forward")]
            frame_words: Box::new([0.0; FRAME_WORDS]),
            #[cfg(all(feature = "forward", not(feature = "view-lists")))]
            counts: [0; MESH_SLOTS],
            #[cfg(feature = "view-lists")]
            view_lists: Default::default(),
            last_size: [0, 0],
            ring_warned: false,
            #[cfg(feature = "capture")]
            readbacks: Default::default(),
            #[cfg(feature = "capture")]
            hold: Default::default(),
            #[cfg(feature = "particles")]
            particles: Default::default(), #[cfg(feature = "trails")] trails: Default::default(),
            #[cfg(feature = "forward")]
            shadow_params,
            #[cfg(feature = "shadows")]
            shadows,
        }
    }

    pub fn max_dim(&self) -> u32 {
        self.max_dim
    }

    pub fn timestamps(&self) -> bool {
        self.timer.supported()
    }

    /// Follow the kit's sprite sheet (rebuild the atlas texture when its
    /// revision changes or it appears/disappears) and the pixel-art filter
    /// (rebuild the uv table only). Two compares per frame otherwise.
    #[cfg(feature = "sprite-art")]
    fn sync_atlas(&mut self, world: &World, nearest: bool) {
        let rev = world.try_res::<SpriteSheet>().filter(|s| s.is_valid()).map(|s| s.revision);
        let art_rev = world.try_res::<crate::art::SpriteArt>().map_or(0, |a| a.revision());
        if rev != self.atlas.sheet_rev || art_rev != self.atlas.art_rev {
            self.atlas = Atlas::build_art(
                &self.device,
                &self.queue,
                &self.layouts,
                [&self.sampler, &self.nearest],
                &self.ring.buf,
                world,
                self.max_dim,
            );
        }
        if nearest != self.atlas.uv_nearest {
            if let Some((packed, pixel)) = &self.atlas.layout {
                crate::art::uv_table(packed, pixel, nearest, &mut self.atlas.uvs);
            } else {
                let sheet = world.try_res::<SpriteSheet>();
                let frames = sheet.as_ref().filter(|s| s.is_valid()).map_or(&[][..], |s| &s.frames[..]);
                shaders::sprite_uv_table(self.atlas.size, SHEET_ORIGIN, frames, nearest, &mut self.atlas.uvs);
            }
            self.atlas.uv_nearest = nearest;
        }
    }

    #[cfg(not(feature = "sprite-art"))]
    fn sync_atlas(&mut self, world: &World, nearest: bool) {
        let sheet = world.try_res::<SpriteSheet>();
        let rev = sheet.as_ref().filter(|s| s.is_valid()).map(|s| s.revision);
        if rev != self.atlas.sheet_rev {
            let look = world.res::<LookData>();
            self.atlas = Atlas::build(
                &self.device,
                &self.queue,
                &self.layouts,
                [&self.sampler, &self.nearest],
                &self.ring.buf,
                &look,
                sheet.as_deref(),
            );
        }
        if nearest != self.atlas.uv_nearest {
            let frames = sheet.as_ref().filter(|s| s.is_valid()).map_or(&[][..], |s| &s.frames[..]);
            shaders::sprite_uv_table(self.atlas.size, SHEET_ORIGIN, frames, nearest, &mut self.atlas.uvs);
            self.atlas.uv_nearest = nearest;
        }
    }

    /// (Re)configure the surface and rebuild every graph target at `size`.
    fn resize(&mut self, size: [u32; 2], graph: &RenderGraph) {
        self.size = size;
        self.config.width = size[0];
        self.config.height = size[1];
        // Configuring sets the canvas's size, which clears it: while the
        // canvas is held, that waits for the hold to end.
        #[cfg(feature = "capture")]
        if self.hold.active {
            self.hold.surface_stale = true;
        } else {
            self.surface.configure(&self.device, &self.config);
        }
        #[cfg(not(feature = "capture"))]
        self.surface.configure(&self.device, &self.config);
        // Transient textures go back to the pool; matching keys are reused.
        for t in self.targets.drain(..) {
            if t.transient {
                self.pool.push((t.key, t.tex));
            }
        }
        for desc in graph.targets() {
            if !desc.kind.is_texture() {
                continue;
            }
            let w = ((size[0] as f32 * desc.scale).round() as u32).max(1);
            let h = ((size[1] as f32 * desc.scale).round() as u32).max(1); #[cfg(feature = "effect-mesh")] let (w, h) = if desc.fixed[0] > 0 && desc.fixed[1] > 0 { (desc.fixed[0], desc.fixed[1]) } else { (w, h) }; // a fixed-size target (effect-mesh)
            let format = pipelines::target_format(desc.kind, self.formats);
            // Every target can be sampled (depth too: effects may read it).
            let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING; #[cfg(feature = "game-passes")] let usage = usage | wgpu::TextureUsages::COPY_SRC; // a game pass that reads its own target copies it first
            // Live capture copies the final colour target into a readback buffer.
            #[cfg(feature = "capture")]
            let usage = if desc.kind == TargetKind::Ldr {
                usage | wgpu::TextureUsages::COPY_SRC
            } else {
                usage
            };
            let key = PoolKey { w, h, format, usage };
            let pooled = if desc.transient {
                self.pool.iter().position(|(k, _)| *k == key).map(|i| self.pool.swap_remove(i).1)
            } else {
                None
            };
            let tex = pooled.unwrap_or_else(|| {
                self.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some(desc.name),
                    size: wgpu::Extent3d {
                        width: w,
                        height: h,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage,
                    view_formats: &[],
                })
            });
            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            let bg = (desc.kind != TargetKind::Depth)
                .then(|| a_group(&self.device, &self.layouts, &view, &self.sampler, &self.ring.buf));
            self.targets.push(Target {
                name: desc.name,
                transient: desc.transient,
                key,
                tex,
                view,
                size: [w, h],
                bg,
                bg_depth: None,
            });
        }
        // Depth-reading effects: one group per colour target plus a
        // uniform-only one, all bound to the scene depth.
        self.small_depth_bg = None; #[cfg(feature = "game-passes")] self.game.invalidate();
        if let Some(di) = self.targets.iter().position(|t| t.name == "depth") {
            let depth_view = self.targets[di].view.clone();
            let ring = wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &self.ring.buf,
                offset: 0,
                size: wgpu::BufferSize::new(SMALL_BINDING),
            });
            self.small_depth_bg = Some(self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &self.layouts.bd,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: ring },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&depth_view),
                    },
                ],
            }));
            for t in self.targets.iter_mut().filter(|t| t.bg.is_some()) {
                t.bg_depth = Some(self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: None,
                    layout: &self.layouts.ad,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(&t.view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(&self.sampler),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                                buffer: &self.ring.buf,
                                offset: 0,
                                size: wgpu::BufferSize::new(SMALL_BINDING),
                            }),
                        },
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: wgpu::BindingResource::TextureView(&depth_view),
                        },
                    ],
                }));
            }
        }
        // Whatever the new size didn't reuse is freed.
        self.pool.clear();
    }


    /// Samples the forward pass draws with this frame (1, or 4 with MSAA;
    /// always 1 without the 3D path).
    pub(crate) fn msaa_samples(&self) -> u32 {
        #[cfg(feature = "forward")]
        if self.msaa.is_some() {
            return pipelines::MSAA_SAMPLES;
        }
        1
    }

    /// Make the 4x forward targets match `want` (and the `hdr` size).
    #[cfg(feature = "forward")]
    fn ensure_msaa(&mut self, want: bool) {
        let size = find_target(&self.targets, "hdr").map(|t| t.size);
        let (true, Some(size)) = (want, size) else {
            self.msaa = None;
            return;
        };
        if self.msaa.as_ref().is_some_and(|m| m.size == size) {
            return;
        }
        let make = |label, format, usage| {
            self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: pipelines::MSAA_SAMPLES,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            })
        };
        let color_tex = make(
            "evani.msaa.color",
            pipelines::target_format(TargetKind::HdrColor, self.formats),
            wgpu::TextureUsages::RENDER_ATTACHMENT,
        );
        let depth_tex = make(
            "evani.msaa.depth",
            pipelines::target_format(TargetKind::Depth, self.formats),
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        );
        let color = color_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let depth = depth_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let depth_bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("evani.msaa.depth"),
            layout: &self.layouts.dms,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&depth),
            }],
        });
        self.msaa = Some(Msaa {
            size,
            _color: color_tex,
            color,
            _depth: depth_tex,
            depth,
            depth_bg,
        });
    }

    /// One frame: install finished pipelines, run the tier/quality driver,
    /// follow the size, then walk the graph.
    pub fn frame(&mut self, world: &mut World, p: &RenderParams, driver: &mut QualityDriver, css: [f32; 2], dpr: f32) {
        let finished = self.pipes.poll(&self.device, &self.layouts, self.formats, world);
        self.pipes
            .take_slot_requests(&self.device, &self.layouts, self.formats, world); self.pipes.pump(&self.device, &self.layouts, self.formats, world);
        // Adaptive quality does not judge frames while shaders compile or
        // pipelines swap in (nor aq.grace_ms after).
        if finished || self.pipes.in_flight() {
            world.res_mut::<QualityState>().disturb();
        }
        #[cfg(feature = "hooks")]
        super::hooks::note_busy(self.pipes.in_flight() || world.res::<evani_core::slots::SlotRebuilds>().has_pending());
        #[cfg(feature = "gpu-pacing")]
        let skip_draw = {
            #[cfg(feature = "capture")]
            let busy = !self.readbacks.idle();
            #[cfg(not(feature = "capture"))]
            let busy = false;
            self.pacing.skip(world, busy)
        };
        #[cfg(all(feature = "hooks", not(feature = "gpu-pacing")))]
        let skip_draw = false;
        // Ready to shoot (shot_ready.rs): what this frame draws with.
        #[cfg(feature = "hooks")]
        {
            let (app, mut notes) = world.try_res_mut::<crate::shot_ready::ShotHold>().map(|mut h| h.take()).unwrap_or_default();
            let quality_revision = world.try_res::<QualityState>().map_or(0, |q| {
                if !skip_draw {
                    notes.push(("quality", format!("scale {:.2}; paused [{}]", q.scale, q.shed.join(","))));
                }
                q.revision()
            });
            #[cfg(feature = "models")]
            let models_loading = world.try_res::<crate::model::Models>().is_some_and(|m| m.files_loading());
            #[cfg(not(feature = "models"))]
            let models_loading = false;
            let facts = super::hooks::Facts {
                pipelines: self.pipes.in_flight(),
                slot_rebuilds: world.res::<evani_core::slots::SlotRebuilds>().has_pending(),
                stand_in: self.pipes.stand_in_shown(),
                models_loading,
                params_pending: world.try_res::<crate::param_hooks::ParamSets>().is_some_and(|s| !s.0.is_empty()),
                param_revision: world.res::<evani_core::params::ParamRegistry>().revision(),
                quality_revision,
                app,
            };
            super::hooks::note_frame(facts, notes, skip_draw);
        }
        let gpu_ms = self.timer.collect(&mut world.res_mut::<RenderStats>()); #[cfg(feature = "swatches")] self.swatch_poll(world);
        #[cfg(feature = "capture")]
        self.readbacks.poll(world);
        #[cfg(feature = "capture")]
        self.hold.update(world);
        // Upload this frame's particle records even if nothing is drawn, so
        // the GPU ring never misses one.
        #[cfg(feature = "particles")]
        if let Some(mut ps) = world.try_res_mut::<crate::particles::ParticleSystem>() {
            // Particle shapes are atlas cells, looked up like sprite cells
            // (named frames from `art::ART_CELL0` with sprite art).
            let uvs = &self.atlas.uvs;
            #[cfg(feature = "sprite-art")]
            let base = self.atlas.art_base;
            #[cfg(feature = "sprite-art")]
            let uv_of = |cell: u16| crate::art::cell_uv(cell, uvs, base);
            #[cfg(not(feature = "sprite-art"))]
            let uv_of = |cell: u16| {
                let i = usize::from(cell);
                uvs.get(i)
                    .or_else(|| uvs.get(i % shaders::ATLAS_CELLS))
                    .copied()
                    .unwrap_or([0.0; 4])
            };
            self.particles
                .prepare(&self.device, &self.queue, &self.layouts, &mut ps, uv_of);
        } #[cfg(feature = "trails")] if let Some(mut ts) = world.try_res_mut::<crate::trails::TrailSystem>() { self.trails.prepare(&self.device, &self.queue, &self.layouts, &mut ts); }

        if !self.pipes.engine_ready() {
            world.res_mut::<RenderWorld>().clear();
            return;
        } #[cfg(feature = "prewarm")] if self.prewarm_hold(world) { world.res_mut::<RenderWorld>().clear(); return; }
        #[cfg(all(feature = "meshes", not(feature = "gpu-pacing")))]
        self.sync_meshes(world);
        if !driver.started() {
            driver.begin(world, self.max_dim);
        }
        driver.frame(world, gpu_ms);
        // Keep pipeline work, readbacks, transient particle uploads and
        // adaptive quality running even when retaining the last image.
        #[cfg(feature = "gpu-pacing")]
        if skip_draw {
            crate::pacing::discard(world);
            return;
        }

        let want = if world.res::<ParamRegistry>().bool(p.pixel_art) {
            // Pixel art keeps whole device pixels on every tier (see
            // `render_size_exact`).
            render_size_exact(css, dpr, self.max_dim)
        } else {
            let tiers = world.res::<Tiers>();
            let q = world.res::<QualityState>().scale;
            render_size(css, dpr, tiers.active(), q, self.max_dim)
        };
        let graph_targets = world.res::<RenderGraph>().targets().iter().filter(|t| t.kind.is_texture()).count();
        if want != self.size || self.targets.len() != graph_targets {
            let graph = world.res::<RenderGraph>();
            self.resize(want, &graph);
        }
        // An enabled effect pass reads the scene depth: it must outlive the
        // forward pass (and, with MSAA, be resolved to one sample).
        #[cfg(feature = "forward")]
        let depth_read = world
            .res::<RenderGraph>()
            .ordered()
            .any(|p| p.enabled && p.owner != "render" && p.inputs.contains(&"depth"));
        // 4x MSAA on the forward pass when the tier asks for it, once its
        // pipelines are built (until then the pass draws one sample).
        #[cfg(feature = "forward")]
        {
            let want_msaa = world.res::<Tiers>().active().msaa >= pipelines::MSAA_SAMPLES
                && self.pipes.engine_ms(pipelines::FORWARD).is_some()
                && (!depth_read || self.pipes.depth_resolve().is_some()) && self.pipes.ms_models_ready();
            self.ensure_msaa(want_msaa);
        }
        self.last_size = self.size; #[cfg(feature = "capture")] { let (id, _msaa) = { let t = world.res::<Tiers>(); (t.active().id.clone(), t.active().msaa) }; #[cfg(feature = "forward")] let msaa_ok = (_msaa >= pipelines::MSAA_SAMPLES) == self.msaa.is_some(); #[cfg(not(feature = "forward"))] let msaa_ok = true; let busy = self.pipes.in_flight(); #[cfg(feature = "models")] let busy = busy || world.try_res::<crate::model::Models>().is_some_and(|m| self.models.settling(&m) || !m.handles_settled()); settle::note(&id, self.size, msaa_ok, busy); } // tier-settle

        // Take the canvas texture: the same code with or without `capture`,
        // so a ship build compiles exactly what it did before the hold.
        macro_rules! acquire {
            () => {
                match self.surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
                    wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                        world.res_mut::<RenderWorld>().clear();
                        return;
                    }
                    wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                        self.surface.configure(&self.device, &self.config);
                        world.res_mut::<RenderWorld>().clear();
                        return;
                    }
                    wgpu::CurrentSurfaceTexture::Validation => {
                        world.res_mut::<ErrorLog>().error("surface texture: validation error");
                        world.res_mut::<RenderWorld>().clear();
                        return;
                    }
                }
            };
        }
        // A held canvas (live builds): the present pass draws off-screen and
        // the canvas keeps its last frame (no surface texture is taken or
        // presented).
        #[cfg(feature = "capture")]
        let (frame, swap_view) = {
            if !self.hold.active && self.hold.surface_stale {
                self.hold.surface_stale = false;
                self.surface.configure(&self.device, &self.config);
            }
            if let Some(v) = self.hold.view(&self.device, self.config.format, self.size) {
                (None, v)
            } else {
                let frame = acquire!();
                let swap_view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
                (Some(frame), swap_view)
            }
        };
        #[cfg(not(feature = "capture"))]
        let frame = acquire!();
        #[cfg(not(feature = "capture"))]
        let swap_view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        #[cfg(feature = "capture")]
        if let Some(pose) = self.readbacks.begin(world) {
            // A capture shoots one full-frame view from its own pose.
            let mut rw = world.res_mut::<RenderWorld>();
            rw.camera = pose;
            rw.views.clear();
        }

        // Mesh growth can submit a copy. With pacing, defer that work
        // until acquisition succeeds so the frame's completion covers it.
        #[cfg(all(feature = "meshes", feature = "gpu-pacing"))]
        self.sync_meshes(world);
        self.ring.begin();
        self.timer.begin();
        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        let mut draws = 0u32;
        // Only the forward pass draws triangles.
        #[cfg_attr(not(feature = "forward"), allow(unused_mut))]
        let mut tris = 0u32;
        let sprite_count; #[cfg(feature = "msdf")] let ui_from: u32; // first HUD sprite (msdf::HUD_LAYER), drawn by the `ui` pass

        // ---- scene data -> uniforms and instance streams ----
        let (exposure, saturation, clear, pixel_art) = {
            let reg = world.res::<ParamRegistry>();
            (reg.f32(p.exposure), reg.f32(p.saturation), reg.vec3(p.clear_color), reg.bool(p.pixel_art))
        };
        // Reserve tone before the variable number of views or effect draws
        // can exhaust this frame's uniform ring.
        let tone_off = self.ring.push(&[exposure, saturation, 0.0, 0.0]);
        // Live geocheck overrides: a magenta sky (the pass clear only; fog
        // keeps the real colour) and a sub-pixel projection jitter.
        // The geometry debug view also asks for plain materials, so its
        // instance colours are not multiplied by the look's material colours.
        #[cfg(feature = "capture")]
        let (clear, jitter, plain) = {
            let q = world.try_res::<evani_core::capture::CaptureQueue>();
            let q = q.as_deref();
            (
                q.and_then(|q| q.clear_override).unwrap_or(clear),
                q.and_then(|q| q.jitter_px),
                q.is_some_and(|q| q.plain_materials),
            )
        };
        #[cfg(not(feature = "capture"))]
        let plain = false;
        // Jitter and plain materials touch only the 3D path.
        #[cfg(all(feature = "capture", not(feature = "forward")))]
        let _ = jitter;
        #[cfg(not(feature = "forward"))]
        let _ = plain;
        self.sync_atlas(world, pixel_art);
        let sprite_off;
        #[cfg(feature = "forward")]
        let opaque_meshes;
        #[cfg(feature = "shadows")]
        let shadow_draw: Option<(u32, u32)>;
        // Particle groups with live particles this frame (`prepare` decided
        // whether the pass and the draws run).
        #[cfg(feature = "particles")]
        let (particles_world, particles_screen): (bool, Vec<u32>) =
            match world.try_res::<crate::particles::ParticleSystem>() {
                Some(ps) if self.particles.run => (
                    ps.groups().iter().any(|g| g.key == crate::particles::KEY_WORLD),
                    ps.groups().iter().map(|g| g.key).filter(|&k| k != crate::particles::KEY_WORLD).collect(),
                ),
                _ => (false, Vec::new()),
            };
        // The world group draws in the forward pass (3D path only; without
        // it `RenderModule` reports the dropped draw).
        #[cfg(all(feature = "particles", not(feature = "forward")))]
        let _ = particles_world; #[cfg(feature = "trails")] let (trails_world, trails_steps, trails_soft): (bool, u32, f32) = match world.try_res::<crate::trails::TrailSystem>() { Some(ts) if self.trails.run => (ts.groups().contains(&crate::trails::KEY_WORLD), ts.steps(), ts.soft()), _ => (false, 1, 0.0) }; #[cfg(all(feature = "trails", any(not(feature = "forward"), feature = "trails-screen")))] let trails_screen: Vec<u32> = match world.try_res::<crate::trails::TrailSystem>() { Some(ts) if self.trails.run => ts.groups().iter().copied().filter(|&k| k != crate::trails::KEY_WORLD).collect(), _ => Vec::new() }; #[cfg(all(feature = "trails", not(feature = "forward")))] let _ = trails_world;
        // One frame uniform per view (split-screen), or one for the camera.
        #[cfg(feature = "forward")]
        self.views.clear();
        #[cfg(feature = "resident-instances")]
        let resident_source;
        {
            #[cfg(feature = "forward")]
            let reg = world.res::<ParamRegistry>();
            #[cfg(feature = "forward")]
            let look = world.res::<LookData>();
            // No materials: the frame uniform falls back to plain white, lit.
            #[cfg(feature = "forward")]
            let materials: &[evani_core::plugin::MaterialDesc] = if plain { &[] } else { &look.materials };
            let mut rw = world.res_mut::<RenderWorld>();
            #[cfg(feature = "resident-instances")]
            {
                resident_source = rw.resident_meshes.clone();
            }
            rw.viewport_css = css;
            rw.target_px = self.size; #[cfg(feature = "game-passes")] self.game.capture(world, &rw, p, self.size);
            // ---- the 3D path: lighting, shading, view uniforms, instances ----
            #[cfg(feature = "forward")]
            {
                let lighting = p.lighting(&reg); #[cfg(feature = "camera-range")] crate::camera_range::sync(&reg); #[cfg(feature = "fog-color")] let lighting = crate::color_ext::apply(&reg, lighting);
                // Shadow map or blob shadows: the shading tail every view shares.
                #[cfg(feature = "shadows")]
                let plan = {
                    let fx = world.try_res::<evani_core::effects::EffectsStatus>();
                    let tiers = world.res::<Tiers>();
                    shadow::plan(&reg, &self.shadow_params, fx.as_deref(), &tiers, &rw, lighting.light_dir, self.max_dim)
                };
                #[cfg(not(feature = "shadows"))]
                let plan: Option<shadow::ShadowPlan> = {
                    let _ = &self.shadow_params;
                    None
                }; #[cfg(feature = "lamp-shadows")] self.lamps_plan(world, &reg, &rw);
                #[cfg(all(feature = "frustum-cull", not(feature = "view-lists")))]
                crate::cull::run(world, &mut rw, self.size, plan.as_ref().map(|sp| &sp.light_vp));
                // Plain materials (the geometry debug view) shade shadows grey: a
                // look's coloured shadow tint (the toon look's violet) would show
                // on the grey scene as patches that look like issues.
                let (tint, tint_strength) = (reg.vec3(p.shadow_tint), if plain { 0.0 } else { reg.f32(p.shadow_tint_strength) });
                let shading = match &plan {
                    Some(sp) => Shading {
                        light_vp: sp.light_vp,
                        shadow_map: true,
                        strength: sp.strength,
                        texel: 1.0 / sp.res as f32,
                        pcf_radius: sp.pcf_radius,
                        normal_offset: sp.normal_offset,
                        bias: sp.bias,
                        #[cfg(not(feature = "contact-shadows"))] blobs: &[], #[cfg(feature = "contact-shadows")] blobs: &rw.blobs, // contact shadows keep the blobs under the shadow map
                        blob_strength: rw.blob_strength,
                        tint,
                        tint_strength,
                    },
                    None => Shading {
                        blobs: &rw.blobs,
                        blob_strength: rw.blob_strength,
                        tint,
                        tint_strength,
                        ..Shading::default()
                    },
                };
                shaders::write_shading(&mut self.frame_words, &shading); #[cfg(feature = "models")] let cones_read = plan.is_none(); #[cfg(all(feature = "models", feature = "lamps"))] let cones_read = cones_read && lighting.intensity > 0.0; #[cfg(feature = "shadow-cascades")] let (plan, near) = crate::shadow_ext::split(&reg, &world.res::<Tiers>(), &rw, lighting.light_dir, plan, self.max_dim, &mut self.frame_words); // no shadow map this frame: models read their baked sun cones
                #[cfg(feature = "shadows")]
                {
                    shadow_draw = plan.map(|sp| {
                        shaders::write_shadow_uniform(&mut self.shadows.words, &sp.light_vp, materials);
                        (self.ring.push(&self.shadows.words[..]), sp.res)
                    }); #[cfg(feature = "shadow-cascades")] { let n = near.map(|vp| { shaders::write_shadow_uniform(&mut self.shadows.words, &vp, materials); self.ring.push(&self.shadows.words[..]) }); self.shadows.near = n; }
                }
                let full = [0.0, 0.0, self.size[0] as f32, self.size[1].max(1) as f32];
                if rw.views.is_empty() {
                    let aspect = full[2] / full[3];
                    let vp = shaders::view_proj(&rw.camera, aspect);
                    #[cfg(feature = "capture")]
                    let vp = jitter.map_or(vp, |j| shaders::jitter_view_proj(&vp, j, self.size));
                    shaders::write_frame(&mut self.frame_words, &vp, rw.camera.eye, &lighting, materials);
                    self.views.push((self.ring.push(&self.frame_words[..]), full));
                    #[cfg(feature = "particles")]
                    if particles_world {
                        let words = crate::particles::draw_words(&vp, rw.camera.eye, crate::particles::KEY_WORLD, css);
                        self.particles.world.push(self.ring.push(&words));
                    } #[cfg(feature = "trails")] if trails_world { let words = crate::trails::draw_words(&vp, rw.camera.eye, crate::trails::KEY_WORLD, css, trails_steps, trails_soft); self.trails.world.push(self.ring.push(&words)); }
                } else {
                    for v in &rw.views {
                        let px = v.pixels(self.size);
                        let vp = shaders::view_proj(&v.camera, px[2] / px[3].max(1.0));
                        #[cfg(feature = "capture")]
                        let vp = jitter.map_or(vp, |j| shaders::jitter_view_proj(&vp, j, [px[2] as u32, px[3] as u32]));
                        shaders::write_frame(&mut self.frame_words, &vp, v.camera.eye, &lighting, materials);
                        self.views.push((self.ring.push(&self.frame_words[..]), px));
                        #[cfg(feature = "particles")]
                        if particles_world {
                            let words = crate::particles::draw_words(&vp, v.camera.eye, crate::particles::KEY_WORLD, css);
                            self.particles.world.push(self.ring.push(&words));
                        } #[cfg(feature = "trails")] if trails_world { let words = crate::trails::draw_words(&vp, v.camera.eye, crate::trails::KEY_WORLD, css, trails_steps, trails_soft); self.trails.world.push(self.ring.push(&words)); }
                    }
                }

                #[cfg(feature = "view-lists")]
                {
                    // Use the final atlas projections; fitting can move either
                    // light box when a tier or the atlas resolution changes.
                    let projections = crate::cull::view_lists::Projections {
                        far: plan.as_ref().map(|sp| &sp.light_vp),
                        #[cfg(feature = "shadow-cascades")]
                        near: near.as_ref(),
                        #[cfg(not(feature = "shadow-cascades"))]
                        near: None,
                        #[cfg(feature = "capture")]
                        jitter,
                        #[cfg(not(feature = "capture"))]
                        jitter: None,
                    };
                    opaque_meshes = self.view_lists.prepare_with_coverage(world, &mut rw, self.size, projections, &mut self.instances.staging);
                }
                #[cfg(not(feature = "view-lists"))]
                {
                    opaque_meshes = shaders::pack_scene_instances(&rw.meshes, &rw.decals, &mut self.instances.staging, &mut self.counts);
                }
                #[cfg(feature = "models")] self.models.prepare(&self.device, &self.queue, world, &rw, driver.started() && !driver.warming_up(), cones_read); #[cfg(feature = "kit-figures")] self.figures_prepare(world, &rw, &lighting, materials); #[cfg(feature = "lamp-shadows")] self.lamps_faces(world, &rw, materials); #[cfg(feature = "point-lights")] self.lights.prepare(&self.queue, world, &rw, &self.views); #[cfg(feature = "kit-material")] if self.kit.prepare(&self.device, &self.queue, &self.layouts, world) { self.pipes.relaunch_kit(&self.device, &self.layouts, self.formats, world); } #[cfg(feature = "view-model")] self.vm_prepare(&rw, &lighting, materials, depth_read); #[cfg(feature = "ambient")] self.ambient_prepare(world, &rw, &lighting, materials); #[cfg(feature = "kit-textures")] pipelines::kit_textures::set_settled(driver.started() && !driver.warming_up()); #[cfg(feature = "swatches")] self.swatch_take(world, &lighting, materials);
            }
            rw.sort_sprites(); #[cfg(feature = "msdf")] self.msdf.frame(&self.device, &self.queue, &self.layouts.msdf, &mut rw, world);
            #[cfg(all(not(feature = "sprite-art"), not(feature = "msdf")))]
            shaders::pack_sprites_uv(&rw.sprites, &self.atlas.uvs, &mut self.sprites.staging);
            #[cfg(all(feature = "sprite-art", not(feature = "msdf")))]
            crate::art::pack_sprites(&rw.sprites, &self.atlas.uvs, self.atlas.art_base, &mut self.sprites.staging); #[cfg(feature = "msdf")] { #[cfg(feature = "sprite-art")] let art_base = self.atlas.art_base; #[cfg(not(feature = "sprite-art"))] let art_base = 0; crate::msdf::pack_sprites(&rw.sprites, &rw.fonts, &self.atlas.uvs, art_base, &mut self.sprites.staging); }
            sprite_count = rw.sprites.len() as u32; #[cfg(feature = "msdf")] { ui_from = crate::msdf::hud_from(&rw.sprites); }
            #[cfg(not(all(feature = "lights2d", not(feature = "msdf"))))] { sprite_off = self.ring.push(&[css[0], css[1], 0.0, 0.0]); } #[cfg(all(feature = "lights2d", not(feature = "msdf")))] { let w = self.lights2d.prepare(world, &rw, &mut self.sprites.staging, &self.atlas.uvs, self.atlas.art_base, css); sprite_off = self.ring.push(&w); } #[cfg(feature = "pseudo3d")] { let uvs = &self.atlas.uvs; #[cfg(feature = "sprite-art")] let base = self.atlas.art_base; #[cfg(feature = "sprite-art")] let uv_of = |c: u16| crate::art::cell_uv(c, uvs, base); #[cfg(not(feature = "sprite-art"))] let uv_of = |c: u16| { let i = usize::from(c); uvs.get(i).or_else(|| uvs.get(i % shaders::ATLAS_CELLS)).copied().unwrap_or([0.0; 4]) }; self.road.prepare(&self.device, &self.queue, &self.layouts, world, css, uv_of); } // 2D lights: mark the lit sprites; the light buffer is the uniform
            // Screen particle groups draw between the sprite layers: each
            // after the sprites of its layer and below.
            #[cfg(feature = "particles")]
            for &key in &particles_screen {
                let Some(layer) = crate::particles::layer_of(key) else {
                    continue;
                };
                let split = rw.sprites.partition_point(|s| s.layer <= layer) as u32; #[cfg(feature = "msdf")] let split = split.min(ui_from); // screen particles stay in the scene
                let words = crate::particles::draw_words(&[0.0; 16], [0.0; 3], key, css);
                self.particles.screen.push((split, self.ring.push(&words)));
            } #[cfg(all(feature = "trails", any(not(feature = "forward"), feature = "trails-screen")))] for &key in &trails_screen { let Some(layer) = crate::trails::layer_of(key) else { continue; }; let split = rw.sprites.partition_point(|s| s.layer <= layer) as u32; #[cfg(feature = "msdf")] let split = split.min(ui_from); let words = crate::trails::draw_words(&[0.0; 16], [0.0; 3], key, css, trails_steps, trails_soft); self.trails.screen.push((split, self.ring.push(&words))); }
            #[cfg(feature = "capture")]
            self.readbacks.note_hud(&rw);
            rw.clear();
        }
        #[cfg(all(feature = "forward", not(feature = "resident-instances")))]
        self.instances.upload(&self.device, &self.queue);
        #[cfg(feature = "resident-instances")]
        self.upload_instances(&mut enc, resident_source.as_ref());
        self.sprites.upload(&self.device, &self.queue);
        let present_off = self.ring.push(&[if self.encode_srgb { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0]); #[cfg(feature = "clustered")] { let ts = self.timer.compute_pass("lights.bin"); self.lights.dispatch(&mut enc, ts); } #[cfg(feature = "game-passes")] self.game.prepare(&self.device, &self.queue, world, &self.targets, self.size, self.formats); #[cfg(feature = "world-draws")] self.world_prepare(world, &mut enc);

        // ---- shadow map: depth from the light, before the graph ----
        #[cfg(feature = "shadows")]
        if let Some((off, res)) = shadow_draw {
            let view = self.shadows.ensure(&self.device, &self.layouts, &self.ring.buf, res).clone();
            let ts = self.timer.pass("shadows");
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadows"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &view,
                    // The shadow map keeps conventional depth (1 = far;
                    // see crate::depth), unlike the camera passes.
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: ts,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            rp.set_pipeline(&self.shadows.pipe); #[cfg(feature = "kit-material")] self.kit.bind_shadow(&mut rp); #[cfg(feature = "shadow-cascades")] cascade::viewport(&mut rp, res, 0);
            rp.set_bind_group(0, &self.small_bg, &[off]);
            rp.set_vertex_buffer(0, self.mesh_vb.slice(..));
            rp.set_vertex_buffer(1, self.instances.buf.slice(..));
            rp.set_index_buffer(self.mesh_ib.slice(..), wgpu::IndexFormat::Uint32);
            #[cfg(feature = "view-lists")]
            {
                draws += draw_mesh_runs(&mut rp, &self.mesh_ranges, self.view_lists.far(), None).0;
            }
            #[cfg(not(feature = "view-lists"))]
            let mut first = 0u32;
            #[cfg(not(feature = "view-lists"))]
            for (i, &n) in self.counts.iter().enumerate() {
                // Ground planes receive shadows but never cast them.
                if n > 0 && i != usize::from(mesh::MeshId::PLANE.0) {
                    let (fi, ic, bv) = self.mesh_ranges[i];
                    rp.draw_indexed(fi..fi + ic, bv, first..first + n);
                    draws += 1;
                }
                first += n;
            } #[cfg(feature = "models")] { draws += self.models.draw_shadows(&mut rp, &self.small_bg, off); } #[cfg(feature = "kit-figures")] { self.kit.bind(&mut rp); draws += self.figures.draw_shadows(&mut rp, &self.small_bg, off); } #[cfg(feature = "shadow-cascades")] { draws += self.draw_near_cascade(&mut rp, res); }
        } #[cfg(feature = "lamp-shadows")] self.lamps_draw(&mut enc, &mut draws); #[cfg(feature = "ambient")] self.ambient_frame(&mut enc, &mut draws);

        // ---- graph walk ----
        let graph = world.res::<RenderGraph>();
        let fx = world.res::<PostEffects>();
        let reg = world.res::<ParamRegistry>();
        // Keep the depth target past the forward pass only if an enabled
        // effect pass reads it.
        #[cfg(feature = "forward")]
        let depth_store = if depth_read {
            wgpu::StoreOp::Store
        } else {
            wgpu::StoreOp::Discard
        };
        // A successful clear starts with alpha 1. Sprites, particles, roads
        // and trails use A + dst.a * (1 - A), so they keep opaque alpha.
        // Only skip the screen-door filter if every other writer agrees.
        let mut opaque_hdr = false;
        for pass in graph.ordered().filter(|p| p.enabled) {
            #[cfg(feature = "compute")]
            if pass.kind == crate::graph::PassKind::Compute {
                #[cfg(feature = "particles")]
                if pass.name == crate::particles::SIM_PASS && self.particles.run {
                    let ts = self.timer.compute_pass(pass.name);
                    self.particles.dispatch(&mut enc, ts);
                } #[cfg(feature = "trails")] if pass.name == crate::trails::SIM_PASS && self.trails.run { let ts = self.timer.compute_pass(pass.name); self.trails.dispatch(&mut enc, ts); } #[cfg(feature = "game-passes")] self.game.run(pass.name, &mut enc, &self.targets, &mut self.timer, &mut draws);
                continue;
            }
            match (pass.owner, pass.name) {
                #[cfg(feature = "forward")]
                ("render", "forward") => {
                    let msaa = self.msaa.as_ref(); #[cfg(all(feature = "material-recipes-refract", not(feature = "relief")))] let glass_now = self.models.glass_now(&self.pipes); #[cfg(all(feature = "material-recipes-refract", not(feature = "relief")))] let depth_read = depth_read || glass_now; #[cfg(all(feature = "material-recipes-refract", not(feature = "relief")))] let depth_store = if glass_now { wgpu::StoreOp::Store } else { depth_store };
                    let pipe = match msaa {
                        Some(_) => self.pipes.engine_ms(pipelines::FORWARD),
                        None => self.pipes.engine(pipelines::FORWARD),
                    };
                    let (Some(pipe), Some(hdr), Some(depth)) =
                        (pipe, find_target(&self.targets, "hdr"), find_target(&self.targets, "depth"))
                    else {
                        continue;
                    };
                    opaque_hdr = shaders::opaque_forward(opaque_meshes);
                    // With MSAA: draw 4x, resolve colour into hdr, and keep
                    // the 4x depth only for the depth resolve below.
                    let (color_view, resolve, color_store, depth_view) = match msaa {
                        Some(m) => (&m.color, Some(&hdr.view), wgpu::StoreOp::Discard, &m.depth),
                        None => (&hdr.view, None, wgpu::StoreOp::Store, &depth.view),
                    };
                    let ts = self.timer.pass(pass.name);
                    let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("forward"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: color_view,
                            depth_slice: None,
                            resolve_target: resolve,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(wgpu::Color {
                                    r: f64::from(clear[0]),
                                    g: f64::from(clear[1]),
                                    b: f64::from(clear[2]),
                                    a: 1.0,
                                }),
                                store: color_store,
                            },
                        })],
                        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                            view: depth_view,
                            depth_ops: Some(wgpu::Operations {
                                load: wgpu::LoadOp::Clear(crate::depth::CLEAR),
                                store: depth_store,
                            }),
                            stencil_ops: None,
                        }),
                        timestamp_writes: ts,
                        occlusion_query_set: None,
                        multiview_mask: None,
                    });
                    rp.set_pipeline(pipe);
                    rp.set_vertex_buffer(0, self.mesh_vb.slice(..));
                    rp.set_vertex_buffer(1, self.instances.buf.slice(..));
                    rp.set_index_buffer(self.mesh_ib.slice(..), wgpu::IndexFormat::Uint32); #[cfg(feature = "point-lights")] self.lights.bind(&mut rp); #[cfg(feature = "kit-material")] self.kit.bind(&mut rp);
                    #[cfg(feature = "shadows")]
                    let frame_bg = &self.shadows.fwd_bg; #[cfg(feature = "ambient")] let frame_bg = self.ambient.bg.as_ref().unwrap_or(frame_bg);
                    #[cfg(not(feature = "shadows"))]
                    let frame_bg = &self.frame_bg;
                    for &(off, px) in &self.views {
                        rp.set_bind_group(0, frame_bg, &[off]);
                        rp.set_viewport(px[0], px[1], px[2], px[3], 0.0, 1.0);
                        #[cfg(feature = "view-lists")]
                        {
                            let (calls, triangles) = draw_mesh_runs(
                                &mut rp, &self.mesh_ranges, self.view_lists.camera(), Some(&self.mesh_tris),
                            );
                            draws += calls;
                            tris = tris.saturating_add(triangles);
                        }
                        #[cfg(not(feature = "view-lists"))]
                        let mut first = 0u32;
                        #[cfg(not(feature = "view-lists"))]
                        for (i, &n) in self.counts.iter().enumerate() {
                            if n == 0 {
                                continue;
                            }
                            let (fi, ic, bv) = self.mesh_ranges[i];
                            rp.draw_indexed(fi..fi + ic, bv, first..first + n);
                            first += n;
                            draws += 1;
                            tris = tris.saturating_add(n.saturating_mul(self.mesh_tris[i]));
                        }
                    } #[cfg(feature = "models")] { draws += self.models.draw(&mut rp, frame_bg, &self.views, msaa.is_some(), &self.pipes, &mut tris); } #[cfg(feature = "kit-figures")] { draws += self.figures_draw(&mut rp, frame_bg, &mut tris); } #[cfg(feature = "world-draws")] { draws += self.world_draw(world, &mut rp); }
                    // World particles after every opaque mesh, view by view.
                    #[cfg(feature = "particles")]
                    for (&off, &(_, px)) in self.particles.world.iter().zip(&self.views) {
                        rp.set_viewport(px[0], px[1], px[2], px[3], 0.0, 1.0);
                        let atlas_bg = if pixel_art { &self.atlas.bg[1] } else { &self.atlas.bg[0] };
                        draws += self.particles.draw_world(&mut rp, atlas_bg, off, msaa.is_some());
                    } #[cfg(feature = "trails")] for (&off, &(_, px)) in self.trails.world.iter().zip(&self.views) { rp.set_viewport(px[0], px[1], px[2], px[3], 0.0, 1.0); let atlas_bg = if pixel_art { &self.atlas.bg[1] } else { &self.atlas.bg[0] }; draws += self.trails.draw_world(&mut rp, atlas_bg, off, msaa.is_some()); tris = tris.saturating_add(self.trails.tris()); }
                    #[cfg(all(feature = "material-recipes-blend", not(feature = "relief")))] { draws += self.models.draw_blend(&mut rp, frame_bg, &self.views, msaa.is_some(), &self.pipes, &mut tris); } drop(rp); #[cfg(feature = "view-model")] { draws += self.vm_draw(&mut enc, hdr, &mut tris); }
                    // Effects read one-sample depth: resolve the 4x depth
                    // (nearest sample) into the depth target, only when one
                    // does. Timed as part of the forward pass.
                    if let (Some(m), Some(resolve_pipe), true) = (msaa, self.pipes.depth_resolve(), depth_read) {
                        let ts = self.timer.pass(pass.name);
                        let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                            label: Some("depth_resolve"),
                            color_attachments: &[],
                            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                                view: &depth.view,
                                depth_ops: Some(wgpu::Operations {
                                    load: wgpu::LoadOp::Clear(crate::depth::CLEAR),
                                    store: wgpu::StoreOp::Store,
                                }),
                                stencil_ops: None,
                            }),
                            timestamp_writes: ts,
                            occlusion_query_set: None,
                            multiview_mask: None,
                        });
                        rp.set_pipeline(resolve_pipe);
                        rp.set_bind_group(0, &m.depth_bg, &[]);
                        rp.draw(0..3, 0..1);
                        draws += 1;
                    } #[cfg(feature = "view-model")] { draws += self.vm_mark(&mut enc, depth); } #[cfg(all(feature = "material-recipes-refract", not(feature = "relief")))] if glass_now { #[cfg(feature = "point-lights")] let lb = Some(self.lights.blend_bg()); #[cfg(not(feature = "point-lights"))] let lb = None; draws += self.models.glass_pass(&self.device, &mut enc, &hdr.view, hdr.size, &depth.view, frame_bg, &self.views, &self.pipes, lb, &mut self.timer, &mut tris); }
                }
                ("render", "sprites") => {
                    #[cfg(feature = "particles")]
                    let screen_groups = self.particles.screen.as_slice();
                    #[cfg(not(feature = "particles"))]
                    let screen_groups: &[(u32, u32)] = &[];
                    #[cfg(feature = "msdf")] let sprite_count = ui_from; // With the 3D path the forward pass cleared `hdr` and an
                    // empty sprites pass is skipped; without it this pass is
                    // the first writer and always runs, to clear.
                    #[cfg(feature = "forward")] #[cfg(not(any(feature = "pseudo3d", feature = "trails-screen")))]
                    if sprite_count == 0 && screen_groups.is_empty() {
                        continue;
                    } #[cfg(all(feature = "forward", feature = "pseudo3d", not(feature = "trails-screen")))] if sprite_count == 0 && screen_groups.is_empty() && !self.road.drawing() { continue; } #[cfg(all(feature = "forward", feature = "trails-screen", not(feature = "pseudo3d")))] if sprite_count == 0 && screen_groups.is_empty() && self.trails.screen.is_empty() { continue; } #[cfg(all(feature = "forward", feature = "trails-screen", feature = "pseudo3d"))] if sprite_count == 0 && screen_groups.is_empty() && self.trails.screen.is_empty() && !self.road.drawing() { continue; }
                    let (Some(pipe), Some(hdr)) = (self.pipes.engine(pipelines::SPRITE), find_target(&self.targets, "hdr")) else {
                        continue;
                    };
                    let ts = self.timer.pass(pass.name);
                    #[cfg(feature = "forward")]
                    let load = wgpu::LoadOp::Load;
                    #[cfg(not(feature = "forward"))]
                    let load = wgpu::LoadOp::Clear(wgpu::Color {
                        r: f64::from(clear[0]),
                        g: f64::from(clear[1]),
                        b: f64::from(clear[2]),
                        a: 1.0,
                    });
                    #[cfg(not(feature = "forward"))]
                    { opaque_hdr = true; }
                    let mut rp = begin_color(&mut enc, &hdr.view, "sprites", ts, load);
                    let atlas_bg = if pixel_art { &self.atlas.bg[1] } else { &self.atlas.bg[0] }; #[cfg(feature = "pseudo3d")] { draws += self.road.draw(&mut rp, atlas_bg, sprite_off); }
                    // The sprites in runs between the screen particle groups
                    // (without groups: one draw of every sprite, as before).
                    let mut drawn = 0u32;
                    let groups = screen_groups.iter().map(|&(split, off)| (split, Some(off))); #[cfg(all(feature = "trails", any(not(feature = "forward"), feature = "trails-screen")))] let mut trail_groups = self.trails.screen.iter().copied().peekable();
                    for (split, _group) in groups.chain(core::iter::once((sprite_count, None))) { #[cfg(all(feature = "trails", any(not(feature = "forward"), feature = "trails-screen")))] while let Some((ts, off)) = trail_groups.next_if(|&(ts, _)| ts <= split || _group.is_none()) { let ts = ts.min(split); if ts > drawn { rp.set_pipeline(pipe); rp.set_bind_group(0, atlas_bg, &[sprite_off]); #[cfg(feature = "msdf")] rp.set_bind_group(1, &self.msdf.bg, &[]); rp.set_vertex_buffer(0, self.sprites.buf.slice(..)); rp.draw(0..6, drawn..ts); draws += 1; drawn = ts; } draws += self.trails.draw_screen(&mut rp, atlas_bg, off); tris = tris.saturating_add(self.trails.tris()); }
                        if split > drawn {
                            rp.set_pipeline(pipe);
                            rp.set_bind_group(0, atlas_bg, &[sprite_off]); #[cfg(feature = "msdf")] rp.set_bind_group(1, &self.msdf.bg, &[]);
                            rp.set_vertex_buffer(0, self.sprites.buf.slice(..));
                            rp.draw(0..6, drawn..split);
                            draws += 1;
                            drawn = split;
                        }
                        #[cfg(feature = "particles")]
                        if let Some(off) = _group {
                            draws += self.particles.draw_screen(&mut rp, atlas_bg, off);
                        }
                    }
                } #[cfg(feature = "msdf")] ("render", "ui") => draws += self.draw_ui(&mut enc, pass.name, ui_from, sprite_count, sprite_off, pixel_art),
                ("render", "tonemap") | ("render", "present") => {
                    let (idx, src, off) = if pass.name == "tonemap" {
                        if opaque_hdr {
                            self.ring.mark_tone_opaque(tone_off);
                        }
                        (pipelines::TONEMAP, "hdr", tone_off)
                    } else {
                        (pipelines::PRESENT, "ldr", present_off)
                    };
                    let dst_view = if pass.name == "present" {
                        Some(&swap_view)
                    } else {
                        find_target(&self.targets, "ldr").map(|t| &t.view)
                    };
                    let (Some(pipe), Some(src), Some(dst)) =
                        (self.pipes.engine(idx), find_target(&self.targets, src).and_then(|t| t.bg.as_ref()), dst_view)
                    else {
                        continue;
                    };
                    let ts = self.timer.pass(pass.name);
                    // The present triangle covers the entire canvas. A custom
                    // tonemap slot may discard fragments, so keep its target.
                    let full = idx == pipelines::PRESENT || self.pipes.builtin_tonemap;
                    let mut rp = begin_color(&mut enc, dst, pass.name, ts, post_load(full));
                    rp.set_pipeline(pipe);
                    rp.set_bind_group(0, src, &[off]);
                    rp.draw(0..3, 0..1);
                    draws += 1;
                }
                _ => {
                    #[cfg(feature = "game-passes")]
                    if self.game.run(pass.name, &mut enc, &self.targets, &mut self.timer, &mut draws) {
                        opaque_hdr &= !pass.outputs.contains(&"hdr");
                        continue;
                    }
                    let Some((ei, effect)) = fx.for_pass(pass.name) else {
                        continue;
                    };
                    let mut rec = Recorder {
                        gpu: GpuRefs {
                            targets: &self.targets,
                            pipes: &self.pipes,
                            small_bg: &self.small_bg,
                            small_depth_bg: self.small_depth_bg.as_ref(), #[cfg(feature = "effect-mesh")] device: &self.device, #[cfg(feature = "effect-mesh")] layouts: &self.layouts, #[cfg(feature = "effect-mesh")] sampler: &self.sampler,
                        },
                        enc: &mut enc,
                        ring: &mut self.ring,
                        timer: &mut self.timer,
                        effect: ei,
                        post: effect.as_ref(),
                        opaque_hdr: &mut opaque_hdr,
                        pass: pass.name,
                        draws: &mut draws,
                    };
                    effect.record(pass.name, &reg, &mut rec);
                }
            }
        }
        drop((graph, fx, reg)); #[cfg(feature = "swatches")] { draws += self.swatch_draw(&mut enc, tone_off, &mut tris); }
        #[cfg(feature = "capture")]
        {
            let ldr = find_target(&self.targets, "ldr").map(|t| (&t.tex, t.size));
            self.readbacks.record(world, &self.device, &mut enc, ldr);
        }

        self.timer.resolve(&mut enc);
        self.ring.upload(&self.queue);
        if self.ring.overflowed && !self.ring_warned {
            self.ring_warned = true;
            world.res_mut::<ErrorLog>().error("uniform ring full: some draws reused a slot");
        }
        self.queue.submit([enc.finish()]);
        #[cfg(feature = "capture")]
        if let Some(frame) = frame {
            self.queue.present(frame);
        }
        #[cfg(not(feature = "capture"))]
        self.queue.present(frame);
        self.timer.after_submit(
            &self.queue,
            #[cfg(feature = "gpu-pacing")]
            self.pacing.submitted(world),
        );
        #[cfg(feature = "swatches")]
        self.swatch_after_submit();

        let mut st = world.res_mut::<RenderStats>();
        st.draw_calls = draws;
        st.triangles = tris;
        st.sprites = sprite_count;
        #[cfg(feature = "particles")]
        {
            st.particles = self.particles.live;
        }
        #[cfg(feature = "capture")]
        self.readbacks.after_submit(&st);
    }

    /// Bring the mesh buffers in line with the `MeshLibrary` when it changed:
    /// only the added, replaced or removed meshes are written, and a buffer
    /// that ran out of room doubles with one GPU copy (a game that builds
    /// its roads once pays this on the first frames; a game that streams
    /// chunks pays each chunk's own bytes). No work when nothing changed.
    #[cfg(feature = "meshes")]
    fn sync_meshes(&mut self, world: &World) {
        let lib = world.try_res::<mesh::MeshLibrary>();
        let (sync, changed) = self.mesh_store.sync_tables(lib.as_deref());
        if changed.is_empty() {
            return;
        }
        // A buffer that grew: a bigger one, the old contents copied across on
        // the GPU, submitted before any write so a write into a moved mesh's
        // range lands after the copy.
        let grow = |device: &wgpu::Device, enc: &mut wgpu::CommandEncoder, old: &wgpu::Buffer, label, size, usage, copy: u64| {
            let new = mesh_gpu_buffer(device, label, size, usage);
            if copy > 0 {
                enc.copy_buffer_to_buffer(old, 0, &new, 0, Some(copy));
            }
            new
        };
        let (vb_new, ib_new) = (self.mesh_vb.size() != sync.vb_size, self.mesh_ib.size() != sync.ib_size);
        if vb_new || ib_new {
            let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("evani.meshes.grow") });
            if vb_new {
                self.mesh_vb = grow(&self.device, &mut enc, &self.mesh_vb, "evani.meshes.vb", sync.vb_size, wgpu::BufferUsages::VERTEX, sync.vb_copy);
            }
            if ib_new {
                self.mesh_ib = grow(&self.device, &mut enc, &self.mesh_ib, "evani.meshes.ib", sync.ib_size, wgpu::BufferUsages::INDEX, sync.ib_copy);
            }
            self.queue.submit([enc.finish()]);
        }
        write_mesh_ranges(&self.queue, &self.mesh_vb, &self.mesh_ib, &sync);
        self.mesh_ranges[changed.clone()]
            .copy_from_slice(&self.mesh_store.ranges()[changed.clone()]);
        self.mesh_tris[changed.clone()].copy_from_slice(&self.mesh_store.tris()[changed]);
    }
}

/// A shared mesh buffer of `size` bytes (rounded up to 4, at least 4) that
/// can be written to and copied from when it has to grow.
#[cfg(feature = "meshes")]
fn mesh_gpu_buffer(device: &wgpu::Device, label: &str, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: size.max(4).next_multiple_of(4),
        usage: usage | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    })
}

/// The `write_buffer` calls of a mesh sync.
#[cfg(feature = "meshes")]
fn write_mesh_ranges(queue: &wgpu::Queue, vb: &wgpu::Buffer, ib: &wgpu::Buffer, sync: &mesh::MeshSync) {
    for w in &sync.writes {
        queue.write_buffer(if w.buf == mesh::MeshBuf::Vertex { vb } else { ib }, w.offset, &w.bytes);
    }
}

/// The store's draw ranges and triangle counts for every mesh slot.
#[cfg(feature = "meshes")]
fn mesh_tables(store: &mesh::MeshStore) -> ([(u32, u32, i32); MESH_SLOTS], [u32; MESH_SLOTS]) {
    let (mut ranges, mut tris) = ([(0, 0, 0); MESH_SLOTS], [0; MESH_SLOTS]);
    ranges.copy_from_slice(&store.ranges()[..MESH_SLOTS]);
    tris.copy_from_slice(&store.tris()[..MESH_SLOTS]);
    (ranges, tris)
}

/// Vertex and index buffers holding `b` (built-ins only: they never change).
#[cfg(all(feature = "forward", not(feature = "meshes")))]
fn mesh_gpu_buffers(device: &wgpu::Device, queue: &wgpu::Queue, b: &mesh::MeshBuffers) -> (wgpu::Buffer, wgpu::Buffer) {
    let buffer = |label, bytes: &[u8], usage| {
        let buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: (bytes.len() as u64).max(4).next_multiple_of(4),
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&buf, 0, bytes);
        buf
    };
    (
        buffer("evani.meshes.vb", &b.vb, wgpu::BufferUsages::VERTEX),
        buffer("evani.meshes.ib", &b.ib, wgpu::BufferUsages::INDEX),
    )
}

/// The sprite atlas texture: built-in cells on top, a kit's sheet below,
/// one bind group per filter (`[linear, nearest]`) and the uv table.
struct Atlas {
    _tex: wgpu::Texture,
    bg: [wgpu::BindGroup; 2],
    size: [u32; 2],
    /// Revision of the sheet in the texture (`None`: no sheet).
    sheet_rev: Option<u64>,
    /// `SpriteArt` revision in the texture.
    #[cfg(feature = "sprite-art")]
    art_rev: u64,
    /// uv table index of named cell `ART_CELL0` (after the built-in cells
    /// and the kit's sheet frames).
    #[cfg(feature = "sprite-art")]
    art_base: usize,
    /// The packed layout and each frame's pixel-art flag (uv rebuilds).
    #[cfg(feature = "sprite-art")]
    layout: Option<(crate::art::Packed, Vec<bool>)>,
    uvs: Vec<[f32; 4]>,
    uv_nearest: bool,
}

impl Atlas {
    fn build(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layouts: &Layouts,
        samplers: [&wgpu::Sampler; 2],
        ring: &wgpu::Buffer,
        look: &LookData,
        sheet: Option<&SpriteSheet>,
    ) -> Self {
        let sheet = sheet.filter(|s| s.is_valid() && s.width > 0 && s.height > 0);
        let size = atlas_size(sheet);
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("evani.atlas"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let write = |px: &[u8], origin: [u32; 2], w: u32, h: u32| {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: origin[0],
                        y: origin[1],
                        z: 0,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                px,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(w * 4),
                    rows_per_image: Some(h),
                },
                wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
            );
        };
        write(&build_atlas(look), [0, 0], crate::atlas::ATLAS_PX, crate::atlas::ATLAS_PX);
        if let Some(s) = sheet {
            write(&s.rgba8, SHEET_ORIGIN, s.width, s.height);
        }
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        let bg = [
            a_group(device, layouts, &view, samplers[0], ring),
            a_group(device, layouts, &view, samplers[1], ring),
        ];
        let mut uvs = Vec::new();
        let frames = sheet.map_or(&[][..], |s| &s.frames[..]);
        shaders::sprite_uv_table(size, SHEET_ORIGIN, frames, false, &mut uvs);
        Self {
            _tex: tex,
            bg,
            size,
            sheet_rev: sheet.map(|s| s.revision),
            #[cfg(feature = "sprite-art")]
            art_rev: 0,
            #[cfg(feature = "sprite-art")]
            art_base: uvs.len(),
            #[cfg(feature = "sprite-art")]
            layout: None,
            uvs,
            uv_nearest: false,
        }
    }

    /// Sprite art: the built-in cells, the kit's sheet and every named
    /// frame packed with gutters into one atlas with a mip chain. A set that
    /// doesn't fit the device is logged and dropped (named art first, then
    /// the kit's sheet); the plain atlas is the last resort.
    #[cfg(feature = "sprite-art")]
    fn build_art(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layouts: &Layouts,
        samplers: [&wgpu::Sampler; 2],
        ring: &wgpu::Buffer,
        world: &World,
        max_dim: u32,
    ) -> Self {
        use crate::art::{self, ArtSource, FrameRef};
        use crate::atlas::{ATLAS_CELL_PX, ATLAS_PX};
        use crate::world::ATLAS_GRID;
        let look = world.res::<LookData>();
        let sheet = world.try_res::<SpriteSheet>();
        let sheet = sheet.as_deref().filter(|s| s.is_valid() && s.width > 0 && s.height > 0);
        let named = world.try_res::<art::SpriteArt>();
        let art_rev = named.as_ref().map_or(0, |a| a.revision());
        let builtin = build_atlas(&look);
        let mut frames: Vec<FrameRef> = (0..ATLAS_GRID * ATLAS_GRID)
            .map(|c| FrameRef {
                name: "",
                source: ArtSource::Engine,
                sheet: &builtin,
                sheet_w: ATLAS_PX,
                rect: [c % ATLAS_GRID * ATLAS_CELL_PX, c / ATLAS_GRID * ATLAS_CELL_PX, ATLAS_CELL_PX, ATLAS_CELL_PX],
                pixel_art: false,
            })
            .collect();
        let engine = frames.len();
        if let Some(s) = sheet {
            frames.extend(s.frames.iter().map(|r| FrameRef {
                name: "",
                source: ArtSource::Kit,
                sheet: &s.rgba8,
                sheet_w: s.width,
                rect: *r,
                pixel_art: false,
            }));
        }
        let base = frames.len();
        if let Some(a) = named.as_deref() {
            frames.extend(a.frames());
        }
        let mut fitted = None;
        let mut tried = usize::MAX;
        for keep in [frames.len(), base, engine] {
            if keep == tried {
                continue;
            }
            tried = keep;
            match art::pack(&frames[..keep], max_dim) {
                Ok(p) => {
                    fitted = Some((keep, p));
                    break;
                }
                Err(e) => world.res_mut::<ErrorLog>().error(format!("{e} ({keep} frames); dropping the rest")),
            }
        }
        let Some((keep, packed)) = fitted else {
            let mut a = Self::build(device, queue, layouts, samplers, ring, &look, sheet);
            a.art_rev = art_rev;
            return a;
        };
        let frames = &frames[..keep];
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("evani.atlas"),
            size: wgpu::Extent3d {
                width: packed.size[0],
                height: packed.size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: packed.levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (k, px) in art::build_levels(frames, &packed).iter().enumerate() {
            let (w, h) = (packed.size[0] >> k, packed.size[1] >> k);
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &tex,
                    mip_level: k as u32,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                px,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(w * 4),
                    rows_per_image: Some(h),
                },
                wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
            );
        }
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        // `render.pixel_art` keeps level 0: the nearest group sees no mips.
        let level0 = tex.create_view(&wgpu::TextureViewDescriptor {
            mip_level_count: Some(1),
            ..Default::default()
        });
        let bg = [
            a_group(device, layouts, &view, samplers[0], ring),
            a_group(device, layouts, &level0, samplers[1], ring),
        ];
        let pixel: Vec<bool> = frames.iter().map(|f| f.pixel_art).collect();
        let mut uvs = Vec::new();
        art::uv_table(&packed, &pixel, false, &mut uvs);
        Self {
            _tex: tex,
            bg,
            size: packed.size,
            sheet_rev: sheet.map(|s| s.revision),
            art_rev,
            art_base: base,
            layout: Some((packed, pixel)),
            uvs,
            uv_nearest: false,
        }
    }
}

fn a_group(
    device: &wgpu::Device,
    layouts: &Layouts,
    view: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
    ring: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &layouts.a,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: ring,
                    offset: 0,
                    size: wgpu::BufferSize::new(SMALL_BINDING),
                }),
            },
        ],
    })
}

/// A clear lets tiled GPUs start without fetching the old attachment.
/// Preserve it for blending and for shaders that can skip pixels.
fn post_load(overwrite: bool) -> wgpu::LoadOp<wgpu::Color> {
    if overwrite {
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT)
    } else {
        wgpu::LoadOp::Load
    }
}

fn begin_color<'e>(
    enc: &'e mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
    label: &'static str,
    ts: Option<wgpu::RenderPassTimestampWrites<'_>>,
    load: wgpu::LoadOp<wgpu::Color>,
) -> wgpu::RenderPass<'e> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load,
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: ts,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

struct GpuRefs<'a> {
    targets: &'a [Target],
    pipes: &'a Pipelines,
    small_bg: &'a wgpu::BindGroup,
    small_depth_bg: Option<&'a wgpu::BindGroup>, #[cfg(feature = "effect-mesh")] device: &'a wgpu::Device, #[cfg(feature = "effect-mesh")] layouts: &'a Layouts, #[cfg(feature = "effect-mesh")] sampler: &'a wgpu::Sampler, // mesh draws (effect-mesh) build their bind group per draw
}

/// The GPU [`PostRecorder`]: one render pass per effect draw.
struct Recorder<'a> {
    gpu: GpuRefs<'a>,
    enc: &'a mut wgpu::CommandEncoder,
    ring: &'a mut Ring,
    timer: &'a mut Timer,
    effect: usize,
    post: &'a dyn PostEffect,
    opaque_hdr: &'a mut bool,
    pass: &'static str,
    draws: &'a mut u32,
}

impl PostRecorder for Recorder<'_> {
    fn target_size(&self, target: &str) -> [f32; 2] {
        self.gpu
            .targets
            .iter()
            .find(|t| t.name == target)
            .map_or([0.0; 2], |t| [t.size[0] as f32, t.size[1] as f32])
    }

    fn draw(&mut self, shader: usize, src: Option<&str>, dst: &str, uniforms: &[f32]) {
        let Some(pipe) = self.gpu.pipes.effect(self.effect, shader) else {
            return;
        };
        let Some(dst) = self.gpu.targets.iter().find(|t| t.name == dst) else {
            return;
        };
        let Some(sh) = self.post.shaders().get(shader) else {
            return;
        };
        let depth = sh.depth;
        let bg = match src {
            Some(s) => {
                let t = self.gpu.targets.iter().find(|t| t.name == s);
                match t.and_then(|t| if depth { t.bg_depth.as_ref() } else { t.bg.as_ref() }) {
                    Some(bg) => bg,
                    None => return,
                }
            }
            None if depth => match self.gpu.small_depth_bg {
                Some(bg) => bg,
                None => return,
            },
            None => self.gpu.small_bg,
        };
        let off = self.ring.push(uniforms);
        let ts = self.timer.pass(self.pass);
        let full = sh.blend == Blend::Replace && sh.slots.is_empty() && self.post.writes_entire_target(shader);
        if dst.name == "hdr" {
            *self.opaque_hdr &= sh.slots.is_empty() && self.post.preserves_opaque_hdr(shader);
        }
        let mut rp = begin_color(self.enc, &dst.view, self.pass, ts, post_load(full));
        rp.set_pipeline(pipe);
        rp.set_bind_group(0, bg, &[off]);
        rp.draw(0..3, 0..1);
        *self.draws += 1;
    } #[cfg(feature = "effect-mesh")] fn draw_mesh(&mut self, shader: usize, src: &str, field: &str, dst: &str, zbuf: &str, clear_depth: bool, vertices: u32, uniforms: &[f32]) { record_mesh(self, shader, src, field, dst, zbuf, clear_depth, vertices, uniforms) }
}

fn find_target<'a>(targets: &'a [Target], name: &str) -> Option<&'a Target> {
    targets.iter().find(|t| t.name == name)
}

#[cfg(feature = "msdf")]
impl Gpu {
    /// The `ui` pass (S3-13b fix, DECISIONS "The HUD after post"): the HUD
    /// sprites (`msdf::HUD_LAYER` and above, `from..count` of the sorted
    /// list) drawn with the MSDF sprite variant into `ldr` after the tone map
    /// and every post effect, so their colours land as authored. Returns the
    /// draw count.
    fn draw_ui(&mut self, enc: &mut wgpu::CommandEncoder, name: &'static str, from: u32, count: u32, off: u32, pixel_art: bool) -> u32 {
        if from >= count {
            return 0;
        }
        let (Some(pipe), Some(ldr)) = (self.pipes.ui(), find_target(&self.targets, "ldr")) else {
            return 0;
        };
        let ts = self.timer.pass(name);
        let mut rp = begin_color(enc, &ldr.view, name, ts, wgpu::LoadOp::Load);
        let atlas_bg = if pixel_art { &self.atlas.bg[1] } else { &self.atlas.bg[0] };
        rp.set_pipeline(pipe);
        rp.set_bind_group(0, atlas_bg, &[off]);
        rp.set_bind_group(1, &self.msdf.bg, &[]);
        rp.set_vertex_buffer(0, self.sprites.buf.slice(..));
        rp.draw(0..6, from..count);
        1
    }
}

// The first-person view-model pass (feature `view-model`, S5-E3), at the
// end so no line above moves.
#[cfg(feature = "view-model")]
#[path = "view_model.rs"]
mod view_model;
#[cfg(feature = "shadow-cascades")]
mod cascade;
#[cfg(feature = "ambient")]
mod ambient;
// The shader pre-warm hold (feature `prewarm`, ChimpDuty intake).
#[cfg(feature = "prewarm")]
mod prewarm;
// Game passes (feature `game-passes`, CORE_REQUESTS `game-gpu-passes`).
#[cfg(feature = "game-passes")]
mod game_pass;
// The studio's swatch balls (feature `swatches`), at the end so no line
// above moves.
#[cfg(feature = "swatches")]
mod swatch;
// tier-settle on the page (capture builds), at the end so no line above moves.
#[cfg(feature = "capture")]
mod settle;
// Module-drawn world geometry (feature `world-draws`, evani-grass), at the
// end so no line above moves.
#[cfg(feature = "world-draws")]
mod world_draw;

/// A mesh effect's draw (feature `effect-mesh`): its bind group (the source,
/// sampler, ring uniforms, scene depth and the `field` target), its own depth
/// target cleared or kept, `vertices` vertices from the vertex index.
#[cfg(feature = "effect-mesh")]
#[allow(clippy::too_many_arguments)]
fn record_mesh(rec: &mut Recorder<'_>, shader: usize, src: &str, field: &str, dst: &str, zbuf: &str, clear_depth: bool, vertices: u32, uniforms: &[f32]) {
    if dst == "hdr" {
        *rec.opaque_hdr = false;
    }
    let Some(pipe) = rec.gpu.pipes.effect(rec.effect, shader) else {
        return;
    };
    let t = |n: &str| rec.gpu.targets.iter().find(|t| t.name == n);
    let (Some(dst), Some(zb), Some(src), Some(field), Some(depth)) = (t(dst), t(zbuf), t(src), t(field), t("depth")) else {
        return;
    };
    let bg = rec.gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("evani.effect_mesh"),
        layout: &rec.gpu.layouts.adf,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&src.view) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(rec.gpu.sampler) },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &rec.ring.buf, offset: 0, size: wgpu::BufferSize::new(SMALL_BINDING) }),
            },
            wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&depth.view) },
            wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(&field.view) },
        ],
    });
    let off = rec.ring.push(uniforms);
    let ts = rec.timer.pass(rec.pass);
    let mut rp = rec.enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(rec.pass),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &dst.view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
        })],
        // Its own depth: cleared to the far value (reversed depth: 0), or
        // as the last mesh draw left it.
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: &zb.view,
            depth_ops: Some(wgpu::Operations { load: if clear_depth { wgpu::LoadOp::Clear(0.0) } else { wgpu::LoadOp::Load }, store: wgpu::StoreOp::Store }),
            stencil_ops: None,
        }),
        timestamp_writes: ts,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    rp.set_pipeline(pipe);
    rp.set_bind_group(0, &bg, &[off]);
    rp.draw(0..vertices, 0..1);
    *rec.draws += 1;
}

// The lamps' shadow maps (feature `lamp-shadows`), at the end so no line
// above moves.
#[cfg(feature = "lamp-shadows")]
mod lamps;
// Skinned bodies from a kit's memory (feature `kit-figures`).
#[cfg(feature = "kit-figures")]
mod figures;
