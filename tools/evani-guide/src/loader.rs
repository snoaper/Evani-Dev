//! The standard Evani loader (README "Loading screen"; DECISIONS.md 2026-11-18).
//!
//! The owner, 2026-11-18: "Make that sugar peak racer a standard loader for all
//! games made with evani as default unless told otherwise". Sugarpeak Rally's
//! load-in (the evani.app loader v1: the Evani logo dropping in, a progress bar,
//! the title, the creator's @handle, and the smooth start that holds it until
//! frames flow) is this one engine piece: [`LOADER_JS`]
//! (`tools/evani-guide/loader/evani-loader.js`), put into every page the engine
//! builds by [`install`] (xtask's builds, `publish`, the live bridge). A game
//! says otherwise in its evani.toml:
//!
//! ```toml
//! [loader]
//! use = "evani"            # the default; "none": no loading screen and none of its bytes;
//!                          # "own": the game's own `script` instead
//! script = "my-loader.js"  # with use = "own": a file in the app folder
//! title = "Sugarpeak Rally" # optional; default the page's <title>
//! ```
//!
//! Hosts feed it named stages (`EvaniLoader.stage`, a parent frame's
//! `postMessage`); the engine feeds the boot group through
//! `<html data-evani-boot="done/total">` (evani-render). Presentation only: it
//! never touches the simulation.

use std::path::Path;

/// The loader, as kept in the engine (with its long comments).
pub const LOADER_JS: &str = include_str!("../loader/evani-loader.js");
/// Its file name beside index.html (what evani.app and the publish preflight expect).
pub const FILE: &str = "evani-loader.js";
/// Its script tag: the first script in `<head>`.
pub const TAG: &str = "<script src=\"evani-loader.js\"></script>";
/// No favicon request (and no 404) from the page.
pub const ICON_TAG: &str = "<link rel=\"icon\" href=\"data:,\">";
/// The line in the loader that names the game.
pub const TITLE_VAR: &str = "var EVANI_BIOME_TITLE = ";
/// Marks the smooth-start bootstrap (tools/smooth-bootstrap.mjs does the same).
pub const SMOOTH_MARK: &str = "// evani-smooth-start";
/// Where the switch and the API are written up.
pub const DOC: &str = "README.md";

/// Which loading screen a game's pages get.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Use {
    /// The standard Evani loader (the default).
    Evani,
    /// None: the page is Trunk's, with no loader bytes.
    None,
    /// The game's own script (a file in the app folder), put first in `<head>` the same way.
    Own(String),
}

/// A game's `[loader]` table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setting {
    pub kind: Use,
    pub title: Option<String>,
}

impl Default for Setting {
    fn default() -> Self {
        Self { kind: Use::Evani, title: None }
    }
}

impl Setting {
    /// The script the page loads first, if any.
    pub fn script(&self) -> Option<&str> {
        match &self.kind {
            Use::Evani => Some(FILE),
            Use::None => None,
            Use::Own(s) => Some(s),
        }
    }
}

/// The `[loader]` table of an evani.toml (no table: the standard loader).
pub fn setting(evani_toml: &str) -> Result<Setting, String> {
    let table: toml::Table = evani_toml.parse().map_err(|e| format!("evani.toml does not parse: {e}"))?;
    let Some(v) = table.get("loader") else { return Ok(Setting::default()) };
    let t = v.as_table().ok_or("`loader` must be a table: `[loader]` with `use = \"evani\" | \"none\" | \"own\"`")?;
    for k in t.keys() {
        if !["use", "script", "title"].contains(&k.as_str()) {
            return Err(format!("[loader] has an unknown key `{k}` (keys: use, script, title)"));
        }
    }
    let text = |k: &str| -> Result<Option<String>, String> {
        match t.get(k) {
            None => Ok(None),
            Some(v) => v.as_str().map(|s| Some(s.trim().to_string())).ok_or_else(|| format!("[loader] {k} must be a string")),
        }
    };
    let title = text("title")?.filter(|s| !s.is_empty());
    let script = text("script")?;
    let kind = match text("use")?.as_deref() {
        None | Some("evani") => Use::Evani,
        Some("none") => Use::None,
        Some("own") => {
            let s = script.clone().ok_or("[loader] use = \"own\" needs `script = \"<file>.js\"` (a file in the app folder)")?;
            let safe = s.ends_with(".js") && !s.starts_with(['/', '\\', '.']) && !s.contains(['\\', ':', '"', '<', '>', ' ']) && !s.split('/').any(|p| p == "..");
            if !safe {
                return Err(format!("[loader] script = \"{s}\" must be a .js file inside the app folder (a plain relative path)"));
            }
            if s == FILE {
                return Err(format!("[loader] script must not be named {FILE} (that name is the standard loader's); rename your own loader"));
            }
            Use::Own(s)
        }
        Some(other) => return Err(format!("[loader] use = \"{other}\" is not a loader (use \"evani\", \"none\" or \"own\")")),
    };
    if script.is_some() && !matches!(kind, Use::Own(_)) {
        return Err("[loader] script is only read with use = \"own\"".to_string());
    }
    Ok(Setting { kind, title })
}

