//! The start address: the page opens one item by itself when its address
//! names it (docs/EVANI_COMMONS.md "Load in Evani.dev", "From any project").
//!
//! Evani.commons' Load in Evani.dev opens a catalogue material or a library
//! asset in the Evani Library, the viewer's shipped build that Evani.App
//! already keeps on every PC for every project. A ship build has no live
//! module and no test hooks (no `paramSet`), so the item is named in the
//! page's address instead:
//!
//! - `index.html?open=<material id>`: the catalogue row, as a click on it in
//!   the library drawer (`kit.material_view.cat.open`), e.g.
//!   `?open=ground.soil.loam`;
//! - `index.html?asset=<asset key>`: the Library tab with that asset open in
//!   the view, as a click on its row (`lib-open`), e.g. `?asset=rocks-pebbles`.
//!
//! Anything else in the address is ignored; a value that breaks its rule is
//! ignored too (the page then opens as usual). The pages' own first frames
//! choose their scene first, so the item opens [`WAIT_FRAMES`] frames later.
//! `library build` records that a build honours this (`start` in
//! library-contents.json), so Evani.App knows an older library would not.

/// What the address asks the page to open.
#[cfg(any(target_arch = "wasm32", test))]
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Start {
    /// A catalogue material's id (`?open=`).
    pub material: Option<String>,
    /// A library asset's key (`?asset=`).
    pub asset: Option<String>,
}

/// Frames the page waits before it opens the start item.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub const WAIT_FRAMES: u32 = 4;

/// The address keys, as `library build` records them in the stamp.
#[cfg(any(target_arch = "wasm32", test))]
pub const MATERIAL_KEY: &str = "open";
#[cfg(any(target_arch = "wasm32", test))]
pub const ASSET_KEY: &str = "asset";

/// A catalogue material id: 1 to 80 of `a-z 0-9 . _ -`, starting with a
/// letter or digit, no `..` (as `ground.soil.loam`).
#[cfg(any(target_arch = "wasm32", test))]
pub fn material_ok(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty() && b.len() <= 80 && b[0].is_ascii_alphanumeric() && !s.contains("..") && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'.' | b'_' | b'-'))
}

/// A library asset key: Evani.App's ASSET_KEY_RE, `[a-z0-9]`, then up to 78
/// of `a-z 0-9 -` and a last `[a-z0-9]` (as `rocks-pebbles`).
#[cfg(any(target_arch = "wasm32", test))]
pub fn asset_ok(s: &str) -> bool {
    let b = s.as_bytes();
    let edge = |c: &u8| c.is_ascii_lowercase() || c.is_ascii_digit();
    !b.is_empty() && b.len() <= 80 && edge(&b[0]) && edge(&b[b.len() - 1]) && b.iter().all(|c| edge(c) || *c == b'-')
}

/// The start item from an address's query (`?open=...&asset=...`, with or
/// without its `?`). The first valid value of each key wins.
#[cfg(any(target_arch = "wasm32", test))]
pub fn parse(search: &str) -> Start {
    let mut s = Start::default();
    for pair in search.trim_start_matches('?').split('&') {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        if k == MATERIAL_KEY && s.material.is_none() && material_ok(v) {
            s.material = Some(v.to_string());
        } else if k == ASSET_KEY && s.asset.is_none() && asset_ok(v) {
            s.asset = Some(v.to_string());
        }
    }
    s
}

/// The page's own address (`window.location.search`), read once.
#[cfg(target_arch = "wasm32")]
pub fn from_page() -> Start {
    use wasm_bindgen::JsValue;
    let Some(win) = web_sys::window() else { return Start::default() };
    let search = js_sys::Reflect::get(&JsValue::from(win), &JsValue::from_str("location"))
        .ok()
        .and_then(|l| js_sys::Reflect::get(&l, &JsValue::from_str("search")).ok())
        .and_then(|s| s.as_string())
        .unwrap_or_default();
    parse(&search)
}

