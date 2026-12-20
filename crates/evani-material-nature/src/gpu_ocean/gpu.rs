//! Render-thread producer. All scratch storage, history and mip reduction
//! stay on the WebGPU device. No compute pipeline is made until first use.
use super::{FFT_WGSL, GpuOcean, RESOLUTION, SURFACE_LEVELS, TILE_METRES, Uniform};
use evani_core::{ecs::World, overlay::ErrorLog};
use evani_render::world_draw::{WorldDraw, WorldGpu};
use std::cell::{Cell, RefCell};
use wgpu::{BindGroup, BindGroupEntry, BindingResource, ComputePipeline, Device, TextureView};

const LAYERS: u32 = TILE_METRES.len() as u32;

/// The current, GPU-resident fields. Both views are `texture_2d_array<f32>`
/// (RGBA16Float). Use a repeating linear sampler, layer i and
/// `world_xz / TILE_METRES[i] + 0.5 / RESOLUTION`. Refresh the view handles
/// each frame or cache a pair of bind groups per generation.
#[derive(Clone)]
pub struct GpuOceanViews {
    /// Local horizontal displacement in X and Z, elevation and vertical velocity.
    /// One mip, metres and metres per second.
    pub displacement: TextureView,
    /// Two slopes, horizontal Jacobian and persistent foam coverage (0..1).
    /// Includes the full mip chain.
    pub surface: TextureView,
    /// Index of the current foam history, 0 or 1.
    pub surface_index: usize,
    /// Changes when the field resources are re-created.
    pub generation: u64,
}

impl GpuOcean {
    /// Call in a world draw registered after the nature module. Returns
    /// cheap handle clones or `None` if disabled, not prepared or unavailable.
    pub fn views(&self) -> Option<GpuOceanViews> {
        if !self.enabled() || self.output.failed.get() {
            return None;
        }
        let state = self.output.state.borrow();
        let s = state.as_ref()?;
        s.last?;
        Some(GpuOceanViews {
            displacement: s.displacement.clone(),
            surface: s.surfaces[s.index].clone(),
            surface_index: s.index,
            generation: self.output.generation.get(),
        })
    }
}

#[derive(Default)]
pub(super) struct Output {
    state: RefCell<Option<State>>,
    generation: Cell<u64>,
    failed: Cell<bool>,
    error: RefCell<Option<String>>,
}

impl Output {
    pub(super) fn report(&self, world: &World) {
        if let Some(message) = self.error.take()
            && let Some(mut log) = world.try_res_mut::<ErrorLog>()
        {
            log.error(message);
        }
    }
}

struct State {
    device: Device,
    params: wgpu::Buffer,
    rows: ComputePipeline,
    columns: ComputePipeline,
    surface: ComputePipeline,
    mip: ComputePipeline,
    row_group: BindGroup,
    column_group: BindGroup,
    surface_group: [BindGroup; 2],
    mip_groups: [Vec<BindGroup>; 2],
    displacement: TextureView,
    surfaces: [TextureView; 2],
    index: usize,
    last: Option<Uniform>,
}

fn array(device: &Device, label: &str, levels: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: RESOLUTION,
            height: RESOLUTION,
            depth_or_array_layers: LAYERS,
        },
        mip_level_count: levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
}

fn view(texture: &wgpu::Texture, level: u32, levels: u32) -> TextureView {
    texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        base_mip_level: level,
        mip_level_count: Some(levels),
        ..Default::default()
    })
}

fn binding(binding: u32, view: &TextureView) -> BindGroupEntry<'_> {
    BindGroupEntry {
        binding,
        resource: BindingResource::TextureView(view),
    }
}

