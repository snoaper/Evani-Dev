//! No silent blank page (M1 Air load report, 2026-11-20): the pieces that
//! turn every start-up failure into a reason screen stay in place, and the
//! start-up script says the same words as the engine
//! (`evani_core::stop`). The browser half of this guard, which cuts the
//! download and fakes each graphics failure on a built game, is
//! `node tools/load-fail-check/run.mjs <built game folder>`
//! (README "When a game cannot run").
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code: a failed step is a failed test

use evani_core::stop::{self, Download, Why};
use evani_guide::loader;

#[test]
fn the_start_up_script_retries_watches_for_stalls_and_explains() {
    let js = loader::START_JS;
    for piece in [
        "// evani-smooth-start",
        "window.EvaniFail",
        "evani-retry=",
        "AbortController",
        "addEventListener('error'",
        "addEventListener('unhandledrejection'",
        "location.reload()",
        "Try again",
    ] {
        assert!(js.contains(piece), "evani-start.js lost `{piece}`");
    }
    assert!(js.contains(&format!("const STALL_MS = {};", loader::STALL_MS)));
    assert!(js.contains(&format!("const RETRY_MS = {};", loader::RETRY_MS)));
    // The words the player reads are the engine's.
    for words in [stop::DROPPED, stop::STALLED, stop::DAMAGED, stop::LOAD_TITLE, stop::CRASH_TITLE, stop::CRASHED, stop::MEMORY_TITLE, stop::OUT_OF_MEMORY] {
        assert!(js.contains(words), "evani-start.js does not say: {words}");
    }
    assert!(js.contains(&Why::Download(Download::Http(404)).stop("").reason), "the 404 words");
    // A built page gets it, filled in.
    let page = loader::smooth_boot("./g.js", "./g_bg.wasm", 2);
    assert!(page.contains("const jsUrl = './g.js';") && page.contains("const wasmUrl = './g_bg.wasm';"));
    assert!(!page.contains("__EVANI_") && page.contains("data-evani-boot"));
}

#[test]
fn the_standard_loader_shows_reasons_and_never_fades_to_nothing() {
    let js = loader::LOADER_JS;
    for piece in ["window.EvaniFail = fail", "fail: fail", "id = 'evani-message'", "data-evani-fail", "if (!started()) return fail(", "Try again"] {
        assert!(js.contains(piece), "evani-loader.js lost `{piece}`");
    }
    // The give-up words are the engine's stalled words (with a typographic apostrophe escaped in JS).
    assert!(js.contains(stop::STALLED));
}

#[test]
fn the_folder_tool_uses_the_same_start_up_script() {
    let mjs = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../smooth-bootstrap.mjs")).unwrap();
    assert!(mjs.contains("'evani-guide', 'loader', 'evani-start.js'"), "tools/smooth-bootstrap.mjs must read the one start-up script");
}

#[test]
fn every_reason_screen_offers_a_way_on() {
    for w in Why::ALL {
        let s = w.stop("");
        // Either Try again, or the words say what to open instead.
        assert!(s.retry || s.reason.contains("Chrome") || s.reason.contains("https"), "{w:?}");
    }
}
