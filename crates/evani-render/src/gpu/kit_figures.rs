//! Kit figures on the GPU (feature `kit-figures`; the CPU side and the WGSL
//! contract are in [`crate::kit_figures`]).
//!
//! * All meshes share one vertex and one index buffer; every draw's header,
//!   the joints and the kit's own records are one storage buffer, written once
//!   a frame. So a draw of the next figure changes no binding at all, and the
//!   next paint changes the pipeline and group 2.
//! * Groups: 0 the frame (the shadow uniform in the depth passes), 1 the kit's
//!   data and textures, 2 the figures, 3 the lights.
//! * One pipeline for each paint, built off the main thread from one module.
//!   The module is the engine's forward module as the meshes draw with it (the
//!   look's slots, the lamps, the kit's mesh code), so a new look or new kit
//!   code builds them again; the old ones draw until then. A paint without a
//!   pipeline doesn't draw.
//! * Depth passes have two: whole figures, and open ones with the kit's holes.
//! * Texture arrays load once the tier has settled and are bound when their
//!   last layer is in.

use std::cell::RefCell;
use std::rc::Rc;

use evani_core::ecs::World;
use evani_core::overlay::ErrorLog;
use evani_core::slots::ShaderSlots;
use evani_core::tiers::Tiers;
use wasm_bindgen::JsValue;

use super::kit_textures as files;
use super::{FORWARD, Key, Layouts, MSAA_SAMPLES, Pipelines, queue};
use crate::cull::Planes;
use crate::kit_figures::{self as kf, FigureVertex, KitFigures, MAX_TEXTURES, Run};
use crate::kit_material::KitMaterial;
use crate::kit_textures::{default_anisotropy, pick_format};
use crate::post::PostEffects;
use crate::splice::Bodies;
use crate::texture::{self, DeviceTex, TexFormat};

/// What the off-thread compile reports: the browser's pipeline (kept alive
/// until the build reuses it), or why there is none.
type Done = Rc<RefCell<Option<Result<JsValue, String>>>>;

/// One pipeline and the build that will replace it.
#[derive(Default)]
struct Slot {
    pipe: Option<wgpu::RenderPipeline>,
    /// The code `pipe` was made from, or was last tried with.
    turn: u64,
    warm: Option<(u64, Done)>,
}

impl Slot {
    /// Get on with the pipeline for the code `turn`: start its build, or take
    /// the finished one. Returns why it failed, once.
    fn step(&mut self, device: &wgpu::Device, turn: u64, make: impl Fn() -> wgpu::RenderPipeline) -> Option<String> {
        if self.turn == turn {
            return None;
        }
        if let Some((of, done)) = self.warm.take_if(|(of, done)| *of != turn || done.borrow().is_some()) {
            let done = done.borrow_mut().take();
            if let (true, Some(done)) = (of == turn, done) {
                self.turn = turn;
                return match done {
                    // The browser answers this call from the compile it just did.
                    Ok(_kept) => {
                        self.pipe = Some(make());
                        None
                    }
                    Err(e) => Some(e),
                };
            }
        }
        if self.warm.is_some() {
            return None;
        }
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let caught = queue::warm_call(device, &make);
        let err = scope.pop();
        match caught {
            queue::Caught::Built(p) => {
                self.pipe = Some(p);
                self.turn = turn;
            }
            queue::Caught::Warming(promise) => {
                let done = Done::default();
                let slot = done.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let bad = err.await;
                    let r = wasm_bindgen_futures::JsFuture::from(promise).await;
                    *slot.borrow_mut() = Some(match (bad, r) {
                        (Some(e), _) => Err(e.to_string()),
                        (None, Err(e)) => Err(evani_core::web::js_err(e)),
                        (None, Ok(p)) => Ok(p),
                    });
                });
                self.warm = Some((turn, done));
            }
        }
        None
    }
}

/// A texture array: on its way until every layer is in.
#[derive(Default)]
struct Arr {
    /// Size and format it loads; `None` before the first try.
    key: Option<(u32, TexFormat)>,
    tex: Option<(wgpu::Texture, wgpu::TextureView)>,
    waiting: usize,
}

struct File {
    texture: usize,
    layer: usize,
    key: (u32, TexFormat),
    url: String,
    bytes: Result<Vec<u8>, String>,
}