/// Frames the loading screen stays up after the start item opened, so its
/// first frames are drawn before the screen fades to it.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub const SHOWN_FRAMES: u32 = 30;

/// A countdown to the frame the start item opens on: `tick` gives the item
/// once, [`WAIT_FRAMES`] calls after it was set. While an item waits, the
/// Evani loading screen is held up (the hook below), and let go
/// [`SHOWN_FRAMES`] frames after the item opened.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[derive(Debug, Default)]
pub struct Pending {
    wait: Option<(u32, String)>,
    release_in: Option<u32>,
    /// Hold the loading screen until [`Pending::done`] (the item is on
    /// screen), not a fixed [`SHOWN_FRAMES`] after it was asked for.
    until_done: bool,
    /// Frames since [`Pending::opened`]: the item is open, the screen waits
    /// for the view to draw it (at most [`DRAWN_MAX_FRAMES`]).
    opened_for: Option<u32>,
    #[cfg(target_arch = "wasm32")]
    release: Option<js_sys::Function>,
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
impl Pending {
    pub fn new(item: Option<String>) -> Self {
        let held = item.is_some();
        let _ = held;
        Self {
            wait: item.map(|i| (WAIT_FRAMES, i)),
            release_in: None,
            until_done: false,
            opened_for: None,
            #[cfg(target_arch = "wasm32")]
            release: if held { loader::hold() } else { None },
        }
    }

    /// As [`Pending::new`], but the loading screen stays until
    /// [`Pending::done`] says the item is on screen (or it couldn't open).
    pub fn until_shown(item: Option<String>) -> Self {
        Self { until_done: item.is_some(), ..Self::new(item) }
    }

    /// The item is open: the loading screen goes once the view draws it
    /// ([`view_drawn`]: its preview or its full look), or after
    /// [`DRAWN_MAX_FRAMES`] whatever happens, never on a blank view first.
    pub fn opened(&mut self) {
        if self.until_done && self.opened_for.is_none() {
            self.opened_for = Some(0);
        }
    }

    /// The item is on screen, or it can't open: let the loading screen go
    /// [`SHOWN_FRAMES`] frames from now.
    pub fn done(&mut self) {
        if self.until_done && self.release_in.is_none() {
            self.until_done = false;
            self.release_in = Some(SHOWN_FRAMES);
        }
    }

    pub fn tick(&mut self) -> Option<String> {
        if let Some(f) = self.opened_for {
            if f >= DRAWN_MAX_FRAMES || view_drawn() {
                self.opened_for = None;
                self.done();
            } else {
                self.opened_for = Some(f + 1);
            }
        }
        if let Some(n) = self.release_in {
            #[cfg(target_arch = "wasm32")]
            if n == SHOWN_FRAMES {
                loader::stage("ready");
            }
            if n == 0 {
                self.release_in = None;
                #[cfg(target_arch = "wasm32")]
                loader::release(self.release.take());
            } else {
                self.release_in = Some(n - 1);
            }
        }
        match self.wait.take() {
            Some((0, item)) => {
                if !self.until_done {
                    self.release_in = Some(SHOWN_FRAMES);
                }
                Some(item)
            }
            Some((n, item)) => {
                self.wait = Some((n - 1, item));
                None
            }
            None => None,
        }
    }

    /// The loading screen is still held for the start item.
    #[cfg(test)]
    pub fn holding(&self) -> bool {
        self.wait.is_some() || self.release_in.is_some() || self.until_done
    }
}

/// Frames a start item must stay shown before it counts as opened.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub const SETTLE_FRAMES: u32 = 20;
/// Frames between two asks while the item isn't shown.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub const ASK_EVERY: u32 = 10;
/// Frames the page keeps asking (about 20 s at 60 fps).
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub const TRIES_FRAMES: u32 = 1200;

/// What [`Watch::step`] asks the page to do this frame.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Nothing this frame.
    Wait,
    /// Ask for the item (again).
    Ask,
    /// It has been on screen for [`SETTLE_FRAMES`] frames: done.
    Opened,
    /// It never stayed on screen in [`TRIES_FRAMES`] frames: done.
    GaveUp,
}