/// The loader as shipped: the first header line, then the code without its
/// comment lines and indentation (same code; about a third smaller).
pub fn shipped(js: &str) -> String {
    let mut out = String::with_capacity(js.len() / 2);
    let mut rest = js;
    if let Some(start) = js.find("/*!") {
        let end = js[start..].find("*/").map_or(js.len(), |e| start + e + 2);
        let first = js[start..end].lines().next().unwrap_or("/*!").trim_end();
        out.push_str(first);
        out.push_str(" | README \"Loading screen\" */\n");
        rest = &js[end..];
    }
    for line in rest.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with("//") {
            continue;
        }
        out.push_str(t);
        out.push('\n');
    }
    out
}

/// The shipped loader with its title line naming `title`.
pub fn script_for(title: &str) -> String {
    let js = shipped(LOADER_JS);
    set_loader_title(&js, title).unwrap_or(js)
}

/// The game's title: the `<title>` of its page.
pub fn page_title(html: &str) -> Option<String> {
    let start = html.find("<title>")? + "<title>".len();
    let end = html[start..].find("</title>")? + start;
    let t = html[start..end]
        .trim()
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&");
    (!t.is_empty()).then_some(t)
}

/// The title the loader shows (`var EVANI_BIOME_TITLE = '...';`).
pub fn loader_title(js: &str) -> Option<String> {
    let line = js.lines().find(|l| l.trim_start().starts_with(TITLE_VAR))?;
    let rest = line.trim_start()[TITLE_VAR.len()..].trim_start();
    let quote = rest.chars().next().filter(|c| *c == '\'' || *c == '"')?;
    let mut out = String::new();
    let mut chars = rest[1..].chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.push(chars.next()?),
            c if c == quote => return Some(out),
            c => out.push(c),
        }
    }
    None
}

/// A JS string literal for `title`: single quotes unless it holds one.
pub fn js_string(title: &str) -> String {
    let quote = if title.contains('\'') && !title.contains('"') { '"' } else { '\'' };
    let mut s = String::from(quote);
    for c in title.chars() {
        if c == '\\' || c == quote {
            s.push('\\');
        }
        if c == '<' {
            // never `</script>` inside the file
            s.push_str("\\x3c");
            continue;
        }
        s.push(c);
    }
    s.push(quote);
    s
}

/// The loader with its title line naming `title` (unchanged when it already does).
pub fn set_loader_title(js: &str, title: &str) -> Result<String, String> {
    if loader_title(js).as_deref() == Some(title) {
        return Ok(js.to_string());
    }
    let start = js
        .find(TITLE_VAR)
        .ok_or_else(|| format!("{FILE} has no `{TITLE_VAR}...` line (is it the Evani loading screen?)"))?;
    let end = js[start..].find(['\r', '\n']).map_or(js.len(), |e| start + e);
    Ok(format!("{}{TITLE_VAR}{};{}", &js[..start], js_string(title), &js[end..]))
}

fn tag_for(script: &str) -> String {
    format!("<script src=\"{script}\"></script>")
}

/// Where the loader's script tag sits: Ok when it is the first `<script` of
/// the page and inside `<head>`.
pub fn loader_first(html: &str) -> Result<(), String> {
    first_script_is(html, FILE)
}

fn first_script_is(html: &str, script: &str) -> Result<(), String> {
    let tag = tag_for(script);
    let head = html.find("<head").ok_or("index.html has no <head>")?;
    let head_end = html.find("</head>").ok_or("index.html has no </head>")?;
    let first = html.find("<script").ok_or("index.html has no script")?;
    let loader = html.find(&tag).ok_or_else(|| format!("index.html does not load {script}"))?;
    if loader != first {
        return Err(format!("another script comes before {script}"));
    }
    if loader < head || loader > head_end {
        return Err(format!("{script} is not inside <head>"));
    }
    Ok(())
}

