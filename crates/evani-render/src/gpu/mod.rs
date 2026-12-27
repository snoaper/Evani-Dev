//! The WebGPU side of the renderer (wasm only): device start-up and
//! recovery, canvas size tracking, error reporting and the test hooks.
//! [`frame::Gpu`] owns one live device and draws.

#[cfg(feature = "capture")]
mod capture;
mod frame;
#[cfg(feature = "hooks")]
mod hooks;
#[cfg(feature = "particles")]
mod particles; #[cfg(feature = "trails")] mod trails; #[cfg(feature = "msdf")] mod msdf; #[cfg(feature = "pseudo3d")] mod pseudo3d;
mod pipelines; #[cfg(feature = "models")] mod models; #[cfg(feature = "relief")] mod models_relief; #[cfg(all(feature = "look-surface", not(feature = "relief")))] mod models_surface; #[cfg(feature = "point-lights")] mod lights; #[cfg(feature = "ambient")] mod ambient; #[cfg(feature = "gtao")] mod gtao; #[cfg(all(feature = "material-layers", not(feature = "relief")))] mod models_layers; #[cfg(all(feature = "material-recipes", not(feature = "relief")))] mod models_recipes; #[cfg(all(feature = "char-materials", not(feature = "relief")))] mod char_live;
mod timing; #[cfg(all(feature = "lights2d", not(feature = "msdf")))] mod lights2d;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use evani_core::ecs::World;
use evani_core::overlay::{ErrorLog, RenderStats};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::control::QualityDriver;
use crate::world::RenderWorld;
use crate::{GpuStatus, RenderParams, secure_context, webgpu_available};

/// Uncaptured GPU errors kept between frames (the rest are counted).
const MAX_PENDING_ERRORS: usize = 16;
/// Adaptive quality ignores this long after a device start or recovery.
const SETTLE_AFTER_START_MS: f64 = 1500.0;

/// What the async start-up hands to the next frame.
pub(crate) struct Init {
    pub instance: wgpu::Instance,
    pub surface: wgpu::Surface<'static>,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub timestamps: bool,
    /// The GPU name read from the browser when wgpu's is empty.
    pub adapter_label: String,
}

type Observer = (web_sys::ResizeObserver, Closure<dyn FnMut(js_sys::Array)>);
type InitSlot = Rc<RefCell<Option<Result<Init, String>>>>;

#[derive(Default)]
pub struct Renderer {
    status: GpuStatus,
    started: bool,
    pending: InitSlot,
    gpu: Option<frame::Gpu>,
    driver: QualityDriver,
    canvas: Option<web_sys::HtmlCanvasElement>,
    /// `render.pixel_art` as last applied to the canvas's upscale filter.
    pixelated: Option<bool>,
    css: Rc<Cell<[f32; 2]>>,
    /// The canvas's exact device-pixel box and the devicePixelRatio it was
    /// measured at (`[0, 0]` until the browser reports one).
    #[cfg(feature = "pixel-art")]
    px_box: Rc<Cell<([u32; 2], f32)>>,
    resize: Option<Observer>,
    errors: Arc<Mutex<Vec<String>>>,
    lost: Arc<AtomicBool>,
    lost_msg: Arc<Mutex<String>>,
    /// Device generation; callbacks of older devices are ignored.
    epoch: Arc<AtomicU32>,
    recoveries: u32,
    /// `performance.now()` of the last recovery.
    recovered_at: Option<f64>,
    /// An uncaptured out-of-memory error was seen (cleared when handled).
    oom: Arc<AtomicBool>,
    /// The reason screen is up: nothing more is drawn.
    stopped: bool,
    #[cfg(feature = "hooks")]
    hooks: hooks::Hooks,
}

/// A device lost again within this long after a recovery is explained
/// instead of restarted (the game had just come back and fell over again).
const RELOSS_WINDOW_MS: f64 = 120_000.0;

