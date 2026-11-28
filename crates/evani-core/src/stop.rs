//! Why a game cannot run, in words a player understands (README "When a game cannot run").
//!
//! Every way a game can fail to start or stop running (its download breaks
//! or stalls, the browser has no WebGPU or no graphics card, the device is
//! refused, lost or out of memory, the game crashes) ends on one reason
//! screen: a plain title, a plain reason, a small details line for whoever
//! helps the player, and a Try again button. Never a blank or frozen page.
//! [`show`] puts it up: the standard loader's screen (`window.EvaniFail`,
//! tools/evani-guide/loader/evani-loader.js) when the page has it, else the
//! engine's own in the same look. The start-up script
//! (tools/evani-guide/loader/evani-start.js) says the same words before the
//! wasm exists; a test keeps the two in step. Pure text here, so the
//! reasons are tested natively.

/// Which browser the player has, for the WebGPU advice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Browser {
    Safari,
    Firefox,
    Other,
}

impl Browser {
    /// From `navigator.userAgent` (Safari: "Safari/" with "Version/" and no
    /// Chromium name; every iOS browser is Safari underneath).
    pub fn from_user_agent(ua: &str) -> Self {
        let chromium = ["Chrome/", "Chromium/", "Edg/", "OPR/", "CriOS/", "EdgiOS/", "FxiOS/"].iter().any(|n| ua.contains(n));
        if ua.contains("Firefox/") {
            Browser::Firefox
        } else if !chromium && ua.contains("Safari/") && (ua.contains("Version/") || ua.contains("iPhone") || ua.contains("iPad")) {
            Browser::Safari
        } else {
            Browser::Other
        }
    }
}

/// How a download went wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Download {
    /// The connection broke part-way.
    Dropped,
    /// No bytes for the stall limit.
    Stalled,
    /// The server answered with this status.
    Http(u16),
    /// The bytes arrived but are not what they should be.
    Damaged,
}

impl Download {
    /// From a fetch error's text (the stream shim's and the start-up
    /// script's own words).
    pub fn from_error(e: &str) -> Self {
        let l = e.to_ascii_lowercase();
        if l.contains("stalled") || l.contains("stopped responding") || l.contains("timed out") {
            return Download::Stalled;
        }
        if l.contains("hash mismatch") || l.contains("damaged") {
            return Download::Damaged;
        }
        if let Some(at) = l.find("http ") {
            let code: String = l[at + 5..].chars().take_while(char::is_ascii_digit).collect();
            if let Ok(c) = code.parse() {
                return Download::Http(c);
            }
        }
        Download::Dropped
    }
}

/// Why the game cannot run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// No `navigator.gpu`.
    NoWebgpu(Browser),
    /// Not https (browsers hide WebGPU there).
    InsecurePage,
    /// `requestAdapter` gave nothing.
    NoAdapter,
    /// `requestDevice` was refused, or the card lacks what the game needs.
    DeviceRefused,
    /// The device was lost again after the one recovery.
    DeviceLost,
    /// Graphics memory ran out at the lowest quality.
    GpuOutOfMemory,
    /// A panic or trap inside the game.
    Crashed,
    /// The game's own memory ran out.
    OutOfMemory,
    /// A file the game needs to start (its boot group) did not arrive.
    Download(Download),
}

/// One reason screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stop {
    /// Short code for tests and support (`<html data-evani-fail="...">`).
    pub code: &'static str,
    pub title: &'static str,
    pub reason: String,
    /// Technical detail in one line (may be empty).
    pub details: String,
    /// Offer Try again (reload).
    pub retry: bool,
}