/// The loader tag a built page carries: its first script, when that is a
/// plain `<script src="..."></script>` inside `<head>` (what [`install`] writes).
pub fn tag_in(html: &str) -> Option<String> {
    let head_end = html.find("</head>")?;
    let first = html[..head_end].find("<script")?;
    let rest = &html[first..head_end];
    let src = rest.strip_prefix("<script src=\"")?;
    let q = src.find('"')?;
    let script = &src[..q];
    (src[q..].starts_with("\"></script>") && script.ends_with(".js") && !script.contains(['<', '>', ' ', '\''])).then(|| tag_for(script))
}

/// `html` with `tag` as the first script in `<head>` (moved there when it is
/// elsewhere) and the empty favicon. Line ends become LF.
pub fn with_tag(html: &str, tag: &str) -> Result<String, String> {
    let script = tag.strip_prefix("<script src=\"").and_then(|s| s.strip_suffix("\"></script>")).ok_or("not a loader tag")?;
    let mut html = html.replace("\r\n", "\n");
    if html.contains(tag) && first_script_is(&html, script).is_err() {
        // A loader tag that is not the first script in <head>: take it out
        // (with its own line when it has one) and put it back first below.
        while let Some(at) = html.find(tag) {
            let line_start = html[..at].rfind('\n').map_or(0, |i| i + 1);
            let end = at + tag.len();
            let own_line = html[line_start..at].trim().is_empty() && (html[end..].starts_with('\n') || end == html.len());
            if own_line {
                html.replace_range(line_start..(end + 1).min(html.len()), "");
            } else {
                html.replace_range(at..end, "");
            }
        }
    }
    if !html.contains(tag) {
        let at = html.find("<head>").ok_or("index.html has no <head>")? + "<head>".len();
        let at = if html[at..].starts_with('\n') { at + 1 } else { at };
        let mut add = format!("  {tag}\n");
        if !html.contains("rel=\"icon\"") {
            add.push_str(&format!("  {ICON_TAG}\n"));
        }
        html.insert_str(at, &add);
    }
    Ok(html)
}

/// The engine's start-up script (one source; tools/smooth-bootstrap.mjs reads the same file).
pub const START_JS: &str = include_str!("../loader/evani-start.js");
/// How long a download may go without a byte before it counts as stalled (ms; `STALL_MS` in [`START_JS`]).
pub const STALL_MS: u32 = 20_000;
/// The wait before the one automatic retry (ms; `RETRY_MS` in [`START_JS`]).
pub const RETRY_MS: u32 = 1_500;

/// The smooth start (docs/PUBLISHING.md, [`START_JS`]): the game's script and wasm are fetched
/// and compiled at once, the engine starts after the loader's logo has landed, and the loader
/// is held until frames flow (and, when the game has a boot group, until it is in). A download
/// that breaks or stalls is tried once more; then, or on a crash, the player gets the reason
/// screen with a Try again button (`window.EvaniFail`), never an empty page.
pub fn smooth_boot(js: &str, wasm: &str, boot: u32) -> String {
    let boot_wait = if boot == 0 {
        String::new()
    } else {
        format!(
            "
  // The boot group (models/stream.json, {boot} file(s)): the screen stays until it is in (15 s at most).
  if (release) {{
    await new Promise((done) => {{
      const began = performance.now();
      const look = () => {{
        const m = /^(\\d+)\\/(\\d+)$/.exec(document.documentElement.getAttribute('data-evani-boot') || '');
        if ((m && +m[1] >= +m[2]) || performance.now() - began > 15000 || document.getElementById('evani-message')) done();
        else setTimeout(look, 50);
      }};
      look();
    }});
  }}"
        )
    };
    START_JS
        .replace("\r\n", "\n")
        .replacen("__EVANI_JS__", js, 1)
        .replacen("__EVANI_WASM__", wasm, 1)
        .replacen("/*__EVANI_BOOT_WAIT__*/", &boot_wait, 1)
        .trim_end()
        .to_string()
}