/// Show the right reason for a GPU that cannot start ([`crate::start_failure`]).
fn show_start_failure(has_gpu: bool, error: Option<&str>) {
    let why = crate::start_failure(secure_context(), has_gpu, error, &user_agent());
    evani_core::stop::show(&why.stop(error.unwrap_or(if has_gpu { "" } else { "navigator.gpu is missing" })));
}

/// `navigator.userAgent` ("" when it cannot be read).
fn user_agent() -> String {
    web_sys::window().and_then(|w| w.navigator().user_agent().ok()).unwrap_or_default()
}

impl Renderer {
    pub fn status(&self) -> GpuStatus {
        self.status.clone()
    }

    pub fn start(&mut self, world: &mut World, params: Option<RenderParams>) {
        self.started = true;
        self.driver = QualityDriver::new(params.map(|p| p.aq));
        if !webgpu_available() {
            self.status = GpuStatus::Unavailable("navigator.gpu missing".into());
            world.res_mut::<ErrorLog>().error("WebGPU unavailable");
            show_start_failure(false, None);
            return;
        }
        let Some(canvas) = find_canvas() else {
            self.status = GpuStatus::Unavailable("no canvas".into());
            world.res_mut::<ErrorLog>().error("render: could not find or create #evani-canvas");
            return;
        };
        self.css.set([canvas.client_width() as f32, canvas.client_height() as f32]);
        self.observe(&canvas, world);
        self.canvas = Some(canvas);
        #[cfg(feature = "hooks")]
        self.hooks.install();
        self.request_device(world);
    }