/// Watching the start item until it is really on screen. Seeing it open once
/// is not enough (2026-11-18: Soil, dark loam opened, then the studio,
/// leaving its first screen, closed it again a frame later, and the page had
/// already stopped asking): it must stay shown for [`SETTLE_FRAMES`] frames,
/// and each time it is not shown the page asks again.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Watch {
    pub id: String,
    frame: u32,
    seen: u32,
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
impl Watch {
    pub fn new(id: String) -> Self {
        Self { id, frame: 0, seen: 0 }
    }

    /// One frame; `shown`: the item is what the view shows now.
    pub fn step(&mut self, shown: bool) -> Step {
        let f = self.frame;
        self.frame += 1;
        if shown {
            self.seen += 1;
            return if self.seen >= SETTLE_FRAMES { Step::Opened } else { Step::Wait };
        }
        self.seen = 0;
        if f >= TRIES_FRAMES {
            Step::GaveUp
        } else if f.is_multiple_of(ASK_EVERY) {
            Step::Ask
        } else {
            Step::Wait
        }
    }
}

/// Frames the loading screen waits, once the item is open, for the view to
/// draw it (about 20 s: past that the shaders are still compiling, and the
/// page's own "Preparing materials" note says so).
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub const DRAWN_MAX_FRAMES: u32 = 1200;

/// The view draws its item: the render engine's pipeline queue says a
/// stand-in preview draws (`<html data-evani-stand-in>`) or nothing is left
/// to prepare (`data-evani-preparing="0"`). Natively (tests): always.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub fn view_drawn() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let Some(el) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.document_element()) else { return true };
        el.has_attribute("data-evani-stand-in") || el.get_attribute("data-evani-preparing").as_deref() == Some("0")
    }
    #[cfg(not(target_arch = "wasm32"))]
    true
}

/// The plain line a page shows when its start item isn't in this library
/// (an unknown id, or a row this version can't open yet).
#[cfg(any(target_arch = "wasm32", test))]
pub fn missing_line(name: Option<&str>, id: &str) -> String {
    match name {
        Some(n) => format!("{n} can't be opened in this version of the Evani library yet."),
        None => format!("\u{201c}{id}\u{201d} isn't in this version of the Evani library."),
    }
}

/// The plain line when a start item the library has never stayed on screen.
#[cfg(any(target_arch = "wasm32", test))]
pub fn stuck_line(name: &str) -> String {
    format!("{name} didn't open this time. Pick it in the Library list to open it.")
}

/// Set `window.<key> = id` (the start address's outcome, read by Evani.App
/// and the load tests).
#[cfg(target_arch = "wasm32")]
pub fn mark(key: &str, id: &str) {
    use wasm_bindgen::JsValue;
    if let Some(win) = web_sys::window() {
        let _ = js_sys::Reflect::set(&JsValue::from(win), &JsValue::from_str(key), &JsValue::from_str(id));
    }
}

/// The start address names something this library can't open (or that never
/// stayed on screen): one plain line on the page (start.rs `missing_line`,
/// `stuck_line`) and `window.__evaniStartMissing`.
#[cfg(target_arch = "wasm32")]
pub fn show_line(id: &str, line: &str) {
    mark("__evaniStartMissing", id);
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else { return };
    let (Ok(el), Some(body)) = (doc.create_element("div"), doc.body()) else { return };
    el.set_id("mv-start-missing");
    let _ = el.set_attribute("role", "status");
    let _ = el.set_attribute(
        "style",
        "position:fixed;left:50%;top:16px;transform:translateX(-50%);z-index:30;max-width:min(90vw,560px);padding:10px 16px;border-radius:10px;background:#fff8e6;color:#3a2a1c;border:1px solid #e0c88a;font:15px/1.4 system-ui,sans-serif;box-shadow:0 2px 10px #0002",
    );
    el.set_text_content(Some(line));
    let _ = body.append_child(&el);
}