/// The download reasons, the same words as the start-up script's.
pub const DROPPED: &str = "The connection dropped while the game was downloading. Check your connection, then try again.";
pub const STALLED: &str = "The download stopped responding. Your connection may be slow or busy: try again in a moment.";
pub const DAMAGED: &str = "The game’s files arrived damaged. Try again.";
pub const LOAD_TITLE: &str = "Couldn’t load the game";
pub const CRASH_TITLE: &str = "The game stopped";
pub const CRASHED: &str = "Something went wrong inside the game and it had to stop. Try again; if it keeps happening, tell the game’s maker.";
pub const MEMORY_TITLE: &str = "Out of memory";
pub const OUT_OF_MEMORY: &str = "This device ran out of memory for the game. Close other tabs and apps, then try again.";
pub const NO_WEBGPU_TITLE: &str = "This game needs WebGPU";
pub const INSECURE_TITLE: &str = "This page needs a secure address";

impl Why {
    /// Every kind, for checks that walk them all.
    pub const ALL: [Why; 13] = [
        Why::NoWebgpu(Browser::Safari),
        Why::NoWebgpu(Browser::Firefox),
        Why::NoWebgpu(Browser::Other),
        Why::InsecurePage,
        Why::NoAdapter,
        Why::DeviceRefused,
        Why::DeviceLost,
        Why::GpuOutOfMemory,
        Why::Crashed,
        Why::OutOfMemory,
        Why::Download(Download::Dropped),
        Why::Download(Download::Stalled),
        Why::Download(Download::Http(404)),
    ];

    /// Short code (`data-evani-fail`).
    pub fn code(self) -> &'static str {
        match self {
            Why::NoWebgpu(_) => "no-webgpu",
            Why::InsecurePage => "insecure",
            Why::NoAdapter => "no-adapter",
            Why::DeviceRefused => "device-refused",
            Why::DeviceLost => "device-lost",
            Why::GpuOutOfMemory => "gpu-memory",
            Why::Crashed => "crash",
            Why::OutOfMemory => "memory",
            Why::Download(Download::Dropped) => "dropped",
            Why::Download(Download::Stalled) => "stalled",
            Why::Download(Download::Http(_)) => "http",
            Why::Download(Download::Damaged) => "damaged",
        }
    }

    /// The screen for this reason, with a details line.
    pub fn stop(self, details: impl Into<String>) -> Stop {
        let (title, reason): (&'static str, String) = match self {
            Why::NoWebgpu(Browser::Safari) => (
                NO_WEBGPU_TITLE,
                "Safari has WebGPU, the graphics system this game draws with, only on macOS 26 (Tahoe), iOS 26 and iPadOS 26 or newer. Update your Mac, iPhone or iPad, or open the game in Chrome or Edge.".into(),
            ),
            Why::NoWebgpu(Browser::Firefox) => (
                NO_WEBGPU_TITLE,
                "This Firefox doesn’t offer WebGPU, the graphics system this game draws with. Open the game in Chrome or Edge (version 113 or newer), or in Safari on macOS 26 or newer.".into(),
            ),
            Why::NoWebgpu(Browser::Other) => (
                NO_WEBGPU_TITLE,
                "Your browser doesn’t offer WebGPU, the graphics system this game draws with. Use Chrome or Edge (version 113 or newer), or Safari on macOS 26, iOS 26 or iPadOS 26 or newer, and keep your graphics drivers up to date.".into(),
            ),
            Why::InsecurePage => (
                INSECURE_TITLE,
                "Your browser can only use WebGPU on https or localhost addresses. Open this game from its https link, or use the cable link (localhost) when testing on your phone.".into(),
            ),
            Why::NoAdapter => (
                "No graphics card available",
                "Your browser has WebGPU but could not get a graphics card to draw with. Turn on hardware acceleration in the browser’s settings, update your graphics drivers or restart the browser, then try again.".into(),
            ),
            Why::DeviceRefused => (
                "Your graphics card can’t run this game",
                "The browser offered a graphics card, but without something this game needs. Try another browser, update your graphics drivers, or play on another device.".into(),
            ),
            Why::DeviceLost => (
                "The graphics stopped working",
                "The browser’s graphics stopped while the game was running, and restarting them did not help. This can happen when the device is low on memory. Close other tabs and apps, then try again.".into(),
            ),
            Why::GpuOutOfMemory => (
                "Out of graphics memory",
                "This game ran out of graphics memory on this device. Close other tabs and apps, then try again: the game will start at a lower quality.".into(),
            ),
            Why::Crashed => (CRASH_TITLE, CRASHED.into()),
            Why::OutOfMemory => (MEMORY_TITLE, OUT_OF_MEMORY.into()),
            Why::Download(Download::Dropped) => (LOAD_TITLE, DROPPED.into()),
            Why::Download(Download::Stalled) => (LOAD_TITLE, STALLED.into()),
            Why::Download(Download::Damaged) => (LOAD_TITLE, DAMAGED.into()),
            Why::Download(Download::Http(404)) => (LOAD_TITLE, "The game’s files were not found on the server (error 404). Try again later.".into()),
            Why::Download(Download::Http(s)) => (LOAD_TITLE, format!("The server did not send the game’s files (error {s}). Try again in a moment.")),
        };
        // A page that needs another address or browser gains nothing from a reload.
        let retry = !matches!(self, Why::NoWebgpu(_) | Why::InsecurePage);
        let mut details: String = details.into();
        details.truncate(details.char_indices().nth(400).map_or(details.len(), |(i, _)| i));
        Stop { code: self.code(), title, reason, details, retry }
    }
}