    /// Track the canvas's CSS size (and, with the `pixel-art` feature, its
    /// exact device-pixel box).
    fn observe(&mut self, canvas: &web_sys::HtmlCanvasElement, world: &mut World) {
        let css = self.css.clone();
        #[cfg(feature = "pixel-art")]
        let px_box = self.px_box.clone();
        let cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
            for e in entries.iter() {
                #[cfg(feature = "pixel-art")]
                px_box.set(device_box(&e));
                if let Ok(e) = e.dyn_into::<web_sys::ResizeObserverEntry>() {
                    let r = e.content_rect();
                    css.set([r.width() as f32, r.height() as f32]);
                }
            }
        });
        match web_sys::ResizeObserver::new(cb.as_ref().unchecked_ref()) {
            Ok(obs) => {
                #[cfg(feature = "pixel-art")]
                observe_device_box(&obs, canvas);
                #[cfg(not(feature = "pixel-art"))]
                obs.observe(canvas);
                self.resize = Some((obs, cb));
            }
            Err(e) => world
                .res_mut::<ErrorLog>()
                .error(format!("ResizeObserver: {}", evani_core::web::js_err(e))),
        }
    }

    fn request_device(&mut self, _world: &World) {
        let Some(canvas) = self.canvas.clone() else {
            return;
        };
        self.status = GpuStatus::Pending;
        // A large authored scene may need a vertex or index buffer over
        // WebGPU's default. Request only the actual largest startup allocation.
        #[cfg(feature = "dense-mesh")]
        let mesh_bytes = _world.try_res::<crate::mesh::MeshLibrary>().map_or(0, |lib| {
            let (v, i) = crate::mesh::MeshStore::initial_sizes(&lib);
            v.max(i)
        });
        #[cfg(not(feature = "dense-mesh"))]
        let mesh_bytes = 0;
        let slot = self.pending.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let r = init(canvas, mesh_bytes).await;
            *slot.borrow_mut() = Some(r);
        });
    }

    /// Retire the device before either restarting or stopping permanently.
    fn release_device(&mut self, _world: &World) {
        self.epoch.fetch_add(1, Ordering::SeqCst);
        self.gpu = None;
        #[cfg(feature = "gpu-pacing")]
        crate::pacing::device_dropped(_world);
    }

    pub fn frame(&mut self, world: &mut World, params: &RenderParams) {
        if !self.started {
            return;
        }
        if self.stopped {
            world.res_mut::<RenderWorld>().clear();
            return;
        }
        self.drain_errors(world);
        // Graphics memory ran out: step down to the lowest tier (kept for next time); already there, say why.
        if self.oom.swap(false, Ordering::SeqCst) && self.gpu.is_some() && !self.driver.step_down_for_memory(world) {
            let tier = world.res::<evani_core::tiers::Tiers>().active().id.clone();
            self.stopped = true;
            self.release_device(world);
            self.status = GpuStatus::Unavailable("out of graphics memory".into());
            evani_core::stop::show(&evani_core::stop::Why::GpuOutOfMemory.stop(format!("out of graphics memory at tier {tier}")));
            world.res_mut::<RenderWorld>().clear();
            return;
        }
        #[cfg(feature = "hooks")]
        {
            if self.hooks.poll(world)
                && let Some(g) = &self.gpu
            {
                world.res_mut::<ErrorLog>().note("test hook: destroying the GPU device");
                g.device.destroy();
            }
        }
        if self.lost.swap(false, Ordering::SeqCst) && self.gpu.is_some() {
            let msg = self.lost_msg.lock().map(|m| m.clone()).unwrap_or_default();
            let now = evani_core::web::performance_now();
            bump_lost(world);
            // Recover once; lost again soon after that: say why instead of a frozen picture.
            if self.recovered_at.is_some_and(|t| now - t < RELOSS_WINDOW_MS) {
                world.res_mut::<ErrorLog>().error(format!("GPU device lost again ({msg}); not restarting"));
                self.release_device(world);
                self.status = GpuStatus::Unavailable(format!("device lost: {msg}"));
                self.stopped = true;
                evani_core::stop::show(&evani_core::stop::Why::DeviceLost.stop(format!("device lost twice: {msg}")));
                world.res_mut::<RenderWorld>().clear();
                return;
            }
            self.recoveries += 1;
            self.recovered_at = Some(now);
            world.res_mut::<ErrorLog>().error(format!(
                "GPU device lost ({msg}); recovering (#{})",
                self.recoveries
            ));
            #[cfg(feature = "capture")]
            if let Some(g) = &mut self.gpu {
                g.readbacks.fail_all(world, "GPU device lost");
            }
            self.release_device(world);
            self.request_device(world);
        }
        if self.gpu.is_none() {
            let ready = self.pending.borrow_mut().take();
            match ready {
                Some(Ok(init)) => self.adopt(init, world),
                Some(Err(e)) => {
                    world.res_mut::<ErrorLog>().error(format!("WebGPU start failed: {e}"));
                    if self.recoveries == 0 {
                        show_start_failure(true, Some(&e));
                    } else {
                        // A failed recovery counts as another loss, and is the end of it.
                        bump_lost(world);
                        evani_core::stop::show(&evani_core::stop::Why::DeviceLost.stop(format!("restart after a loss failed: {e}")));
                    }
                    self.status = GpuStatus::Unavailable(e);
                    self.stopped = true;
                }
                None => {}
            }
        }
        // No device yet (start-up, or recovering from a loss): nothing drawn.
        #[cfg(feature = "hooks")]
        if self.gpu.is_none() {
            hooks::note_not_drawn("the GPU device is starting");
        }
        self.upscale_filter(world, params);
        #[cfg_attr(not(feature = "pixel-art"), allow(unused_mut))]
        let mut css = self.css.get();
        let dpr = web_sys::window().map_or(1.0, |w| w.device_pixel_ratio() as f32);
        // Pixel art sizes its backing store from the browser's exact
        // device-pixel box: `round(css x dpr)` can be one pixel off it at a
        // fractional devicePixelRatio (125 %, 150 % Windows scaling), and the
        // browser then stretches the canvas by that pixel, doubling one row
        // or column of art pixels. A CSS size of box / dpr makes
        // `render_size_exact` land on the box exactly.
        // The box is trusted only within a pixel or so of css x dpr: device
        // emulation (DevTools, headless captures) reports it unscaled.
        #[cfg(feature = "pixel-art")]
        if self.pixelated == Some(true) {
            let ([w, h], at) = self.px_box.get();
            let near = |b: u32, c: f32| (b as f32 - c * dpr).abs() <= 1.5;
            if w > 0 && h > 0 && at == dpr && dpr > 0.0 && near(w, css[0]) && near(h, css[1]) {
                css = [w as f32 / dpr, h as f32 / dpr];
            }
        }
        // Parked off-screen (live builds only): draw a few frames a second.
        #[cfg(feature = "capture")]
        if let Some(g) = &self.gpu
            && !paced(world, g.readbacks.idle())
        {
            world.res_mut::<RenderWorld>().clear();
            return;
        }
        match &mut self.gpu {
            Some(g) => g.frame(world, params, &mut self.driver, css, dpr),
            None => world.res_mut::<RenderWorld>().clear(),
        }
    }

}