pub struct FigureGpu {
    layout: wgpu::BindGroupLayout,
    pl_lit: wgpu::PipelineLayout,
    pl_depth: wgpu::PipelineLayout,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    /// What the two buffers hold, in vertices and indices.
    sizes: (u32, u32),
    data: wgpu::Buffer,
    records: usize,
    staging: Vec<[f32; 4]>,
    runs: Vec<Run>,
    #[cfg(feature = "lamp-shadows")]
    casters: Vec<crate::lamp::shadow::Caster>,
    dummy: (wgpu::Texture, wgpu::TextureView),
    wrap: wgpu::Sampler,
    clamp: wgpu::Sampler,
    aniso: u16,
    arrays: Vec<Arr>,
    inbox: Rc<RefCell<Vec<File>>>,
    dev_tex: DeviceTex,
    /// Group 2 of each paint.
    groups: Vec<wgpu::BindGroup>,
    stale: bool,
    /// What the modules were made from, and how often they were.
    made: Option<[u64; 3]>,
    turn: u64,
    modules: Option<(wgpu::ShaderModule, wgpu::ShaderModule)>,
    holes: bool,
    /// Each paint's pipeline at one and at four samples a pixel.
    lit: [Vec<Slot>; 2],
    /// Whole and open figures in the depth passes.
    depth: [Slot; 2],
    faults: Rc<RefCell<Vec<String>>>,
}

const ATTRS: [wgpu::VertexAttribute; 8] = {
    const fn at(shader_location: u32, offset: u64, format: wgpu::VertexFormat) -> wgpu::VertexAttribute {
        wgpu::VertexAttribute { format, offset, shader_location }
    }
    [
        at(0, 0, wgpu::VertexFormat::Snorm16x4),
        at(1, 8, wgpu::VertexFormat::Snorm16x2),
        at(2, 12, wgpu::VertexFormat::Unorm16x2),
        at(3, 16, wgpu::VertexFormat::Snorm16x2),
        at(4, 20, wgpu::VertexFormat::Snorm16x4),
        at(5, 28, wgpu::VertexFormat::Uint8x4),
        at(6, 32, wgpu::VertexFormat::Unorm8x4),
        at(7, 36, wgpu::VertexFormat::Unorm8x4),
    ]
};

const fn buffers() -> [Option<wgpu::VertexBufferLayout<'static>>; 1] {
    [Some(wgpu::VertexBufferLayout { array_stride: size_of::<FigureVertex>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &ATTRS })]
}

fn buffer(device: &wgpu::Device, label: &str, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    let usage = usage | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
    device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: size.max(16), usage, mapped_at_creation: false })
}