/// Trunk's bootstrap swapped for the smooth start. `Ok(None)`: the page has no
/// Trunk bootstrap (a dx build, a hand-made page) and is left as it is.
pub fn with_smooth_start(html: &str, boot: u32) -> Result<Option<String>, String> {
    if html.contains(SMOOTH_MARK) {
        return Ok(Some(html.to_string()));
    }
    const IMPORT: &str = "import init, * as bindings from '";
    const INIT: &str = "const wasm = await init({ module_or_path: '";
    const STARTED: &str = "dispatchEvent(new CustomEvent(\"TrunkApplicationStarted\", {detail: {wasm}}));";
    let Some(start) = html.find(IMPORT) else { return Ok(None) };
    let missing = "index.html: the Trunk bootstrap is not in the form the smooth start knows";
    let js_end = html[start + IMPORT.len()..].find("';\n").ok_or(missing)? + start + IMPORT.len();
    let js = html[start + IMPORT.len()..js_end].to_string();
    let after_import = js_end + "';\n".len();
    if !html[after_import..].starts_with(INIT) {
        return Err(missing.to_string());
    }
    let wasm_start = after_import + INIT.len();
    let wasm_end = html[wasm_start..].find("' });").ok_or(missing)? + wasm_start;
    let wasm = html[wasm_start..wasm_end].to_string();
    let rest_start = wasm_end + "' });".len();
    let started = html[rest_start..].find(STARTED).ok_or(missing)? + rest_start;
    let between = html[rest_start..started].replace("window.wasmBindings = bindings;", "");
    if !between.trim().is_empty() {
        return Err("index.html: unexpected text in the Trunk bootstrap; the smooth start would drop it".to_string());
    }
    let end = started + STARTED.len();
    Ok(Some(format!("{}{}{}", &html[..start], smooth_boot(&js, &wasm, boot), &html[end..])))
}

/// The published page from Trunk's: line ends LF, the standard loader as the
/// first script in `<head>` (and the empty favicon), and the smooth start in
/// place of Trunk's bootstrap. Safe to run on its own output.
pub fn page_with_loader(trunk_html: &str, boot: u32) -> Result<String, String> {
    let html = with_tag(trunk_html, TAG)?;
    with_smooth_start(&html, boot)?.ok_or_else(|| "index.html: the Trunk bootstrap was not found (is it a ship build with relative ./ paths?)".to_string())
}

/// The boot group's size in the app's `assets/models/stream.json` (entries
/// without a group are v1 entries, all boot).
pub fn boot_files(app_dir: &Path) -> u32 {
    let Ok(text) = std::fs::read_to_string(app_dir.join("assets").join("models").join("stream.json")) else { return 0 };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { return 0 };
    v["assets"].as_array().map_or(0, |a| a.iter().filter(|e| e["group"].as_str().unwrap_or("boot") == "boot").count() as u32)
}

/// What [`install`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub kind: Use,
    /// The loader file written beside index.html (none with `use = "none"`).
    pub file: Option<String>,
    /// Its size in bytes (0 with none).
    pub bytes: u64,
    /// The title it shows.
    pub title: String,
    /// The page got the smooth start (false: a page without Trunk's bootstrap).
    pub smooth: bool,
}

impl Installed {
    /// One line for a build's output.
    pub fn line(&self) -> String {
        match &self.kind {
            Use::None => "loader: none ([loader] use = \"none\"): no loading screen, none of its bytes".to_string(),
            Use::Evani => format!("loader: the standard Evani loader ({FILE}, {} bytes, \"{}\")", self.bytes, self.title),
            Use::Own(s) => format!("loader: the game's own ({s}, {} bytes)", self.bytes),
        }
    }
}