/// STANDARD-LOADER HOOK (load-anywhere, 2026-11-18). The Evani loading screen
/// (`evani-loader.js`, the Evani logo drop-in and progress bar every game
/// carries; the shared engine piece is the standard-loader job's) is held up
/// while the page opens the start item, so Load in Evani.dev goes logo, then
/// loading, then the item, with no bare frame in between. It uses only the
/// loader's v1 calls (`EvaniLoader.hold()` returns a release function) and,
/// when the shared loader offers it, `EvaniLoader.stage(name)` for the load's
/// stage ("ready" once the item opened). A page without the loader: nothing.
#[cfg(target_arch = "wasm32")]
mod loader {
    use wasm_bindgen::{JsCast, JsValue};

    fn api() -> Option<JsValue> {
        let win = web_sys::window()?;
        let l = js_sys::Reflect::get(&JsValue::from(win), &JsValue::from_str("EvaniLoader")).ok()?;
        (l.is_object()).then_some(l)
    }

    fn call(name: &str, arg: Option<&str>) -> Option<JsValue> {
        let l = api()?;
        let f = js_sys::Reflect::get(&l, &JsValue::from_str(name)).ok()?.dyn_into::<js_sys::Function>().ok()?;
        match arg {
            Some(a) => f.call1(&l, &JsValue::from_str(a)).ok(),
            None => f.call0(&l).ok(),
        }
    }

    pub fn hold() -> Option<js_sys::Function> {
        call("hold", None)?.dyn_into::<js_sys::Function>().ok()
    }

    pub fn release(f: Option<js_sys::Function>) {
        if let Some(f) = f {
            let _ = f.call0(&JsValue::NULL);
        }
    }