impl FigureGpu {
    pub fn new(device: &wgpu::Device, layouts: &Layouts) -> Self {
        let e = |binding, ty| wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, ty, count: None };
        let mut entries = vec![
            e(0, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None }),
            e(1, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
            e(2, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
        ];
        entries.extend((0..MAX_TEXTURES as u32).map(|k| {
            e(3 + k, wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2Array,
                multisampled: false,
            })
        }));
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("evani.layout.figures"), entries: &entries });
        #[cfg(feature = "ambient")]
        let frame = &layouts.fwd_amb;
        #[cfg(not(feature = "ambient"))]
        let frame = &layouts.fwd;
        let kit = &layouts.kit.kit;
        #[cfg(feature = "point-lights")]
        let lit = [Some(frame), Some(kit), Some(&layout), Some(&layouts.lights.lights)];
        #[cfg(not(feature = "point-lights"))]
        let lit = [Some(frame), Some(kit), Some(&layout)];
        let pl = |label, bind_group_layouts: &[Option<&wgpu::BindGroupLayout>]| device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(label), bind_group_layouts, immediate_size: 0 });
        let pl_lit = pl("evani.layout.figures_lit", &lit);
        let pl_depth = pl("evani.layout.figures_depth", &[Some(&layouts.b), Some(kit), Some(&layout)]);
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("evani.figures.dummy"),
            size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = files::array_view(&tex);
        let f = device.features();
        Self {
            layout,
            pl_lit,
            pl_depth,
            vertices: buffer(device, "evani.figures.vertices", 0, wgpu::BufferUsages::VERTEX),
            indices: buffer(device, "evani.figures.indices", 0, wgpu::BufferUsages::INDEX),
            sizes: (0, 0),
            data: buffer(device, "evani.figures.data", 0, wgpu::BufferUsages::STORAGE),
            records: 1,
            staging: Vec::new(),
            runs: Vec::new(),
            #[cfg(feature = "lamp-shadows")]
            casters: Vec::new(),
            dummy: (tex, view),
            wrap: files::sampler(device, "evani.figures.wrap", wgpu::AddressMode::Repeat, 1),
            clamp: files::sampler(device, "evani.figures.clamp", wgpu::AddressMode::ClampToEdge, 1),
            aniso: 1,
            arrays: Vec::new(),
            inbox: Rc::default(),
            dev_tex: DeviceTex {
                astc: f.contains(wgpu::Features::TEXTURE_COMPRESSION_ASTC),
                bc: f.contains(wgpu::Features::TEXTURE_COMPRESSION_BC),
                etc2: f.contains(wgpu::Features::TEXTURE_COMPRESSION_ETC2),
            },
            groups: Vec::new(),
            stale: true,
            made: None,
            turn: 0,
            modules: None,
            holes: false,
            lit: Default::default(),
            depth: Default::default(),
            faults: Rc::default(),
        }
    }

    /// Take in this frame's figures: new meshes and textures, new code, and
    /// every draw with its joints. `four`: the picture has four samples a
    /// pixel. Returns whether something is held before the camera.
    #[allow(clippy::too_many_arguments)]
    pub fn prepare(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, world: &World, eye: [f32; 3], views: &[Planes], camera: &[[f32; 4]; 3], four: bool) -> bool {
        let Some(mut figures) = world.try_res_mut::<KitFigures>() else {
            return false;
        };
        let figures = &mut *figures;
        let mut errs: Vec<String> = core::mem::take(&mut *self.faults.borrow_mut());
        if !figures.paints().is_empty() {
            self.build(device, world, figures, four, &mut errs);
        }
        self.load(device, queue, world, figures, &mut errs);
        self.upload_meshes(device, queue, figures);
        figures.pack(eye, views, camera, &mut self.staging, &mut self.runs);
        if self.staging.len() > self.records {
            self.records = self.staging.len().next_power_of_two();
            self.data = buffer(device, "evani.figures.data", self.records as u64 * 16, wgpu::BufferUsages::STORAGE);
            self.stale = true;
        }
        if !self.staging.is_empty() {
            queue.write_buffer(&self.data, 0, bytemuck::cast_slice(&self.staging));
        }
        if self.stale || self.groups.len() != figures.paints().len() {
            self.stale = false;
            self.groups = figures.paints().iter().map(|p| self.group(device, p)).collect();
        }
        #[cfg(feature = "lamp-shadows")]
        {
            use crate::lamp::shadow::Caster;
            self.casters.clear();
            self.casters.extend(self.runs.iter().map(|r| if r.far.1 > 0 { Caster { ball: r.ball, hash: r.hash } } else { Caster::NONE }));
        }
        if !errs.is_empty() {
            let mut log = world.res_mut::<ErrorLog>();
            for e in errs {
                log.error(format!("kit figures: {e}"));
            }
        }
        self.runs.first().is_some_and(|r| r.hand)
    }

    /// Make the modules again when the kit's code, its paints, its mesh code
    /// or the look changed, and bring every pipeline up to them.
    fn build(&mut self, device: &wgpu::Device, world: &World, figures: &mut KitFigures, four: bool, errs: &mut Vec<String>) {
        let (shared, code, code_turn) = figures.code();
        let slots = world.res::<ShaderSlots>();
        let from = [code_turn, world.try_res::<KitMaterial>().map_or(0, |k| k.generations().0), slots.revision()];
        if self.made != Some(from) {
            self.made = Some(from);
            self.turn += 1;
            super::kit_material::sync_wgsl(world);
            let fx = world.res::<PostEffects>();
            match Pipelines::splice_key(Key::Engine(FORWARD), &fx, &slots, Bodies::Current) {
                Some(Ok(sp)) => {
                    let module = |label, source: String| {
                        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(source.into()) });
                        self.watch(label, &module);
                        module
                    };
                    self.modules = Some((module("evani.figures", kf::lit_source(&sp.source, shared, code, figures.paints())), module("evani.figures_depth", kf::depth_source(shared))));
                    self.holes = kf::has_holes(shared);
                }
                Some(Err(e)) => errs.push(format!("the forward shader: {e:?}")),
                None => {}
            }
        }
        drop(slots);
        let Some((lit, depth)) = &self.modules else {
            return;
        };
        let turn = self.turn;
        let slots = &mut self.lit[usize::from(four)];
        slots.resize_with(figures.paints().len(), Slot::default);
        for (s, p) in slots.iter_mut().zip(figures.paints()) {
            let entry = kf::entry(p, four);
            if let Some(e) = s.step(device, turn, || lit_pipeline(device, &self.pl_lit, lit, &entry, p.both_sides, four)) {
                errs.push(format!("paint {} failed to build: {e}", p.name));
            }
        }
        for (open, s) in self.depth.iter_mut().enumerate().take(1 + usize::from(self.holes)) {
            if let Some(e) = s.step(device, turn, || depth_pipeline(device, &self.pl_depth, depth, open == 1)) {
                errs.push(format!("the depth passes failed to build: {e}"));
            }
        }
        let done = |s: &Slot| s.turn == turn && s.pipe.is_some();
        figures.painted = self.lit[usize::from(four)].iter().all(done) && self.depth.iter().take(1 + usize::from(self.holes)).all(done);
    }

    /// Report what the browser says about a module's code.
    fn watch(&self, label: &'static str, module: &wgpu::ShaderModule) {
        let info = module.get_compilation_info();
        let faults = self.faults.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let m = info.await.messages;
            let line = |m: &wgpu::CompilationMessage| m.location.map_or(0, |l| l.line_number);
            faults.borrow_mut().extend(m.iter().filter(|m| m.message_type == wgpu::CompilationMessageType::Error).take(4).map(|m| format!("{label} line {}: {}", line(m), m.message)));
        });
    }

    /// Follow the texture arrays: fetch what the tier wants, take in what
    /// came.
    fn load(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, world: &World, figures: &mut KitFigures, errs: &mut Vec<String>) {
        let tier = world.res::<Tiers>().active().id.clone();
        let a = default_anisotropy(&tier);
        if a != self.aniso {
            self.aniso = a;
            self.wrap = files::sampler(device, "evani.figures.wrap", wgpu::AddressMode::Repeat, a);
            self.clamp = files::sampler(device, "evani.figures.clamp", wgpu::AddressMode::ClampToEdge, a);
            self.stale = true;
        }
        self.arrays.resize_with(figures.textures().len(), Arr::default);
        let came = core::mem::take(&mut *self.inbox.borrow_mut());
        for f in came {
            if self.arrays.get(f.texture).and_then(|a| a.key) != Some(f.key) {
                continue; // the tier changed meanwhile
            }
            let t = &figures.textures()[f.texture];
            if let Err(e) = self.arrive(device, queue, &f, t.layers.len(), t.color) {
                errs.push(format!("{}: {e}", f.url));
            }
        }
        if files::settled() {
            let format = pick_format(self.dev_tex, figures.formats());
            for (k, t) in figures.textures().iter().enumerate() {
                let key = (t.size_for(&tier), format);
                if self.arrays[k].key == Some(key) {
                    continue;
                }
                // The old size stays bound until the new one is in.
                self.arrays[k].key = Some(key);
                self.arrays[k].waiting = t.layers.len();
                for layer in 0..t.layers.len() {
                    let (Some(url), inbox) = (t.url(layer, key.0, format), self.inbox.clone()) else { continue };
                    wasm_bindgen_futures::spawn_local(async move {
                        let bytes = files::fetch(&url).await.and_then(|b| b.ok_or_else(|| "not found (404)".to_string()));
                        inbox.borrow_mut().push(File { texture: k, layer, key, url, bytes });
                    });
                }
            }
        }
        let all = figures.textures().iter().map(|t| t.layers.len()).sum::<usize>();
        let waiting = figures.textures().iter().zip(&self.arrays).map(|(t, a)| if a.key.is_none() { t.layers.len() } else { a.waiting }).sum::<usize>();
        figures.loaded = (all - waiting, all);
    }

    /// Put one file into its layer. The array is bound with its last one.
    fn arrive(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, f: &File, layers: usize, color: bool) -> Result<(), String> {
        let a = &mut self.arrays[f.texture];
        a.waiting = a.waiting.saturating_sub(1);
        if a.waiting == 0 {
            self.stale = true;
        }
        let bytes = f.bytes.as_ref().map_err(Clone::clone)?;
        let k = texture::parse_ktx2(bytes).map_err(ToString::to_string)?;
        let (Some(format), Some((bw, bb))) = (files::wgpu_format(k.vk_format, color), texture::block_of(k.vk_format)) else {
            return Err("not BC7, ASTC 4x4 or RGBA8".into());
        };
        if !device.features().contains(format.required_features()) {
            return Err("the device cannot sample this format".into());
        }
        let size = wgpu::Extent3d { width: k.width, height: k.height, depth_or_array_layers: layers as u32 };
        let levels = k.levels.len() as u32;
        // The first file of a new size makes a new array.
        let fits = |t: &wgpu::Texture| t.size() == size && t.format() == format && t.mip_level_count() == levels;
        if !a.tex.as_ref().is_some_and(|(t, _)| fits(t)) {
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("evani.figures.tex"),
                size,
                mip_level_count: levels,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let view = files::array_view(&tex);
            a.tex = Some((tex, view));
        }
        let Some((tex, _)) = &a.tex else {
            return Ok(());
        };
        for (lvl, &(off, len)) in k.levels.iter().enumerate() {
            let (w, h) = ((k.width >> lvl).max(1).div_ceil(bw), (k.height >> lvl).max(1).div_ceil(bw));
            let Some(data) = bytes.get(off..off + len) else {
                continue;
            };
            queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: tex, mip_level: lvl as u32, origin: wgpu::Origin3d { x: 0, y: 0, z: f.layer as u32 }, aspect: wgpu::TextureAspect::All },
                data,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * bb), rows_per_image: Some(h) },
                wgpu::Extent3d { width: w * bw, height: h * bw, depth_or_array_layers: 1 },
            );
        }
        Ok(())
    }

    /// Meshes that came since the last frame, into the shared buffers (made
    /// larger first when they must be).
    fn upload_meshes(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, figures: &mut KitFigures) {
        let want = figures.sizes();
        if want != self.sizes {
            let (vs, is) = (size_of::<FigureVertex>() as u64, 2);
            let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("evani.figures.grow") });
            let mut grow = |old: &mut wgpu::Buffer, label, had: u64, size: u64, usage| {
                let new = buffer(device, label, size, usage);
                if had > 0 {
                    enc.copy_buffer_to_buffer(old, 0, &new, 0, had.min(size));
                }
                *old = new;
            };
            grow(&mut self.vertices, "evani.figures.vertices", u64::from(self.sizes.0) * vs, u64::from(want.0) * vs, wgpu::BufferUsages::VERTEX);
            grow(&mut self.indices, "evani.figures.indices", u64::from(self.sizes.1) * is, u64::from(want.1) * is, wgpu::BufferUsages::INDEX);
            queue.submit([enc.finish()]);
            self.sizes = want;
        }
        for u in figures.take_uploads() {
            queue.write_buffer(&self.vertices, u64::from(u.vertices.0) * size_of::<FigureVertex>() as u64, bytemuck::cast_slice(&u.vertices.1));
            queue.write_buffer(&self.indices, u64::from(u.indices.0) * 2, bytemuck::cast_slice(&u.indices.1));
        }
    }

    fn group(&self, device: &wgpu::Device, p: &kf::FigurePaint) -> wgpu::BindGroup {
        let mut entries = vec![
            wgpu::BindGroupEntry { binding: 0, resource: self.data.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.wrap) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.clamp) },
        ];
        entries.extend((0..MAX_TEXTURES).map(|k| {
            // An array that still loads is grey nothing: the 1 x 1 stand-in.
            let a = p.textures.get(k).and_then(|&t| self.arrays.get(t)).filter(|a| a.waiting == 0).and_then(|a| a.tex.as_ref());
            wgpu::BindGroupEntry { binding: 3 + k as u32, resource: wgpu::BindingResource::TextureView(a.map_or(&self.dummy.1, |(_, v)| v)) }
        }));
        device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("evani.figures"), layout: &self.layout, entries: &entries })
    }

    fn streams(&self, rp: &mut wgpu::RenderPass<'_>) {
        rp.set_vertex_buffer(0, self.vertices.slice(..));
        rp.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint16);
    }

    /// Draw the figures of the world, or those held before the camera, into
    /// the picture. Groups 0, 1 and 3 are set. Returns the draw count and adds
    /// the triangles to `tris`.
    pub fn draw(&self, rp: &mut wgpu::RenderPass<'_>, hand: bool, four: bool, tris: &mut u32) -> u32 {
        let mut draws = 0;
        let mut set = None;
        for r in self.runs.iter().filter(|r| r.hand == hand && r.lit.1 > 0) {
            if set != Some(r.paint) {
                let (Some(pipe), Some(group)) = (self.lit[usize::from(four)].get(r.paint).and_then(|s| s.pipe.as_ref()), self.groups.get(r.paint)) else {
                    continue;
                };
                if set.is_none() {
                    self.streams(rp);
                }
                rp.set_pipeline(pipe);
                rp.set_bind_group(2, group, &[]);
                set = Some(r.paint);
            }
            rp.draw_indexed(r.lit.0..r.lit.0 + r.lit.1, r.base_vertex, r.head..r.head + 1);
            *tris = tris.saturating_add(r.lit.1 / 3);
            draws += 1;
        }
        draws
    }

    /// Draw into a depth pass whose shadow uniform is `bg` at `off`; group 1
    /// is set. `pick` gives the indices a figure draws there, by its number.
    fn draw_depth(&self, rp: &mut wgpu::RenderPass<'_>, bg: &wgpu::BindGroup, off: u32, pick: impl Fn(usize, &Run) -> (u32, u32)) -> u32 {
        let mut draws = 0;
        for (open, slot) in self.depth.iter().enumerate() {
            // Without holes in the kit's code open figures draw whole.
            let Some(pipe) = &slot.pipe else { continue };
            let mut set = None;
            for (k, r) in self.runs.iter().enumerate() {
                if usize::from(r.open && self.depth[1].pipe.is_some()) != open {
                    continue;
                }
                let (at, n) = pick(k, r);
                let Some(group) = self.groups.get(r.paint).filter(|_| n > 0) else {
                    continue;
                };
                if set.is_none() {
                    rp.set_pipeline(pipe);
                    rp.set_bind_group(0, bg, &[off]);
                    self.streams(rp);
                }
                if set != Some(r.paint) {
                    rp.set_bind_group(2, group, &[]);
                    set = Some(r.paint);
                }
                rp.draw_indexed(at..at + n, r.base_vertex, r.head..r.head + 1);
                draws += 1;
            }
        }
        draws
    }

    /// Everything that casts, into the sun's shadow map.
    pub fn draw_shadows(&self, rp: &mut wgpu::RenderPass<'_>, bg: &wgpu::BindGroup, off: u32) -> u32 {
        self.draw_depth(rp, bg, off, |_, r| r.far)
    }

    /// Everything on screen that occludes, as finely as the picture has it.
    #[cfg(feature = "gtao")]
    pub fn draw_seen(&self, rp: &mut wgpu::RenderPass<'_>, bg: &wgpu::BindGroup, off: u32) -> u32 {
        self.draw_depth(rp, bg, off, |_, r| if r.solid { r.lit } else { (0, 0) })
    }

    /// What a lamp's map face sees.
    #[cfg(feature = "lamp-shadows")]
    pub fn draw_lamp_face(&self, rp: &mut wgpu::RenderPass<'_>, bg: &wgpu::BindGroup, off: u32, face: &crate::lamp::shadow::Face) -> u32 {
        self.draw_depth(rp, bg, off, |k, r| if self.casters.get(k).is_some_and(|c| face.sees(c)) { r.far } else { (0, 0) })
    }

    /// The runs as casters, for the lamps' maps.
    #[cfg(feature = "lamp-shadows")]
    pub fn casters(&self) -> &[crate::lamp::shadow::Caster] {
        &self.casters
    }
}