/// Put the game's loader into a build folder `dist` made from `app_dir`: the
/// file beside index.html, its tag first in `<head>` and the smooth start in
/// place of Trunk's bootstrap. `use = "none"` leaves Trunk's page alone (and
/// takes away a loader file left in `dist`). Safe to run twice.
pub fn install(app_dir: &Path, dist: &Path, evani_toml: &str) -> Result<Installed, String> {
    let s = setting(evani_toml)?;
    let index = dist.join("index.html");
    let html = std::fs::read_to_string(&index).map_err(|e| format!("{}: {e}", index.display()))?;
    let source = std::fs::read_to_string(app_dir.join("index.html")).unwrap_or_default();
    let title = s
        .title
        .clone()
        .or_else(|| page_title(&source))
        .or_else(|| page_title(&html))
        .or_else(|| app_dir.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "Evani".to_string());
    let Some(script) = s.script().map(str::to_string) else {
        let stale = dist.join(FILE);
        if stale.is_file() && !html.contains(FILE) {
            std::fs::remove_file(&stale).map_err(|e| format!("{}: {e}", stale.display()))?;
        }
        return Ok(Installed { kind: s.kind, file: None, bytes: 0, title, smooth: false });
    };
    let js = match &s.kind {
        Use::Own(own) => {
            let p = app_dir.join(own);
            std::fs::read(&p).map_err(|e| format!("[loader] script {}: {e}", p.display()))?
        }
        _ => script_for(&title).into_bytes(),
    };
    let dest = dist.join(&script);
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(&dest, &js).map_err(|e| format!("{}: {e}", dest.display()))?;
    let paged = with_tag(&html, &tag_for(&script))?;
    let (paged, smooth) = match with_smooth_start(&paged, boot_files(app_dir))? {
        Some(p) => (p, true),
        None => (paged, false),
    };
    if paged != html {
        std::fs::write(&index, &paged).map_err(|e| format!("{}: {e}", index.display()))?;
    }
    Ok(Installed { kind: s.kind, file: Some(script), bytes: js.len() as u64, title, smooth })
}

/// One thing `cargo xtask check` reports about a game's loader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub what: String,
    pub fix: String,
}

fn problem(what: String, fix: String) -> Problem {
    Problem { what, fix }
}

/// Signs in a page that it hides, removes or stands in for the loader.
const REMOVERS: [&str; 6] = ["#evani-loader", "getElementById('evani-loader')", "getElementById(\"evani-loader\")", "window.EvaniLoader =", "window.EvaniLoader=", "EVANI_NO_LOADER"];