/// Draw this frame? [`evani_core::capture::RenderPace`] (inserted by
/// evani-live, docs/LIVE_API.md 3.5) slows drawing while the page is parked;
/// a waiting capture, a camera override or a readback in flight always draws.
#[cfg(feature = "capture")]
fn paced(world: &World, readbacks_idle: bool) -> bool {
    use evani_core::capture::{CaptureQueue, RenderPace};
    let Some(mut pace) = world.try_res_mut::<RenderPace>() else {
        return true;
    };
    let busy = !readbacks_idle
        || world
            .try_res::<CaptureQueue>()
            .is_some_and(|q| q.has_pending() || q.overriding());
    let now = world.res::<evani_core::time::Time>().now_ms;
    pace.admit(now, busy)
}

impl Renderer {
    /// The browser upscales the canvas (render scale, DPR cap) to its CSS
    /// size: smooth (linear) by default, nearest with `render.pixel_art`.
    fn upscale_filter(&mut self, world: &World, params: &RenderParams) {
        let on = world.res::<evani_core::params::ParamRegistry>().bool(params.pixel_art);
        if self.pixelated == Some(on) {
            return;
        }
        if let Some(c) = &self.canvas {
            let _ = c
                .style()
                .set_property("image-rendering", if on { "pixelated" } else { "auto" });
            self.pixelated = Some(on);
        }
    }

    /// Build the renderer on a freshly started device.
    fn adopt(&mut self, init: Init, world: &mut World) {
        let epoch = self.epoch.load(Ordering::SeqCst);
        let errors = self.errors.clone();
        let oom = self.oom.clone();
        init.device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| {
            if matches!(e, wgpu::Error::OutOfMemory { .. }) {
                oom.store(true, Ordering::SeqCst);
            }
            if let Ok(mut v) = errors.lock()
                && v.len() < MAX_PENDING_ERRORS
            {
                v.push(e.to_string());
            }
        }));
        let (lost, lost_msg, cur) = (self.lost.clone(), self.lost_msg.clone(), self.epoch.clone());
        init.device.set_device_lost_callback(move |reason, msg| {
            if cur.load(Ordering::SeqCst) == epoch {
                if let Ok(mut m) = lost_msg.lock() {
                    *m = format!("{reason:?}: {msg}");
                }
                lost.store(true, Ordering::SeqCst);
            }
        });
        let gpu = frame::Gpu::new(init, world, epoch);
        // Pipelines compile over the next frames: keep adaptive quality from
        // reading that as the scene being too heavy.
        self.driver.settle(world, SETTLE_AFTER_START_MS);
        let ts = gpu.timestamps();
        self.status = GpuStatus::Ready {
            adapter: gpu.adapter_name.clone(),
        };
        {
            let mut st = world.res_mut::<RenderStats>();
            if !ts {
                st.gpu_note = "timestamp-query unsupported";
            }
        }
        world.res_mut::<ErrorLog>().note(format!(
            "webgpu: {} (max texture {}, timestamps {})",
            gpu.adapter_name,
            gpu.max_dim(),
            if ts { "on" } else { "off" }
        ));
        self.gpu = Some(gpu);
    }

    fn drain_errors(&mut self, world: &mut World) {
        let Ok(mut v) = self.errors.lock() else {
            return;
        };
        if v.is_empty() {
            return;
        }
        let mut log = world.res_mut::<ErrorLog>();
        for e in v.drain(..) {
            log.error(format!("gpu: {e}"));
        }
    }

    pub fn visibility(&mut self, world: &mut World, hidden: bool) {
        self.driver.visibility(world, hidden);
    }

    /// Extra overlay status: render size and recoveries.
    pub fn status_extra(&self, out: &mut String) {
        use core::fmt::Write;
        if let Some(g) = &self.gpu {
            let _ = write!(out, " · {}x{}", g.last_size[0], g.last_size[1]);
            let samples = g.msaa_samples();
            if samples > 1 {
                let _ = write!(out, " · msaa {samples}x");
            }
        }
        if self.driver.warming_up() {
            out.push_str(" · tier warm-up");
        }
        if self.recoveries > 0 {
            let _ = write!(out, " · recovered {}x", self.recoveries);
        }
    }
}