impl State {
    fn new(device: &Device) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("nature.gpu_ocean"),
            source: wgpu::ShaderSource::Wgsl(FFT_WGSL.into()),
        });
        let pipeline = |name: &str| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(name),
                layout: None,
                module: &module,
                entry_point: Some(name),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        let rows = pipeline("rows");
        let columns = pipeline("columns");
        let surface = pipeline("surface");
        let mip = pipeline("mip");
        let buf = |label: &str, size, usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        let params = buf(
            "ocean forcing",
            size_of::<Uniform>() as u64,
            wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        );
        let scratch = buf(
            "ocean row FFT",
            u64::from(RESOLUTION * RESOLUTION * LAYERS * 16),
            wgpu::BufferUsages::STORAGE,
        );
        let displacement = view(&array(device, "ocean displacement", 1), 0, 1);
        let history = [
            array(device, "ocean foam A", SURFACE_LEVELS),
            array(device, "ocean foam B", SURFACE_LEVELS),
        ];
        let surfaces = history.each_ref().map(|t| view(t, 0, SURFACE_LEVELS));
        // Bind only the resources each entry accesses so reads and writes
        // never alias a subresource in one WebGPU usage scope.
        let group = |pipeline: &ComputePipeline, entries: &[BindGroupEntry<'_>]| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("ocean fields"),
                layout: &pipeline.get_bind_group_layout(0),
                entries,
            })
        };
        let forcing = || BindGroupEntry {
            binding: 0,
            resource: params.as_entire_binding(),
        };
        let work = || BindGroupEntry {
            binding: 1,
            resource: scratch.as_entire_binding(),
        };
        let row_group = group(&rows, &[forcing(), work()]);
        let column_group = group(&columns, &[work(), binding(2, &displacement)]);
        let base = history.each_ref().map(|t| view(t, 0, 1));
        let surface_group = std::array::from_fn(|i| {
            group(
                &surface,
                &[
                    forcing(),
                    binding(3, &displacement),
                    binding(4, &base[1 - i]),
                    binding(5, &base[i]),
                ],
            )
        });
        let mip_groups = history.each_ref().map(|t| {
            (1..SURFACE_LEVELS)
                .map(|level| {
                    group(
                        &mip,
                        &[
                            binding(6, &view(t, level - 1, 1)),
                            binding(7, &view(t, level, 1)),
                        ],
                    )
                })
                .collect()
        });
        Self {
            device: device.clone(),
            params,
            rows,
            columns,
            surface,
            mip,
            row_group,
            column_group,
            surface_group,
            mip_groups,
            displacement,
            surfaces,
            index: 1,
            last: None,
        }
    }

    fn encode(
        &mut self,
        gpu: &WorldGpu<'_>,
        enc: &mut wgpu::CommandEncoder,
        ts: Option<wgpu::ComputePassTimestampWrites<'_>>,
        frame: Uniform,
    ) {
        let Some(data) = frame.advance(self.last) else {
            return;
        };
        self.last = Some(frame);
        self.index = 1 - self.index;
        gpu.queue
            .write_buffer(&self.params, 0, bytemuck::bytes_of(&data));
        let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("nature.gpu_ocean"),
            timestamp_writes: ts,
        });
        for (pipeline, group) in [
            (&self.rows, &self.row_group),
            (&self.columns, &self.column_group),
        ] {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &[]);
            pass.dispatch_workgroups(RESOLUTION, LAYERS, 1);
        }
        pass.set_pipeline(&self.surface);
        pass.set_bind_group(0, &self.surface_group[self.index], &[]);
        pass.dispatch_workgroups(RESOLUTION / 8, RESOLUTION / 8, LAYERS);
        pass.set_pipeline(&self.mip);
        for (i, group) in self.mip_groups[self.index].iter().enumerate() {
            let count = (RESOLUTION >> (i + 1)).div_ceil(8);
            pass.set_bind_group(0, group, &[]);
            pass.dispatch_workgroups(count, count, LAYERS);
        }
    }
}

pub(super) struct Producer(GpuOcean);

impl Producer {
    pub(super) fn new(ocean: GpuOcean) -> Self {
        Self(ocean)
    }
}

impl WorldDraw for Producer {
    fn name(&self) -> &'static str {
        "nature.gpu_ocean"
    }

    fn prepare(
        &self,
        gpu: &WorldGpu<'_>,
        enc: &mut wgpu::CommandEncoder,
        ts: Option<wgpu::ComputePassTimestampWrites<'_>>,
    ) {
        let output = &self.0.output;
        let mut state = output.state.borrow_mut();
        let Some(frame) = self.0.current.get() else {
            *state = None;
            return;
        };
        if state.as_ref().is_none_or(|s| &s.device != gpu.device) {
            let id = output.generation.get().wrapping_add(1);
            output.generation.set(id);
            output.failed.set(false);
            let scope = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
            *state = Some(State::new(gpu.device));
            let validation = scope.pop();
            let output = std::rc::Rc::downgrade(output);
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(e) = validation.await
                    && let Some(out) = output.upgrade()
                    && out.generation.get() == id
                {
                    out.failed.set(true);
                    out.error.replace(Some(format!(
                        "material.nature.gpu_ocean: WebGPU setup failed: {e}"
                    )));
                }
            });
        }
        if !output.failed.get()
            && let Some(s) = state.as_mut()
        {
            s.encode(gpu, enc, ts, frame);
        }
    }

    // Consumers bind the fields and decide the shape and shading of their ocean.
    fn draw(&self, _gpu: &WorldGpu<'_>, _pass: &mut wgpu::RenderPass<'_>) -> u32 {
        0
    }
}
