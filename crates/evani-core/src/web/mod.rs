//! Browser glue (wasm32 only): the requestAnimationFrame runner, DOM input,
//! Gamepad API polling, Web Audio, localStorage, fetch, the overlay element,
//! the panic hook and the full-screen message.
//!
//! Rule: no `unwrap`/`expect` on browser calls. Failures are logged to the
//! overlay ([`crate::overlay::ErrorLog`]) or the console and the game keeps
//! running with the feature missing.

mod audio;
mod runner; #[cfg(feature = "pointer-lock")] mod pointer_lock;
#[cfg(feature = "touch")]
mod touch;

use core::future::Future;
use core::pin::Pin;
use std::sync::Once;

use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

use crate::assets::AssetSource;
use crate::save::{KeyValueStore, SaveError};

pub use audio::{AudioUnlocker, WebAudio};
pub use runner::run;

/// Id of the overlay `<pre>` element (created if the page has none).
pub const OVERLAY_ID: &str = "evani-overlay";
/// Id of the full-screen message element.
pub const MESSAGE_ID: &str = "evani-message";

thread_local! {
    static PERF: Option<web_sys::Performance> =
        web_sys::window().and_then(|w| w.performance());
}

/// `performance.now()` in ms (0 if unavailable).
pub fn performance_now() -> f64 {
    PERF.with(|p| p.as_ref().map_or(0.0, web_sys::Performance::now))
}

/// Log to the browser console.
pub fn console_log(error: bool, msg: &str) {
    let v = JsValue::from_str(msg);
    if error {
        web_sys::console::error_1(&v);
    } else {
        web_sys::console::log_1(&v);
    }
}

/// Short text for a JS error value.
pub fn js_err(e: JsValue) -> String {
    e.as_string()
        .or_else(|| {
            e.dyn_ref::<js_sys::Error>()
                .map(|e| String::from(e.message()))
        })
        .unwrap_or_else(|| format!("{e:?}"))
}

static PANIC_HOOK: Once = Once::new();

/// Install the panic hook: console message with stack (console_error_panic_hook)
/// plus the reason screen ("The game stopped", [`crate::stop`]) with the panic
/// text as its details line, so a crash is never a frozen frame. Idempotent.
pub fn init() {
    PANIC_HOOK.call_once(|| {
        std::panic::set_hook(Box::new(|info| {
            console_error_panic_hook::hook(info); #[cfg(feature = "pointer-lock")] pointer_lock::exit_now(); // a crashed page must never keep the mouse captured
            if let Some(el) = overlay_element() {
                let msg = format!("Evani.Dev stopped: {info}");
                el.set_text_content(Some(&msg));
                set_style(&el, &overlay_style(true, true));
            }
            show_stop(&crate::stop::Why::Crashed.stop(info.to_string()));
        }));
    });
}

/// Set an element's inline style through the CSSOM (`style.cssText`), not its
/// `style` attribute: a page under a content security policy without
/// 'unsafe-inline' for styles (a sandboxed scene frame on Evani.app,
/// 2026-12-08) blocks the attribute and keeps the CSSOM, so the canvas, the
/// overlay, the reason screen and the touch controls keep their places there.
pub(crate) fn set_style(el: &web_sys::Element, css: &str) {
    use wasm_bindgen::JsCast;
    match el.dyn_ref::<web_sys::HtmlElement>() {
        Some(h) => h.style().set_css_text(css),
        None => {
            let _ = el.set_attribute("style", css);
        }
    }
}

pub(crate) fn overlay_style(visible: bool, error: bool) -> String {
    format!(
        "position:fixed;left:0;top:0;margin:0;padding:6px 8px;z-index:1000;\
         font:12px/1.35 ui-monospace,Consolas,monospace;white-space:pre;\
         pointer-events:none;border-bottom-right-radius:6px;\
         background:rgba(0,0,0,0.6);color:{};display:{}",
        if error { "#ff8080" } else { "#d8f0e8" },
        if visible { "block" } else { "none" }
    )
}

/// The overlay `<pre>`, created on first use.
pub(crate) fn overlay_element() -> Option<web_sys::Element> {
    let doc = web_sys::window()?.document()?;
    if let Some(el) = doc.get_element_by_id(OVERLAY_ID) {
        return Some(el);
    }
    let el = doc.create_element("pre").ok()?;
    el.set_id(OVERLAY_ID);
    set_style(&el, &overlay_style(true, false));
    doc.body()?.append_child(&el).ok()?;
    Some(el)
}