/// Count a device loss (or failed recovery) in `DeviceStatus`; auto-revert
/// in live watches it, shipped games just count. The page sees the count as
/// `<html data-evani-gpu-lost="n">` (tests and a page's own banner read it).
fn bump_lost(world: &World) {
    let mut n = 1;
    if let Some(mut d) = world.try_res_mut::<evani_core::capture::DeviceStatus>() {
        d.lost_count = d.lost_count.saturating_add(1);
        n = d.lost_count;
    }
    if let Some(el) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.document_element()) {
        let _ = el.set_attribute("data-evani-gpu-lost", &n.to_string());
    }
}

/// Observe `canvas`'s device-pixel content box, so the observer also fires
/// when only the devicePixelRatio changes; browsers without that box
/// (`observe` throws on the option) fall back to the content box.
#[cfg(feature = "pixel-art")]
fn observe_device_box(obs: &web_sys::ResizeObserver, canvas: &web_sys::HtmlCanvasElement) {
    use js_sys::Reflect;
    use wasm_bindgen::JsValue;
    let opts = js_sys::Object::new();
    let _ = Reflect::set(&opts, &JsValue::from_str("box"), &JsValue::from_str("device-pixel-content-box"));
    let observed = Reflect::get(obs, &JsValue::from_str("observe"))
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
        .is_some_and(|f| f.call2(obs, canvas, &opts).is_ok());
    if !observed {
        obs.observe(canvas);
    }
}

/// A resize entry's `devicePixelContentBoxSize[0]` in whole device pixels
/// and the devicePixelRatio now; `[0, 0]` where the browser has none.
#[cfg(feature = "pixel-art")]
fn device_box(entry: &wasm_bindgen::JsValue) -> ([u32; 2], f32) {
    use js_sys::Reflect;
    use wasm_bindgen::JsValue;
    let dpr = web_sys::window().map_or(1.0, |w| w.device_pixel_ratio() as f32);
    let size = Reflect::get(entry, &JsValue::from_str("devicePixelContentBoxSize"))
        .ok()
        .filter(|a| !a.is_undefined() && !a.is_null())
        .and_then(|a| Reflect::get_u32(&a, 0).ok())
        .filter(|s| !s.is_undefined() && !s.is_null());
    let dim = |s: &JsValue, k: &str| Reflect::get(s, &JsValue::from_str(k)).ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
    match size {
        // Horizontal writing mode: inline is the width, block the height.
        Some(s) => ([dim(&s, "inlineSize").max(0.0) as u32, dim(&s, "blockSize").max(0.0) as u32], dpr),
        None => ([0, 0], dpr),
    }
}