/// The loader rules for the game in `app_dir` (`shown`: how to name it):
/// a readable `[loader]`, an own script that exists, no per-game copy of the
/// standard loader, and no page that takes the loader away without saying so.
pub fn problems(app_dir: &Path, shown: &str, evani_toml: &str) -> Vec<Problem> {
    let mut out = Vec::new();
    let s = match setting(evani_toml) {
        Ok(s) => s,
        Err(e) => {
            out.push(problem(
                format!("{shown}/evani.toml: {e}"),
                format!("Write `[loader]` as `use = \"evani\"` (the default; or leave the table out), `use = \"none\"` or `use = \"own\"` with `script = \"<file>.js\"` ({DOC} \"Loading screen\")."),
            ));
            return out;
        }
    };
    let page = std::fs::read_to_string(app_dir.join("index.html")).unwrap_or_default();
    if let Use::Own(script) = &s.kind
        && !app_dir.join(script).is_file()
    {
        out.push(problem(
            format!("{shown}/evani.toml: [loader] script = \"{script}\" is not a file in the app folder"),
            format!("Add {shown}/{script}, or go back to the standard loader (remove the [loader] table)."),
        ));
    }
    if page.is_empty() {
        return out;
    }
    if !page.contains("<head>") {
        out.push(problem(
            format!("{shown}/index.html has no plain `<head>` tag, so the loader cannot go first in it"),
            format!("Start the page's head with `<head>` (no attributes), or set `[loader] use = \"none\"` in {shown}/evani.toml to go without a loading screen."),
        ));
    }
    let copied = app_dir.join(FILE).is_file() || page.contains(FILE);
    if copied {
        out.push(problem(
            format!("{shown} carries its own copy of {FILE} (in the app folder or named in index.html); the engine adds the one shared loader to every build"),
            format!("Remove {shown}/{FILE} and its tag from {shown}/index.html: the build puts the standard loader in by itself. For a loader of your own, rename it and set `[loader] use = \"own\"` with `script = \"<file>.js\"`."),
        ));
    }
    if s.kind == Use::Evani
        && let Some(sign) = REMOVERS.iter().find(|r| page.contains(**r))
    {
        out.push(problem(
            format!("{shown}/index.html takes the standard loader away (`{sign}`) without the opt-out setting"),
            format!("Leave the loader alone, or say so in {shown}/evani.toml: `[loader] use = \"none\"` (no loading screen, none of its bytes) or `use = \"own\"` with your own script ({DOC} \"Loading screen\")."),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRUNK: &str = "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\">\n  <title>Sugarpeak Rally</title>\n<script type=\"module\">\nimport init, * as bindings from './evani-kart-racer-1.js';\nconst wasm = await init({ module_or_path: './evani-kart-racer-1_bg.wasm' });\n\n\nwindow.wasmBindings = bindings;\n\n\ndispatchEvent(new CustomEvent(\"TrunkApplicationStarted\", {detail: {wasm}}));\n\n</script>\n<link rel=\"modulepreload\" href=\"./evani-kart-racer-1.js\"></head>\n<body><canvas id=\"evani-canvas\"></canvas></body>\n</html>\n";

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("evani-loader-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("dist")).unwrap();
        d
    }

    #[test]
    fn no_table_is_the_standard_loader_and_the_switch_reads_each_kind() {
        assert_eq!(setting("name = \"x\"\n").unwrap(), Setting::default());
        assert_eq!(setting("[loader]\nuse = \"evani\"\n").unwrap().kind, Use::Evani);
        assert_eq!(setting("[loader]\nuse = \"none\"\n").unwrap().kind, Use::None);
        assert_eq!(setting("[loader]\nuse = \"own\"\nscript = \"intro.js\"\n").unwrap().kind, Use::Own("intro.js".into()));
        assert_eq!(setting("[loader]\ntitle = \"Sugarpeak Rally\"\n").unwrap().title.as_deref(), Some("Sugarpeak Rally"));
        for bad in [
            "[loader]\nuse = \"fancy\"\n",
            "[loader]\nuse = \"own\"\n",
            "[loader]\nuse = \"own\"\nscript = \"../x.js\"\n",
            "[loader]\nuse = \"own\"\nscript = \"/x.js\"\n",
            "[loader]\nuse = \"own\"\nscript = \"evani-loader.js\"\n",
            "[loader]\nscript = \"x.js\"\n",
            "[loader]\nstyle = \"x\"\n",
            "loader = \"none\"\n",
        ] {
            assert!(setting(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_shipped_loader_is_the_same_code_smaller_with_the_title_set() {
        let js = script_for("Fennel's Leap");
        assert!(js.starts_with("/*! evani-loader v3"));
        assert_eq!(loader_title(&js).as_deref(), Some("Fennel's Leap"));
        assert!(js.len() * 10 < LOADER_JS.len() * 8, "comments dropped: {} of {}", js.len(), LOADER_JS.len());
        // every code line of the source is still there, in order
        let code: Vec<&str> = LOADER_JS.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//") && !l.starts_with('*') && !l.starts_with("/*")).filter(|l| !l.starts_with(TITLE_VAR)).collect();
        let kept: Vec<&str> = js.lines().filter(|l| !l.starts_with(TITLE_VAR)).collect();
        assert_eq!(&kept[1..], &code[..]);
        assert!(!js.contains("</script"));
        assert!(script_for("a</script>b").contains("a\\x3c/script>b"));
        // the API the hosts use (.evani api.md) is in the file
        for api in ["stage: function", "handoff: function", "hold: function", "progress: function", "done: finish", "data-evani-boot", "evaniLoader", "version: 3", "note: function", "fail: fail", "window.EvaniFail = fail"] {
            assert!(js.contains(api), "{api}");
        }
    }

    #[test]
    fn the_page_gets_the_loader_first_and_the_smooth_start_and_stays_put_on_a_second_run() {
        let out = page_with_loader(&TRUNK.replace('\n', "\r\n"), 0).unwrap();
        assert!(loader_first(&out).is_ok(), "{out}");
        assert!(out.contains(SMOOTH_MARK) && out.contains("const wasmUrl = './evani-kart-racer-1_bg.wasm';"));
        assert!(!out.contains("data-evani-boot"), "no boot wait without a boot group");
        assert_eq!(page_with_loader(&out, 0).unwrap(), out);
        let with_boot = page_with_loader(TRUNK, 3).unwrap();
        assert!(with_boot.contains("data-evani-boot") && with_boot.contains("3 file(s)"));
        assert_eq!(tag_in(&out).as_deref(), Some(TAG));
        assert_eq!(tag_in(TRUNK), None);
        // a dev build's root paths are fine too
        let dev = TRUNK.replace("./evani-kart", "/evani-kart");
        assert!(page_with_loader(&dev, 0).unwrap().contains("const wasmUrl = '/evani-kart-racer-1_bg.wasm';"));
        // no bootstrap: the tag still goes in, the page is otherwise left alone
        let plain = "<html><head>\n<title>x</title></head><body></body></html>";
        assert_eq!(with_smooth_start(plain, 0).unwrap(), None);
        assert!(page_with_loader(plain, 0).is_err());
    }

    #[test]
    fn install_writes_the_file_and_the_page_and_none_ships_nothing() {
        let d = tmp("install");
        std::fs::write(d.join("index.html"), TRUNK).unwrap();
        std::fs::write(d.join("dist/index.html"), TRUNK).unwrap();
        let got = install(&d, &d.join("dist"), "name = \"kart\"\n").unwrap();
        assert_eq!(got.kind, Use::Evani);
        assert_eq!(got.title, "Sugarpeak Rally");
        assert!(got.smooth);
        let js = std::fs::read_to_string(d.join("dist").join(FILE)).unwrap();
        assert_eq!(loader_title(&js).as_deref(), Some("Sugarpeak Rally"));
        assert_eq!(got.bytes, js.len() as u64);
        let page = std::fs::read_to_string(d.join("dist/index.html")).unwrap();
        assert!(loader_first(&page).is_ok());
        // twice: the same
        install(&d, &d.join("dist"), "name = \"kart\"\n").unwrap();
        assert_eq!(std::fs::read_to_string(d.join("dist/index.html")).unwrap(), page);
        // opted out: Trunk's page, no loader file
        std::fs::write(d.join("dist/index.html"), TRUNK).unwrap();
        let none = install(&d, &d.join("dist"), "[loader]\nuse = \"none\"\n").unwrap();
        assert_eq!((none.kind, none.bytes, none.file), (Use::None, 0, None));
        assert!(!d.join("dist").join(FILE).exists());
        assert_eq!(std::fs::read_to_string(d.join("dist/index.html")).unwrap(), TRUNK);
        // the game's own
        std::fs::write(d.join("intro.js"), "window.EvaniLoader = { landed: Promise.resolve(), hold: () => () => {} };\n").unwrap();
        let own = install(&d, &d.join("dist"), "[loader]\nuse = \"own\"\nscript = \"intro.js\"\n").unwrap();
        assert_eq!(own.kind, Use::Own("intro.js".into()));
        let page = std::fs::read_to_string(d.join("dist/index.html")).unwrap();
        assert!(page.contains("<script src=\"intro.js\"></script>") && page.contains(SMOOTH_MARK) && !page.contains(FILE));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn boot_files_counts_the_boot_group() {
        let d = tmp("boot");
        std::fs::create_dir_all(d.join("assets/models")).unwrap();
        std::fs::write(d.join("assets/models/stream.json"), r#"{"assets":[{"group":"boot"},{"group":"later"},{}]}"#).unwrap();
        assert_eq!(boot_files(&d), 2);
        assert_eq!(boot_files(&d.join("nothing")), 0);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn check_flags_a_copy_a_removal_without_the_opt_out_and_a_missing_own_script() {
        let d = tmp("check");
        let page = "<html><head><title>x</title></head><body></body></html>";
        std::fs::write(d.join("index.html"), page).unwrap();
        assert!(problems(&d, "apps/x", "name = \"x\"\n").is_empty());
        // taken away without saying so
        std::fs::write(d.join("index.html"), page.replace("</head>", "<style>#evani-loader{display:none}</style></head>")).unwrap();
        let p = problems(&d, "apps/x", "name = \"x\"\n");
        assert!(p.len() == 1 && p[0].what.contains("without the opt-out"), "{p:?}");
        // ... with the opt-out it is the game's call
        assert!(problems(&d, "apps/x", "[loader]\nuse = \"none\"\n").is_empty());
        // a per-game copy
        std::fs::write(d.join("index.html"), page.replace("<head>", "<head><script src=\"evani-loader.js\"></script>")).unwrap();
        assert!(problems(&d, "apps/x", "").iter().any(|p| p.what.contains("own copy")));
        // own loader that is not there; a bad table
        std::fs::write(d.join("index.html"), page).unwrap();
        assert!(problems(&d, "apps/x", "[loader]\nuse = \"own\"\nscript = \"intro.js\"\n").iter().any(|p| p.what.contains("not a file")));
        assert!(problems(&d, "apps/x", "[loader]\nuse = 3\n").iter().any(|p| p.what.contains("[loader]")));
        let _ = std::fs::remove_dir_all(&d);
    }
}