/// Put the reason screen up (wasm; natively it is only logged). The first
/// screen shown stays: a later failure (the trap after a panic) never
/// replaces a more precise one.
pub fn show(stop: &Stop) {
    #[cfg(all(target_arch = "wasm32", not(evani_headless)))]
    crate::web::show_stop(stop);
    #[cfg(not(all(target_arch = "wasm32", not(evani_headless))))]
    {
        let _ = stop;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_reason_has_a_plain_title_reason_and_code() {
        for w in Why::ALL {
            let s = w.stop("details");
            assert!(!s.title.is_empty() && s.reason.len() > 30, "{w:?}");
            assert!(s.reason.ends_with('.'), "{w:?}: a whole sentence");
            // plain words: no code, no API names in what the player reads
            for jargon in ["navigator", "requestDevice", "adapter", "wgpu", "wasm", "panic", "undefined", "null", "Error:"] {
                assert!(!s.reason.contains(jargon) && !s.title.contains(jargon), "{w:?} says {jargon}");
            }
            assert_eq!(s.code, w.code());
        }
        assert!(!Why::NoWebgpu(Browser::Safari).stop("").retry);
        assert!(Why::DeviceLost.stop("").retry);
        assert!(Why::NoWebgpu(Browser::Safari).stop("").reason.contains("macOS 26"));
    }

    #[test]
    fn browsers_and_download_errors_are_told_apart() {
        let safari = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.6 Safari/605.1.15";
        let chrome = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36";
        let firefox = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10.15; rv:144.0) Gecko/20100101 Firefox/144.0";
        assert_eq!(Browser::from_user_agent(safari), Browser::Safari);
        assert_eq!(Browser::from_user_agent(chrome), Browser::Other);
        assert_eq!(Browser::from_user_agent(firefox), Browser::Firefox);
        assert_eq!(Download::from_error("models/a.glb: HTTP 404"), Download::Http(404));
        assert_eq!(Download::from_error("stalled: no bytes for 20 s"), Download::Stalled);
        assert_eq!(Download::from_error("a.glb: hash mismatch"), Download::Damaged);
        assert_eq!(Download::from_error("TypeError: Failed to fetch"), Download::Dropped);
        assert_eq!(Why::Download(Download::Http(503)).stop("").reason, "The server did not send the game’s files (error 503). Try again in a moment.");
    }

    #[test]
    fn details_are_kept_short() {
        let s = Why::Crashed.stop("x".repeat(2000));
        assert_eq!(s.details.chars().count(), 400);
    }
}