/// `#evani-canvas`, created (full window) when the page has none.
fn find_canvas() -> Option<web_sys::HtmlCanvasElement> {
    let doc = web_sys::window()?.document()?;
    if let Some(el) = doc.get_element_by_id("evani-canvas") {
        return el.dyn_into().ok();
    }
    let el = doc.create_element("canvas").ok()?;
    el.set_id("evani-canvas");
    doc.body()?.append_child(&el).ok()?;
    let canvas: web_sys::HtmlCanvasElement = el.dyn_into().ok()?;
    // The CSSOM, not the `style` attribute: a page under a CSP without
    // 'unsafe-inline' for styles (Evani.app's scene frames) blocks the attribute.
    canvas.style().set_css_text("display:block;width:100vw;height:100vh");
    Some(canvas)
}

async fn init(canvas: web_sys::HtmlCanvasElement, mesh_bytes: u64) -> Result<Init, String> {
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.backends = wgpu::Backends::BROWSER_WEBGPU;
    let instance = wgpu::Instance::new(desc);
    let surface = instance
        .create_surface(wgpu::SurfaceTarget::Canvas(canvas))
        .map_err(|e| format!("surface: {e}"))?;
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
            apply_limit_buckets: false,
        })
        .await
        .map_err(|e| format!("adapter: {e}"))?;
    let (device, queue) = request_device(&adapter, mesh_bytes).await?;
    let timestamps = device.features().contains(wgpu::Features::TIMESTAMP_QUERY);
    let mut adapter_label = adapter.get_info().name;
    if adapter_label.trim().is_empty() {
        adapter_label = browser_adapter_label().await.unwrap_or_default();
    }
    Ok(Init {
        instance,
        surface,
        adapter,
        device,
        queue,
        timestamps,
        adapter_label,
    })
}

/// The device, asking only for what the engine uses ([`crate::DEVICE_LIMITS`],
/// all at the WebGPU defaults every adapter offers, instead of every limit at
/// the adapter's maximum): an adapter below one of them is refused with the
/// limit named (`needs: ...`, the "can't run this game" reason). Optional
/// features (timestamp queries; with `models` or `kit-textures` the block
/// compression families the adapter samples) are asked for when the adapter
/// has them, and dropped if the browser refuses the device with them.
/// The optional dense-mesh path also checks the actual starting library's
/// largest buffer, a per-scene value unknown at compile time.
async fn request_device(adapter: &wgpu::Adapter, mesh_bytes: u64) -> Result<(wgpu::Device, wgpu::Queue), String> {
    let have = adapter.limits();
    let mut limits = wgpu::Limits::default();
    let mut short = Vec::new();
    if mesh_bytes > limits.max_buffer_size {
        if mesh_bytes > have.max_buffer_size {
            short.push(format!("maxBufferSize {mesh_bytes} (this graphics card: {})", have.max_buffer_size));
        } else {
            limits.max_buffer_size = mesh_bytes;
        }
    }
    for ask in crate::DEVICE_LIMITS {
        let Some((offered, field)) = limit_field(&have, &mut limits, ask.name) else { continue };
        *field = ask.need;
        if u64::from(offered) < u64::from(ask.need) {
            short.push(format!("{} {} (this graphics card: {offered})", ask.name, ask.need));
        }
    }
    if !short.is_empty() {
        return Err(format!("needs: {}", short.join(", ")));
    }
    #[cfg_attr(not(any(feature = "models", feature = "kit-textures")), allow(unused_mut))]
    let mut optional = adapter.features() & wgpu::Features::TIMESTAMP_QUERY;
    #[cfg(any(feature = "models", feature = "kit-textures"))]
    {
        optional |= adapter.features()
            & (wgpu::Features::TEXTURE_COMPRESSION_ASTC | wgpu::Features::TEXTURE_COMPRESSION_BC | wgpu::Features::TEXTURE_COMPRESSION_ETC2);
    }
    let desc = |features| wgpu::DeviceDescriptor {
        label: Some("evani"),
        required_features: features,
        required_limits: limits.clone(),
        experimental_features: Default::default(),
        memory_hints: wgpu::MemoryHints::Performance,
        trace: Default::default(),
    };
    match adapter.request_device(&desc(optional)).await {
        Ok(d) => Ok(d),
        Err(first) if !optional.is_empty() => adapter
            .request_device(&desc(wgpu::Features::empty()))
            .await
            .map_err(|e| format!("device: {e} (with optional features: {first})")),
        Err(e) => Err(format!("device: {e}")),
    }
}