    pub fn stage(name: &str) {
        let _ = call("stage", Some(name));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_material_and_an_asset() {
        assert_eq!(parse("?open=ground.soil.loam"), Start { material: Some("ground.soil.loam".into()), asset: None });
        assert_eq!(parse("asset=rocks-pebbles"), Start { material: None, asset: Some("rocks-pebbles".into()) });
        assert_eq!(parse("?x=1&asset=buildings-shops&open=metal.copper.polished"), Start { material: Some("metal.copper.polished".into()), asset: Some("buildings-shops".into()) });
        assert_eq!(parse(""), Start::default());
        assert_eq!(parse("?"), Start::default());
    }

    #[test]
    fn refuses_what_breaks_the_rules() {
        for bad in ["", "..", "a..b", ".x", "Ground.soil", "a b", "a%20b", "a/b", "<x>", "x\"", &"a".repeat(81)] {
            assert!(!material_ok(bad), "{bad}");
            assert_eq!(parse(&format!("?open={bad}")).material, None, "{bad}");
        }
        for bad in ["", "-x", "x-", "Rocks", "rocks_pebbles", "rocks.pebbles", "a/b", "a%2Fb", &"a".repeat(81)] {
            assert!(!asset_ok(bad), "{bad}");
            assert_eq!(parse(&format!("?asset={bad}")).asset, None, "{bad}");
        }
        assert!(asset_ok("x") && asset_ok("terrain-rolling-hills") && material_ok("ground.snow.fresh") && material_ok("a_b-c.9"));
    }

    #[test]
    fn the_first_valid_value_wins() {
        assert_eq!(parse("?open=Bad&open=ground.soil.loam&open=metal.x").material.as_deref(), Some("ground.soil.loam"));
        assert_eq!(parse("?asset=a&asset=b").asset.as_deref(), Some("a"));
    }

    #[test]
    fn opens_once_after_the_wait() {
        let mut p = Pending::new(Some("ground.soil.loam".into()));
        for _ in 0..WAIT_FRAMES {
            assert_eq!(p.tick(), None);
        }
        assert!(p.holding(), "the loading screen is held while the item waits");
        assert_eq!(p.tick().as_deref(), Some("ground.soil.loam"));
        // Held a little longer, so the item's first frames are drawn before it fades.
        for _ in 0..=SHOWN_FRAMES {
            assert!(p.holding());
            assert_eq!(p.tick(), None);
        }
        assert!(!p.holding(), "then let go");
        let mut none = Pending::new(None);
        assert!(!none.holding());
        assert_eq!(none.tick(), None);
    }

    /// Load in Evani.dev's material: the loading screen stays until the item
    /// is really on screen, then goes [`SHOWN_FRAMES`] later.
    #[test]
    fn the_loading_screen_waits_for_the_item() {
        let mut p = Pending::until_shown(Some("ground.soil.loam".into()));
        for _ in 0..WAIT_FRAMES {
            assert_eq!(p.tick(), None);
        }
        assert_eq!(p.tick().as_deref(), Some("ground.soil.loam"));
        for _ in 0..(SHOWN_FRAMES * 4) {
            assert_eq!(p.tick(), None);
            assert!(p.holding(), "held while the item isn't shown yet");
        }
        p.opened();
        for _ in 0..=SHOWN_FRAMES {
            assert!(p.holding(), "held until the view drew it, then a little longer");
            p.tick();
        }
        assert!(!p.holding());
        assert!(stuck_line("Soil, dark loam").starts_with("Soil, dark loam didn't open"));
    }

    /// Seen open once and closed again (the studio leaving its first
    /// screen) is not opened: the page asks again, and only an item that
    /// stays shown counts.
    #[test]
    fn an_item_closed_again_is_asked_again() {
        let mut w = Watch::new("ground.soil.loam".into());
        assert_eq!(w.step(false), Step::Ask, "the first frame asks");
        assert_eq!(w.step(true), Step::Wait, "open for one frame");
        assert_eq!(w.step(false), Step::Wait, "closed again");
        let mut asked = false;
        for _ in 0..ASK_EVERY {
            asked |= w.step(false) == Step::Ask;
        }
        assert!(asked, "asked again while it isn't shown");
        for _ in 1..SETTLE_FRAMES {
            assert_eq!(w.step(true), Step::Wait);
        }
        assert_eq!(w.step(true), Step::Opened);
        // Never shown: gives up after the tries, never hangs.
        let mut never = Watch::new("x".into());
        let mut end = None;
        for f in 0..=TRIES_FRAMES {
            if never.step(false) == Step::GaveUp {
                end = Some(f);
                break;
            }
        }
        assert_eq!(end, Some(TRIES_FRAMES));
        assert!(missing_line(None, "ground.soil.nope").contains("isn't in this version of the Evani library"));
        assert!(missing_line(Some("Deer coat"), "deer.coat.brown").starts_with("Deer coat can't be opened"));
    }

    /// `library build` records these keys in the stamp (its `START`).
    #[test]
    fn the_library_stamp_names_these_keys() {
        let lib = include_str!("../../../tools/xtask/src/library.rs");
        let want = format!("pub const START: [(&str, &str); 2] = [(\"material\", \"{MATERIAL_KEY}\"), (\"asset\", \"{ASSET_KEY}\")];");
        assert!(lib.contains(&want), "{want}");
    }

    /// Every catalogue row's id passes the material rule, so any material
    /// the tab can load can be named in the address.
    #[test]
    fn every_catalogue_id_fits_the_address() {
        let mats: serde_json::Value = serde_json::from_str(include_str!("../../../catalog/materials/materials.json")).unwrap();
        let rows = mats["rows"].as_array().unwrap();
        assert!(rows.len() > 100);
        for r in rows {
            let id = r["id"].as_str().unwrap();
            assert!(material_ok(id), "{id}");
        }
        assert!(rows.iter().any(|r| r["id"] == "ground.soil.loam"));
    }
}