/// Show a full-screen message (title and body) instead of a blank page:
/// the reason screen of [`show_stop`], with a Try again button.
pub fn show_message(title: &str, body: &str) {
    let title: &'static str = match title {
        crate::stop::NO_WEBGPU_TITLE => crate::stop::NO_WEBGPU_TITLE,
        crate::stop::INSECURE_TITLE => crate::stop::INSECURE_TITLE,
        _ => "The game can’t start",
    };
    show_stop(&crate::stop::Stop { code: "message", title, reason: body.to_string(), details: String::new(), retry: true });
}

thread_local! {
    static STOPPED: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// Has a reason screen gone up on this page?
pub fn stopped() -> bool {
    STOPPED.with(core::cell::Cell::get)
}

/// The reason screen ([`crate::stop`]): the page's `window.EvaniFail` (the
/// standard loader's screen, or the start-up script's) when there is one,
/// else the engine's own in the same look (cream, ink, a pink Try again
/// that reloads the page). The first one shown stays. Also sets
/// `window.__engine.error`, `<html data-evani-fail="code">` and logs to
/// the console.
pub fn show_stop(stop: &crate::stop::Stop) {
    if STOPPED.with(|s| s.replace(true)) {
        console_log(true, &format!("evani: also: {}: {}", stop.title, stop.details));
        return;
    }
    set_engine_status(false, Some(stop.title));
    console_log(true, &format!("evani: {}: {} ({})", stop.title, stop.reason, stop.details));
    let Some(window) = web_sys::window() else { return };
    let Some(doc) = window.document() else { return };
    if let Some(root) = doc.document_element() {
        let _ = root.set_attribute("data-evani-fail", stop.code);
    }
    // The page's own screen.
    if let Ok(f) = js_sys::Reflect::get(&window, &JsValue::from_str("EvaniFail"))
        && let Ok(f) = f.dyn_into::<js_sys::Function>()
    {
        let o = js_sys::Object::new();
        for (k, v) in [("code", stop.code), ("title", stop.title), ("reason", stop.reason.as_str()), ("details", stop.details.as_str())] {
            let _ = js_sys::Reflect::set(&o, &JsValue::from_str(k), &JsValue::from_str(v));
        }
        let _ = js_sys::Reflect::set(&o, &JsValue::from_str("retry"), &JsValue::from_bool(stop.retry));
        if f.call1(&window, &o).is_ok() && doc.get_element_by_id(MESSAGE_ID).is_some() {
            return;
        }
    }
    own_stop_screen(&doc, stop);
}

/// The engine's own reason screen (a page without the standard loader).
fn own_stop_screen(doc: &web_sys::Document, stop: &crate::stop::Stop) {
    let Ok(el) = doc.create_element("div") else { return };
    el.set_id(MESSAGE_ID);
    let _ = el.set_attribute("role", "alert");
    set_style(
        &el,
        "position:fixed;inset:0;z-index:2147483647;display:flex;flex-direction:column;\
         align-items:center;justify-content:center;gap:14px;padding:24px;box-sizing:border-box;\
         overflow:auto;text-align:center;background:#fff4d6;color:#111;\
         font:600 clamp(15px,1.6vw,18px)/1.45 \"Segoe UI\",system-ui,-apple-system,Roboto,sans-serif",
    );
    let add = |tag: &str, text: &str, style: &str| -> Option<web_sys::Element> {
        let e = doc.create_element(tag).ok()?;
        e.set_text_content(Some(text));
        set_style(&e, style);
        el.append_child(&e).ok()?;
        Some(e)
    };
    add("h1", stop.title, "margin:0;max-width:20em;font:clamp(24px,4vw,40px)/1.1 \"Arial Black\",\"Segoe UI Black\",Impact,sans-serif;overflow-wrap:anywhere");
    add("p", &stop.reason, "margin:0;max-width:34em");
    if !stop.details.is_empty() {
        add("p", &stop.details, "margin:0;max-width:44em;font:500 13px/1.4 ui-monospace,Consolas,monospace;color:#4a4a4a;overflow-wrap:anywhere");
    }
    if stop.retry
        && let Some(b) = add(
            "button",
            "Try again",
            "margin-top:6px;padding:10px 28px;border:3px solid #111;border-radius:999px;background:#ff4fa3;\
             color:#111;font:800 18px/1.2 \"Segoe UI\",system-ui,sans-serif;cursor:pointer;box-shadow:4px 4px 0 #111",
        )
    {
        let _ = b.set_attribute("type", "button");
        let reload = wasm_bindgen::closure::Closure::once_into_js(|| {
            if let Some(w) = web_sys::window() {
                let _ = w.location().reload();
            }
        });
        let _ = b.add_event_listener_with_callback("click", reload.unchecked_ref());
    }
    let parent: Option<web_sys::Node> = doc.body().map(Into::into).or_else(|| doc.document_element().map(Into::into));
    if let Some(p) = parent {
        let _ = p.append_child(&el);
    }
}

/// Set `window.__engine = { started, error }` for Evani.App's build checker
/// (docs/LIVE_API.md section 7). `error` replaces any previous error only
/// when `Some`.
pub fn set_engine_status(started: bool, error: Option<&str>) { #[cfg(feature = "pointer-lock")] if error.is_some() { pointer_lock::exit_now(); } // a fatal error never leaves the mouse captured
    let Some(window) = web_sys::window() else { return };
    let key = JsValue::from_str("__engine");
    let obj = match js_sys::Reflect::get(&window, &key) {
        Ok(v) if v.is_object() => v,
        _ => {
            let o: JsValue = js_sys::Object::new().into();
            let _ = js_sys::Reflect::set(&o, &JsValue::from_str("error"), &JsValue::NULL);
            let _ = js_sys::Reflect::set(&window, &key, &o);
            o
        }
    };
    let _ = js_sys::Reflect::set(&obj, &JsValue::from_str("started"), &JsValue::from_bool(started));
    if let Some(e) = error {
        let _ = js_sys::Reflect::set(&obj, &JsValue::from_str("error"), &JsValue::from_str(e));
    }
}

/// True if `navigator.gpu` exists (WebGPU exposed by the browser).
pub fn webgpu_exposed() -> bool {
    web_sys::window()
        .map(|w| w.navigator())
        .and_then(|n| js_sys::Reflect::get(&n, &JsValue::from_str("gpu")).ok())
        .is_some_and(|g| !g.is_undefined() && !g.is_null())
}

// ---- localStorage ------------------------------------------------------------------

/// `localStorage` as a [`KeyValueStore`].
pub struct LocalStore {
    storage: web_sys::Storage,
}

impl LocalStore {
    /// `None` if storage is blocked (private mode, sandboxed iframe).
    pub fn open() -> Option<Self> {
        let storage = web_sys::window()?.local_storage().ok()??;
        Some(Self { storage })
    }
}

impl KeyValueStore for LocalStore {
    fn get(&self, key: &str) -> Result<Option<String>, SaveError> {
        self.storage
            .get_item(key)
            .map_err(|e| SaveError::Unavailable(js_err(e)))
    }
    fn set(&mut self, key: &str, value: &str) -> Result<(), SaveError> {
        self.storage
            .set_item(key, value)
            .map_err(|e| SaveError::Unavailable(js_err(e)))
    }
    fn remove(&mut self, key: &str) -> Result<(), SaveError> {
        self.storage
            .remove_item(key)
            .map_err(|e| SaveError::Unavailable(js_err(e)))
    }
}

/// The store for a page whose `localStorage` is blocked: evani.app runs
/// every game in a sandboxed frame without `allow-same-origin`, where every
/// browser storage (localStorage, sessionStorage, cookies, IndexedDB,
/// Cache Storage) throws. Settings (the quality tier among them) are kept:
/// - in `window.name` (`evani-store:{json}`), which outlives a reload of the
///   same frame (Try again, a crash, the player pressing reload);
/// - read at start from the frame address's hash, `#evani-store=<json>`
///   (URL-encoded; next to `mode=free`, joined by `&`), which the host page
///   writes from its own storage;
/// - and every change is posted to the parent frame as
///   `{ evaniStore: { key, value, all } }` (`value` null: removed) so the
///   host page can keep it for the next visit.
///
/// What the host page does is written up in README "When a game cannot
/// run". Without such a host it is a per-session store, never
/// an error.
#[derive(Debug, Default)]
pub struct FrameStore {
    map: serde_json::Map<String, serde_json::Value>,
}

/// `window.name` prefix of a [`FrameStore`]'s copy.
pub const FRAME_STORE_NAME: &str = "evani-store:";
/// Hash key the host page hands the saved settings in.
pub const FRAME_STORE_HASH: &str = "evani-store";

impl FrameStore {
    /// Read what this frame kept and what the host handed in (`window.name`
    /// wins: it is this visit's latest).
    pub fn open() -> Self {
        let mut map = serde_json::Map::new();
        let window = web_sys::window();
        if let Some(hash) = window.as_ref().and_then(|w| w.location().hash().ok()) {
            map.extend(frame_store_from_hash(&hash));
        }
        if let Some(name) = window.as_ref().and_then(|w| w.name().ok())
            && let Some(json) = name.strip_prefix(FRAME_STORE_NAME)
            && let Ok(serde_json::Value::Object(m)) = serde_json::from_str(json)
        {
            map.extend(m);
        }
        let s = Self { map };
        // What the host handed in is kept in this frame too, so a reload of the frame alone keeps it.
        if let Some(w) = window
            && !s.map.is_empty()
        {
            let _ = w.set_name(&format!("{FRAME_STORE_NAME}{}", serde_json::Value::Object(s.map.clone())));
        }
        s
    }

    fn keep(&self, key: &str, value: Option<&str>) {
        let Some(window) = web_sys::window() else { return };
        let all = serde_json::Value::Object(self.map.clone()).to_string();
        let _ = window.set_name(&format!("{FRAME_STORE_NAME}{all}"));
        // Tell the host page (when there is one) so it can keep it for the next visit.
        if let Ok(Some(parent)) = window.parent()
            && !js_sys::Object::is(&parent, &window)
        {
            let msg = js_sys::Object::new();
            let inner = js_sys::Object::new();
            let _ = js_sys::Reflect::set(&inner, &JsValue::from_str("key"), &JsValue::from_str(key));
            let _ = js_sys::Reflect::set(&inner, &JsValue::from_str("value"), &value.map_or(JsValue::NULL, JsValue::from_str));
            let _ = js_sys::Reflect::set(&inner, &JsValue::from_str("all"), &JsValue::from_str(&all));
            let _ = js_sys::Reflect::set(&msg, &JsValue::from_str("evaniStore"), &inner);
            let _ = parent.post_message(&msg, "*");
        }
    }
}

/// The settings a host page handed in through the frame address's hash
/// (`#mode=free&evani-store=%7B...%7D`). Pure.
pub fn frame_store_from_hash(hash: &str) -> serde_json::Map<String, serde_json::Value> {
    let h = hash.trim_start_matches('#');
    for part in h.split('&') {
        if let Some(v) = part.strip_prefix(FRAME_STORE_HASH).and_then(|r| r.strip_prefix('='))
            && let Ok(text) = js_sys::decode_uri_component(v)
            && let Ok(serde_json::Value::Object(m)) = serde_json::from_str(&String::from(text))
        {
            return m.into_iter().filter(|(_, v)| v.is_string()).collect();
        }
    }
    serde_json::Map::new()
}

impl KeyValueStore for FrameStore {
    fn get(&self, key: &str) -> Result<Option<String>, SaveError> {
        Ok(self.map.get(key).and_then(|v| v.as_str()).map(str::to_string))
    }
    fn set(&mut self, key: &str, value: &str) -> Result<(), SaveError> {
        self.map.insert(key.to_string(), serde_json::Value::String(value.to_string()));
        self.keep(key, Some(value));
        Ok(())
    }
    fn remove(&mut self, key: &str) -> Result<(), SaveError> {
        self.map.remove(key);
        self.keep(key, None);
        Ok(())
    }
}

// ---- fetch -------------------------------------------------------------------------

/// `fetch()` as an [`AssetSource`].
#[derive(Debug, Clone, Copy, Default)]
pub struct FetchSource;

impl AssetSource for FetchSource {
    fn fetch(&self, url: &str) -> Pin<Box<dyn Future<Output = Result<Vec<u8>, String>>>> {
        let url = url.to_string();
        Box::pin(async move {
            let window = web_sys::window().ok_or("no window")?;
            let resp = JsFuture::from(window.fetch_with_str(&url))
                .await
                .map_err(js_err)?;
            let resp: web_sys::Response = resp.dyn_into().map_err(js_err)?;
            if !resp.ok() {
                return Err(format!("{url}: HTTP {}", resp.status()));
            }
            let buf = JsFuture::from(resp.array_buffer().map_err(js_err)?)
                .await
                .map_err(js_err)?;
            Ok(js_sys::Uint8Array::new(&buf).to_vec())
        })
    }
}

/// Bytes downloaded by this page so far (document plus every resource),
/// from Resource Timing. Uses `encodedBodySize` so cached loads still count
/// what the build weighs.
pub fn downloaded_bytes() -> Option<u64> {
    let perf = web_sys::window()?.performance()?;
    let mut total = 0f64;
    for kind in ["navigation", "resource"] {
        let entries = perf.get_entries_by_type(kind);
        for e in entries.iter() {
            if let Some(r) = e.dyn_ref::<web_sys::PerformanceResourceTiming>() {
                total += r.encoded_body_size().max(r.transfer_size());
            }
        }
    }
    Some(total as u64)
}