/// The adapter's value and the request's field for a limit named as in
/// WebGPU (the names [`crate::DEVICE_LIMITS`] uses).
fn limit_field<'a>(have: &wgpu::Limits, ask: &'a mut wgpu::Limits, name: &str) -> Option<(u32, &'a mut u32)> {
    Some(match name {
        "maxTextureDimension2D" => (have.max_texture_dimension_2d, &mut ask.max_texture_dimension_2d),
        "maxBindGroups" => (have.max_bind_groups, &mut ask.max_bind_groups),
        "maxSampledTexturesPerShaderStage" => (have.max_sampled_textures_per_shader_stage, &mut ask.max_sampled_textures_per_shader_stage),
        "maxSamplersPerShaderStage" => (have.max_samplers_per_shader_stage, &mut ask.max_samplers_per_shader_stage),
        "maxStorageBuffersPerShaderStage" => (have.max_storage_buffers_per_shader_stage, &mut ask.max_storage_buffers_per_shader_stage),
        "maxColorAttachmentBytesPerSample" => (have.max_color_attachment_bytes_per_sample, &mut ask.max_color_attachment_bytes_per_sample),
        "maxInterStageShaderVariables" => (have.max_inter_stage_shader_variables, &mut ask.max_inter_stage_shader_variables),
        "maxVertexAttributes" => (have.max_vertex_attributes, &mut ask.max_vertex_attributes),
        "maxVertexBuffers" => (have.max_vertex_buffers, &mut ask.max_vertex_buffers),
        _ => return None,
    })
}

/// The GPU name from the browser's own `GPUAdapterInfo`. wgpu 30 copies only
/// `description` into the adapter name, and Chrome fills that only with
/// `--enable-webgpu-developer-features`; `vendor` and `architecture` are
/// there by default. Asks `navigator.gpu` for an adapter with the same
/// preference and reads `adapter.info`, or `requestAdapterInfo()` in older
/// browsers. `None` if the browser gives nothing.
async fn browser_adapter_label() -> Option<String> {
    use js_sys::Reflect;
    use wasm_bindgen::JsValue;
    use wasm_bindgen_futures::JsFuture;
    let get = |o: &JsValue, k: &str| {
        Reflect::get(o, &JsValue::from_str(k))
            .ok()
            .filter(|v| !v.is_undefined() && !v.is_null())
    };
    let call = |o: &JsValue, k: &str, arg: Option<&JsValue>| -> Option<js_sys::Promise> {
        let f: js_sys::Function = get(o, k)?.dyn_into().ok()?;
        let r = match arg {
            Some(a) => f.call1(o, a),
            None => f.call0(o),
        };
        r.ok()?.dyn_into().ok()
    };
    let navigator: JsValue = web_sys::window()?.navigator().into();
    let gpu = get(&navigator, "gpu")?;
    let opts = js_sys::Object::new();
    Reflect::set(&opts, &JsValue::from_str("powerPreference"), &JsValue::from_str("high-performance")).ok()?;
    let adapter = JsFuture::from(call(&gpu, "requestAdapter", Some(&opts))?).await.ok()?;
    if adapter.is_null() || adapter.is_undefined() {
        return None;
    }
    let info = match get(&adapter, "info") {
        Some(i) => i,
        None => JsFuture::from(call(&adapter, "requestAdapterInfo", None)?).await.ok()?,
    };
    let field = |k: &str| get(&info, k).and_then(|v| v.as_string()).unwrap_or_default();
    let label = crate::adapter_label(&field("description"), &field("vendor"), &field("architecture"), &field("device"));
    (!label.is_empty()).then_some(label)
}