fn lit_pipeline(device: &wgpu::Device, layout: &wgpu::PipelineLayout, module: &wgpu::ShaderModule, entry: &str, both_sides: bool, four: bool) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("evani.figures"),
        layout: Some(layout),
        vertex: wgpu::VertexState { module, entry_point: Some("fig_vs"), compilation_options: Default::default(), buffers: &buffers() },
        primitive: wgpu::PrimitiveState { cull_mode: if both_sides { None } else { Some(wgpu::Face::Back) }, ..Default::default() },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(crate::depth::COMPARE),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState { count: if four { MSAA_SAMPLES } else { 1 }, ..Default::default() },
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some(entry),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState { format: wgpu::TextureFormat::Rgba16Float, blend: None, write_mask: wgpu::ColorWrites::ALL })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// The meshes' shadow state (`gpu/frame.rs`), with or without the kit's holes.
fn depth_pipeline(device: &wgpu::Device, layout: &wgpu::PipelineLayout, module: &wgpu::ShaderModule, open: bool) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("evani.figures_depth"),
        layout: Some(layout),
        vertex: wgpu::VertexState { module, entry_point: Some(if open { "fig_hole_vs" } else { "fig_depth_vs" }), compilation_options: Default::default(), buffers: &buffers() },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState { constant: 2, slope_scale: 2.0, clamp: 0.0 },
        }),
        multisample: wgpu::MultisampleState::default(),
        fragment: open.then(|| wgpu::FragmentState { module, entry_point: Some("fig_hole_fs"), compilation_options: Default::default(), targets: &[] }),
        multiview_mask: None,
        cache: None,
    })
}
