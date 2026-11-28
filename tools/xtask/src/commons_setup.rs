//! The scene set-up a round was shot with (commons.json `staging.setup` v1),
//! checked here with the server's own rules so nothing is sent only to be
//! refused.
//!
//! The owner, 2026-11-14: "We still have the problem that the Server is not
//! setting the scene up in the same way, it has a different background and
//! different camera angle. this information should come from the submission
//! so the server knows how to setup the scene". Evani.App's contract:
//! docs/evani-commons.md 2.4 and 4.2 there; its validator `readSceneSetup`
//! (platform/protocol/commons.ts) and `setupProblemForItem` / `setupNeeds`
//! (platform/server/src/commonsSetup.ts). This file mirrors those three, case
//! for case: `tools/studio/scene-setup-cases.json` (checked against Evani.App's
//! real code) drives both this mirror and `tools/studio/scene-setup.mjs`.
//!
//! The set-up is never typed by hand: `tools/studio/scene-setup.mjs shoot`
//! writes `round<N>-setup.json` beside the round picture (a "record": the
//! values its own view 0 was shot with in commons-render, and that picture's
//! SHA-256). `commons export --setup <record>` checks the record belongs to the
//! packed view-0 picture, then the set-up itself, the item's reference
//! allowance, the framing Evani.app judges the item by (`--judged-as`) and
//! what the render app at the engine commit can draw; it refuses naming the
//! field. A round without a record (shot the old way) is packed without a
//! set-up, as before: never with invented values.

use std::path::Path;

use serde_json::{Map, Value};

/// The record `scene-setup.mjs shoot` writes.
pub const RECORD_FORMAT: &str = "evani-scene-setup-record/1";
/// The only app a set-up can describe: the server's render app.
pub const RENDER_APP: &str = "examples/proc-field/apps/commons-render";
const KIT_SRC: &str = "examples/proc-field/kits/evani-kit-proc-field/src";

/// A refusal: the set-up's field (dotted, e.g. `camera.pitch_deg`) and why.
#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    pub field: String,
    pub why: String,
}

fn p(field: &str, why: impl Into<String>) -> Problem {
    Problem { field: field.to_string(), why: why.into() }
}

// ---- readSceneSetup ----

const TOP: [&str; 6] = ["v", "size", "camera", "backdrop", "light", "views"];
const CAMERA: [&str; 10] = ["rig", "yaw_deg", "pitch_deg", "dist_scale", "aim_y", "lens_deg", "fov_deg", "stand", "eye_m", "pose"];
const POSE: [&str; 5] = ["position", "target", "up", "fov_y_deg", "aspect"];
const BACKDROP: [&str; 4] = ["kind", "backdrop_grey", "floor_grey", "warmth"];
const LIGHT: [&str; 3] = ["sun_yaw_deg", "sun_pitch_deg", "exposure"];
pub const BACKDROPS: [&str; 4] = ["sweep", "sky", "isolated", "skyfield"];
pub const VIEWS: [&str; 12] = ["view0", "close", "close2", "low", "behind", "edge", "light", "turn", "step", "tilt", "aerial", "inside"];

/// Evani.App's SETUP_RANGES (refused outside them, never clamped).
pub fn range(name: &str) -> (f64, f64) {
    match name {
        "yaw_deg" | "sun_yaw_deg" => (-360.0, 360.0),
        "orbit_pitch_deg" => (-10.0, 85.0),
        "player_pitch_deg" => (-89.0, 89.0),
        "dist_scale" => (0.3, 3.0),
        "aim_y" => (-1.0, 1.0),
        "lens_deg" => (10.0, 90.0),
        "fov_deg" => (10.0, 140.0),
        "stand" => (0.0, 5.0),
        "eye_m" => (0.2, 50.0),
        "backdrop_grey" | "floor_grey" => (40.0, 230.0),
        "warmth" => (-40.0, 40.0),
        "sun_pitch_deg" => (1.0, 89.0),
        "exposure" => (0.25, 4.0),
        "pose_coord" => (-100000.0, 100000.0),
        "fov_y_deg" => (5.0, 150.0),
        "aspect" => (0.2, 5.0),
        _ => (f64::NEG_INFINITY, f64::INFINITY),
    }
}

fn unknown(o: &Map<String, Value>, keys: &[&str], at: &str) -> Option<Problem> {
    o.keys().find(|k| !keys.contains(&k.as_str())).map(|k| {
        let f = if at.is_empty() { k.clone() } else { format!("{at}.{k}") };
        p(&f, format!("`{f}` is no field of a scene set-up v1 (unknown fields are refused)"))
    })
}

fn num(o: &Map<String, Value>, k: &str, rng: &str, at: &str, required: bool) -> Option<Problem> {
    let f = format!("{at}.{k}");
    match o.get(k) {
        None if required => Some(p(&f, format!("`{f}` is needed"))),
        None => None,
        Some(v) => match v.as_f64().filter(|x| x.is_finite()) {
            None => Some(p(&f, format!("`{f}` must be a number"))),
            Some(x) => {
                let (lo, hi) = range(rng);
                (x < lo || x > hi).then(|| p(&f, format!("`{f}` is {x}, outside {lo} to {hi}")))
            }
        },
    }
}

/// A size the server shoots: `WxH`, even sides 256..2048, at most 1536x1536 px.
pub fn size_of(size: &str) -> Option<(u32, u32)> {
    let (w, h) = size.split_once('x')?;
    let ok = |s: &str| (3..=4).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit()) && !s.starts_with('0');
    if !ok(w) || !ok(h) {
        return None;
    }
    Some((w.parse().ok()?, h.parse().ok()?))
}

fn size_problem(size: &Value) -> Option<Problem> {
    let Some((w, h)) = size.as_str().and_then(size_of) else { return Some(p("size", "`size` must look like 1536x1024")) };
    (w < 256 || h < 256 || w > 2048 || h > 2048 || w % 2 == 1 || h % 2 == 1 || u64::from(w) * u64::from(h) > 1536 * 1536)
        .then(|| p("size", format!("`size` {w}x{h} is outside the server's shots (even sides of 256 to 2048 px, at most 1536 x 1536 px)")))
}

/// readSceneSetup: the first problem, in the server's order; Ok for a usable set-up.
pub fn read_scene_setup(raw: &Value) -> Result<(), Problem> {
    let Some(o) = raw.as_object() else { return Err(p("setup", "the set-up must be an object")) };
    if let Some(e) = unknown(o, &TOP, "") {
        return Err(e);
    }
    if o.get("v").and_then(Value::as_f64) != Some(1.0) {
        return Err(p("v", "its version must be 1 (`v`)"));
    }
    if let Some(e) = size_problem(o.get("size").unwrap_or(&Value::Null)) {
        return Err(e);
    }
    let Some(c) = o.get("camera").and_then(Value::as_object) else { return Err(p("camera", "it needs its camera")) };
    if let Some(e) = unknown(c, &CAMERA, "camera") {
        return Err(e);
    }
    let rig = c.get("rig").and_then(Value::as_str).unwrap_or("");
    if rig != "orbit" && rig != "player" {
        return Err(p("camera.rig", "`camera.rig` must be \"orbit\" or \"player\""));
    }
    let orbit = rig == "orbit";
    let only: [&str; 3] = if orbit { ["fov_deg", "stand", "eye_m"] } else { ["dist_scale", "aim_y", "lens_deg"] };
    if let Some(k) = only.iter().find(|k| c.contains_key(**k)) {
        return Err(p(&format!("camera.{k}"), format!("`camera.{k}` belongs to the {} rig, not the {rig} rig", if orbit { "player" } else { "orbit" })));
    }
    let checks = [
        ("yaw_deg", "yaw_deg", true),
        ("pitch_deg", if orbit { "orbit_pitch_deg" } else { "player_pitch_deg" }, true),
        ("dist_scale", "dist_scale", false),
        ("aim_y", "aim_y", false),
        ("lens_deg", "lens_deg", false),
        ("fov_deg", "fov_deg", false),
        ("stand", "stand", false),
        ("eye_m", "eye_m", false),
    ];
    for (k, r, req) in checks {
        if let Some(e) = num(c, k, r, "camera", req) {
            return Err(e);
        }
    }
    if let Some(pose) = c.get("pose") {
        let Some(po) = pose.as_object() else { return Err(p("camera.pose", "`camera.pose` must be an object")) };
        if let Some(e) = unknown(po, &POSE, "camera.pose") {
            return Err(e);
        }
        let vec3 = |k: &str| -> Result<[f64; 3], Problem> {
            let f = format!("camera.pose.{k}");
            let a = po.get(k).and_then(Value::as_array).filter(|a| a.len() == 3);
            let xs: Option<Vec<f64>> = a.map(|a| a.iter().map(|x| x.as_f64().filter(|x| x.is_finite())).collect::<Option<Vec<f64>>>()).unwrap_or(None);
            let Some(xs) = xs else { return Err(p(&f, format!("`{f}` must be three numbers"))) };
            let (lo, hi) = range("pose_coord");
            if xs.iter().any(|x| *x < lo || *x > hi) {
                return Err(p(&f, format!("`{f}` is outside {lo} to {hi} metres")));
            }
            Ok([xs[0], xs[1], xs[2]])
        };
        let pos = vec3("position")?;
        let tgt = vec3("target")?;
        let up = vec3("up")?;
        for (k, r) in [("fov_y_deg", "fov_y_deg"), ("aspect", "aspect")] {
            if let Some(e) = num(po, k, r, "camera.pose", true) {
                return Err(e);
            }
        }
        if ((tgt[0] - pos[0]).powi(2) + (tgt[1] - pos[1]).powi(2) + (tgt[2] - pos[2]).powi(2)).sqrt() < 1e-3 {
            return Err(p("camera.pose.target", "`camera.pose` position and target are the same point"));
        }
        let len = (up[0] * up[0] + up[1] * up[1] + up[2] * up[2]).sqrt();
        if !(0.9..=1.1).contains(&len) || up[1] / len < 0.98 {
            return Err(p("camera.pose.up", "`camera.pose.up` must point straight up (the engine's cameras never roll)"));
        }
        let (w, h) = o.get("size").and_then(Value::as_str).and_then(size_of).unwrap_or((1, 1));
        let aspect = po.get("aspect").and_then(Value::as_f64).unwrap_or(0.0);
        if (aspect / (f64::from(w) / f64::from(h)) - 1.0).abs() > 0.02 {
            return Err(p("camera.pose.aspect", format!("`camera.pose.aspect` {aspect} isn't the shape of its size {w}x{h}")));
        }
    }
    let Some(b) = o.get("backdrop").and_then(Value::as_object) else { return Err(p("backdrop", "it needs its backdrop")) };
    if let Some(e) = unknown(b, &BACKDROP, "backdrop") {
        return Err(e);
    }
    let kind = b.get("kind").and_then(Value::as_str).unwrap_or("");
    if !BACKDROPS.contains(&kind) {
        return Err(p("backdrop.kind", format!("`backdrop.kind` must be one of {}", BACKDROPS.join(", "))));
    }
    if let Some(g) = ["backdrop_grey", "floor_grey", "warmth"].iter().find(|k| b.contains_key(**k))
        && kind != "sweep"
    {
        return Err(p(&format!("backdrop.{g}"), format!("`backdrop.{g}` is only for the grey studio sweep")));
    }
    match (b.contains_key("backdrop_grey"), b.contains_key("floor_grey")) {
        (true, false) => return Err(p("backdrop.floor_grey", "the sweep's backdrop_grey and floor_grey go together")),
        (false, true) => return Err(p("backdrop.backdrop_grey", "the sweep's backdrop_grey and floor_grey go together")),
        _ => {}
    }
    if b.contains_key("warmth") && !b.contains_key("backdrop_grey") {
        return Err(p("backdrop.warmth", "the sweep's warmth needs its backdrop_grey and floor_grey"));
    }
    for k in ["backdrop_grey", "floor_grey", "warmth"] {
        if let Some(e) = num(b, k, k, "backdrop", false) {
            return Err(e);
        }
    }
    let Some(l) = o.get("light").and_then(Value::as_object) else { return Err(p("light", "it needs its light")) };
    if let Some(e) = unknown(l, &LIGHT, "light") {
        return Err(e);
    }
    for (k, req) in [("sun_yaw_deg", true), ("sun_pitch_deg", true), ("exposure", false)] {
        if let Some(e) = num(l, k, k, "light", req) {
            return Err(e);
        }
    }
    if let Some(v) = o.get("views") {
        let names: Option<Vec<&str>> = v.as_array().map(|a| a.iter().map(Value::as_str).collect::<Option<Vec<&str>>>()).unwrap_or(None);
        let Some(names) = names.filter(|n| n.len() <= VIEWS.len() && n.iter().all(|x| VIEWS.contains(x))) else {
            return Err(p("views", format!("`views` must be names from: {}", VIEWS.join(", "))));
        };
        let mut seen = std::collections::BTreeSet::new();
        if !names.iter().all(|n| seen.insert(*n)) {
            return Err(p("views", "`views` names one view twice"));
        }
    }
    Ok(())
}

// ---- What the item fixes (the server's ItemShot) ----

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Camera {
    pub yaw: f64,
    pub pitch: f64,
    pub dist: f64,
    pub sun_yaw: f64,
    pub sun_pitch: f64,
    pub aim: Option<f64>,
    pub lens: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Studio {
    pub backdrop: f64,
    pub floor: f64,
    pub warmth: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub fov: f64,
    pub horizon: f64,
    pub pitch: f64,
    pub eye: f64,
    pub show: String,
    pub time: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemShot {
    /// object, scene or behaviour: how Evani.app judges the item.
    pub framing: String,
    pub camera: Option<Camera>,
    pub studio: Option<Studio>,
    pub size: String,
    pub scene: Option<Scene>,
}

/// The server's camera when it holds none (commons.ts DEFAULT_CAMERA).
pub const DEFAULT_CAMERA: Camera = Camera { yaw: 0.0, pitch: 20.0, dist: 1.0, sun_yaw: 135.0, sun_pitch: 40.0, aim: None, lens: None };

/// readCameraParams (commons.ts): any key over the default; none, or one out of range: None.
pub fn read_camera(raw: &Value) -> Option<Camera> {
    let o = raw.as_object()?;
    let mut c = DEFAULT_CAMERA;
    let mut any = false;
    let ranges = [("cam_yaw_deg", -360.0, 360.0), ("cam_pitch_deg", -10.0, 85.0), ("cam_dist_scale", 0.3, 3.0), ("sun_yaw_deg", -360.0, 360.0), ("sun_pitch_deg", 5.0, 89.0), ("cam_aim_y", -1.0, 1.0), ("cam_lens_deg", 10.0, 90.0)];
    for (k, lo, hi) in ranges {
        let Some(v) = o.get(k) else { continue };
        let x = v.as_f64().filter(|x| x.is_finite() && *x >= lo && *x <= hi)?;
        match k {
            "cam_yaw_deg" => c.yaw = x,
            "cam_pitch_deg" => c.pitch = x,
            "cam_dist_scale" => c.dist = x,
            "sun_yaw_deg" => c.sun_yaw = x,
            "sun_pitch_deg" => c.sun_pitch = x,
            "cam_aim_y" => c.aim = Some(x),
            _ => c.lens = Some(x),
        }
        any = true;
    }
    any.then_some(c)
}

/// readStudio (commonsStudio.ts): both greys 40..230, warmth -40..40 (default 0), nothing else.
pub fn read_studio(raw: &Value) -> Option<Studio> {
    let o = raw.as_object()?;
    if o.keys().any(|k| !["backdrop_grey", "floor_grey", "warmth"].contains(&k.as_str())) {
        return None;
    }
    let g = |k: &str, lo: f64, hi: f64| o.get(k).and_then(Value::as_f64).filter(|x| x.is_finite() && *x >= lo && *x <= hi);
    let warmth = match o.get("warmth") {
        None => 0.0,
        Some(_) => g("warmth", -40.0, 40.0)?,
    };
    Some(Studio { backdrop: g("backdrop_grey", 40.0, 230.0)?, floor: g("floor_grey", 40.0, 230.0)?, warmth })
}

/// JS Math.round (half up), so tilts match the server's to the tenth.
fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// pitchForHorizon (protocol commons.ts): the pitch (+ up) that puts a flat
/// world's horizon at `horizon` (share from the bottom).
pub fn pitch_for_horizon(fov_h: f64, aspect: f64, horizon: f64) -> f64 {
    let tan_v = (fov_h * std::f64::consts::PI / 360.0).tan() / aspect.max(0.1);
    let p = -js_round(((2.0 * horizon - 1.0) * tan_v).atan().to_degrees() * 10.0) / 10.0;
    if p == 0.0 { 0.0 } else { p } // never -0
}

/// horizonForPitch (protocol commons.ts): where a flat world's horizon sits
/// (share from the bottom, 0..1) for a camera pitched `pitch`.
pub fn horizon_for_pitch(fov_h: f64, aspect: f64, pitch: f64) -> f64 {
    let tan_v = (fov_h * std::f64::consts::PI / 360.0).tan() / aspect.max(0.1);
    js_round(((1.0 - pitch.to_radians().tan() / tan_v) / 2.0).clamp(0.0, 1.0) * 1000.0) / 1000.0
}

const HORIZON_PARTS: [(&[&str], f64); 11] = [
    (&["bottom tenth", "bottom 10th"], 0.1),
    (&["bottom eighth", "bottom 8th"], 0.125),
    (&["bottom seventh", "bottom 7th"], 0.14),
    (&["bottom sixth", "bottom 6th"], 0.167),
    (&["bottom fifth", "bottom 5th"], 0.2),
    (&["bottom quarter"], 0.25),
    (&["bottom third", "lower third"], 0.33),
    (&["upper third", "top third"], 0.667),
    (&["upper quarter", "top quarter"], 0.75),
    (&["near the top", "top fifth"], 0.85),
    (&["middle", "centre", "center", "level"], 0.5),
];

/// Do these horizon words say where the horizon (or the tilt) is? ("hidden
/// by the cliff face, a strip of sky along the top of the frame" doesn't.)
pub fn places_horizon(words: &str) -> bool {
    let w = words.to_lowercase();
    looks_at(&w, "up").is_some() || looks_at(&w, "down").is_some() || percent_of(&w).is_some() || HORIZON_PARTS.iter().any(|(ws, _)| ws.iter().any(|x| w.contains(x)))
}

/// The tilt in aim words: "(tilted|pitched|looks|looking) up|down (at) (about) N deg".
fn aim_tilt(aim: &str) -> Option<f64> {
    let w = aim.to_lowercase();
    for verb in ["tilted ", "pitched ", "looks ", "look ", "looking "] {
        let mut from = 0;
        while let Some(i) = w[from..].find(verb) {
            let rest = &w[from + i + verb.len()..];
            for (dir, sign) in [("up ", 1.0), ("down ", -1.0)] {
                if let Some(mut r) = rest.strip_prefix(dir) {
                    r = r.strip_prefix("at ").unwrap_or(r);
                    r = r.strip_prefix("about ").unwrap_or(r);
                    if let Some((n, len)) = lead_number(r)
                        && r[len..].trim_start().starts_with("deg")
                    {
                        return Some(sign * n);
                    }
                }
            }
            from += i + verb.len();
        }
    }
    None
}

/// The scene framing (fov, horizon, pitch) a catalogue camera gives at one
/// panel's shape: its horizon words where they place it, else the tilt its
/// aim words give (a ground cover: horizon above the frame), as Evani.App's
/// kindRulesOf reads a locked prompt's camera clause.
pub fn camera_framing(camera: &Value, aspect: f64) -> (f64, f64, f64) {
    let fov = camera["fov"].as_f64().filter(|f| (20.0..=150.0).contains(f)).unwrap_or(60.0);
    let words = camera["horizon"].as_str().unwrap_or("");
    if !places_horizon(words)
        && let Some(p) = camera["aim"].as_str().and_then(aim_tilt)
    {
        return (fov, horizon_for_pitch(fov, aspect, p), p);
    }
    match horizon_of(words) {
        Ok(hz) => (fov, hz, pitch_for_horizon(fov, aspect, hz)),
        Err(p) => (fov, horizon_for_pitch(fov, aspect, p), p),
    }
}

/// The number at the start of `s` (`\d+(\.\d+)?`) and its length.
fn lead_number(s: &str) -> Option<(f64, usize)> {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 {
        return None;
    }
    if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    Some((s[..i].parse().ok()?, i))
}

/// The pitch in "looks up/down at (about) N deg".
fn looks_at(w: &str, dir: &str) -> Option<f64> {
    for pre in [format!("looks {dir} at "), format!("look {dir} at ")] {
        let mut from = 0;
        while let Some(i) = w[from..].find(&pre) {
            let mut rest = &w[from + i + pre.len()..];
            if let Some(r) = rest.strip_prefix("about ") {
                rest = r;
            }
            if let Some((n, len)) = lead_number(rest)
                && rest[len..].trim_start().starts_with("deg")
            {
                return Some(n);
            }
            from += i + pre.len();
        }
    }
    None
}

/// horizonOf (protocol commons.ts): a share from the bottom, or Err(pitch) when the words give the pitch.
pub fn horizon_of(words: &str) -> Result<f64, f64> {
    let w = words.to_lowercase();
    if let Some(n) = looks_at(&w, "up") {
        return Err(n);
    }
    if let Some(n) = looks_at(&w, "down") {
        return Err(-n);
    }
    if let Some(h) = percent_of(&w) {
        return Ok(h);
    }
    Ok(HORIZON_PARTS.iter().find(|(ws, _)| ws.iter().any(|x| w.contains(x))).map_or(0.5, |(_, h)| *h))
}

/// The first "N%" in lowercase words, as a share from the bottom (0.02..0.98).
fn percent_of(w: &str) -> Option<f64> {
    for (i, ch) in w.char_indices() {
        if ch != '%' {
            continue;
        }
        let before = w[..i].trim_end();
        let start = before.rfind(|c: char| !(c.is_ascii_digit() || c == '.')).map_or(0, |j| j + 1);
        if let Some((n, len)) = lead_number(&before[start..])
            && len > 0
        {
            return Some((n / 100.0).clamp(0.02, 0.98));
        }
    }
    None
}

fn word_at(s: &str, i: usize, word: &str) -> bool {
    let b = s.as_bytes();
    let ok = |c: u8| !(c.is_ascii_alphanumeric() || c == b'_');
    s[i..].starts_with(word) && (i == 0 || ok(b[i - 1])) && b.get(i + word.len()).is_none_or(|c| ok(*c))
}

fn sun_height(text: &str) -> Option<f64> {
    let t = text.to_lowercase();
    let b = t.as_bytes();
    for (i, _) in t.match_indices("sun") {
        if !word_at(&t, i, "sun") {
            continue;
        }
        let mut j = i + 3;
        while j < b.len() && b[j] != b'.' && b[j] != b';' {
            let prev_ok = !(b[j - 1].is_ascii_alphanumeric() || b[j - 1] == b'_');
            if prev_ok && b[j].is_ascii_digit() {
                let mut k = j;
                while k < b.len() && b[k].is_ascii_digit() {
                    k += 1;
                }
                if k - j <= 2
                    && let Some((n, len)) = lead_number(&t[j..])
                {
                    let rest = t[j + len..].trim_start();
                    let rest = rest.strip_prefix("degrees").or_else(|| rest.strip_prefix("degree")).or_else(|| rest.strip_prefix("deg"));
                    if let Some(r) = rest
                        && r.starts_with(char::is_whitespace)
                        && r.trim_start().starts_with("above the horizon")
                    {
                        return Some(n);
                    }
                }
            }
            j += 1;
        }
    }
    None
}

/// sceneSun (protocol commons.ts): the sun's height when the reference shows the sun and gives it.
pub fn scene_sun(show: &str, time: &str) -> Option<f64> {
    let s = show.to_lowercase();
    if !s.match_indices("the sun").any(|(i, _)| word_at(&s, i, "the sun")) {
        return None;
    }
    sun_height(time).or_else(|| sun_height(show)).filter(|d| (1.0..=89.0).contains(d))
}

/// The scene framing kindRulesOf gives a scene item from its catalogue camera
/// words at the reference's REAL size (`views`: 2 for an overview | inside sheet).
pub fn scene_framing(camera: &Value, show: &str, time: &str, size: &str, views: u32) -> Scene {
    let (w, h) = size_of(size).unwrap_or((1536, 1024));
    let aspect = f64::from(w) / f64::from(h) / f64::from(views.max(1));
    let (fov, horizon, pitch) = camera_framing(camera, aspect);
    Scene { fov, horizon, pitch, eye: 1.7, show: show.to_string(), time: time.to_string() }
}

/// 1536 wide in the reference picture's shape (even height): the item's size.
pub fn shot_size(picture: Option<(u32, u32)>) -> String {
    match picture {
        Some((w, h)) if w > 0 && h > 0 => format!("1536x{}", ((1536.0 * f64::from(h) / f64::from(w) / 2.0) + 0.5).floor() as u32 * 2),
        _ => "1536x1024".to_string(),
    }
}

/// A PNG's or JPEG's pixel size from its header.
pub fn picture_size(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() > 24 && b.starts_with(b"\x89PNG") {
        let be = |i: usize| u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        return Some((be(16), be(20)));
    }
    if b.len() < 4 || b[0] != 0xff || b[1] != 0xd8 {
        return None;
    }
    let mut i = 2;
    while i + 9 < b.len() {
        if b[i] != 0xff {
            return None;
        }
        let m = b[i + 1];
        if (0xc0..=0xcf).contains(&m) && m != 0xc4 && m != 0xc8 && m != 0xcc {
            let be16 = |j: usize| u32::from(u16::from_be_bytes([b[j], b[j + 1]]));
            return Some((be16(i + 7), be16(i + 5)));
        }
        i += 2 + usize::from(u16::from_be_bytes([b[i + 2], b[i + 3]]));
    }
    None
}

/// The item's shot from Evani.app's card (`shot`: the server's own values),
/// else this checkout's catalogue (what the server was seeded from).
/// `card`: the tab's item file `{ judged_as?, ref_class?, reference_views?, shot? }`.
pub fn item_shot(root: &Path, asset: &str, category: &str, framing: &str, card: Option<&Value>) -> ItemShot {
    if let Some(s) = card.and_then(|c| c.get("shot")).filter(|s| s.is_object()) {
        let scene = s["scene"].as_object().map(|o| Scene {
            fov: o.get("fov").and_then(Value::as_f64).unwrap_or(60.0),
            horizon: o.get("horizon").and_then(Value::as_f64).unwrap_or(0.5),
            pitch: o.get("pitch").and_then(Value::as_f64).unwrap_or(0.0),
            eye: o.get("eye").and_then(Value::as_f64).unwrap_or(1.7),
            show: o.get("show").and_then(Value::as_str).unwrap_or("").to_string(),
            time: o.get("time").and_then(Value::as_str).unwrap_or("").to_string(),
        });
        return ItemShot {
            framing: framing.to_string(),
            camera: if framing == "object" { read_camera(&s["camera"]) } else { None },
            studio: if framing == "object" { read_studio(&s["studio"]) } else { None },
            size: s["size"].as_str().filter(|z| size_of(z).is_some()).unwrap_or("1536x1024").to_string(),
            scene: if framing == "scene" { scene } else { None },
        };
    }
    let read = |p: &str| std::fs::read_to_string(root.join(p)).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or(Value::Null);
    let refs = read("catalog/procedural/references.json");
    let rc = read("catalog/procedural/ref_classes.json");
    let entry = &refs["assets"][asset];
    // The reference picture's real shape: ref_classes.json ref_sizes (measured: the website's locked
    // picture, else the bundled one), else the bundled picture's header.
    let measured = rc["ref_sizes"][asset]["size"].as_str().and_then(size_of);
    let pic = measured.or_else(|| entry["reference"].as_str().and_then(|f| std::fs::read(root.join("apps/material-view/assets").join(f)).ok()).and_then(|b| picture_size(&b)));
    let size = shot_size(pic);
    let mut shot = ItemShot { framing: framing.to_string(), camera: None, studio: None, size, scene: None };
    if framing == "object" {
        shot.camera = read_camera(&entry["camera"]);
        shot.studio = read_studio(&entry["studio"]);
    } else if framing == "scene" {
        let (ce, ae) = (&rc["categories"][category], &rc["assets"][asset]);
        let cat_views = if ae["views"].as_array().is_some_and(|v| v.len() == 2) { 2 } else { 1 };
        let views = card.map_or(cat_views, |c| match c["reference_views"].as_u64() {
            Some(2) => 2,
            Some(1) => 1,
            _ => cat_views,
        });
        let mut cam = ce["camera"].as_object().cloned().unwrap_or_default();
        cam.extend(ae["camera"].as_object().cloned().unwrap_or_default());
        // A two-view inside panel's own horizon words where they place the horizon (the server reads its
        // locked prompt's player clause first), and its own fov.
        let vf = &ae["view_frame"]["player-inside"];
        if views == 2 {
            if let Some(h) = vf["horizon"].as_str().filter(|h| places_horizon(h)) {
                cam.insert("horizon".into(), Value::from(h));
            }
            if let Some(f) = vf["fov"].as_f64() {
                cam.insert("fov".into(), Value::from(f));
            }
        }
        let words = |k: &str| ae[k].as_str().or(ce[k].as_str()).unwrap_or("").trim().to_string();
        shot.scene = Some(scene_framing(&Value::Object(cam), &words("show"), &words("time"), &shot.size, views));
    }
    shot
}

// ---- setupProblemForItem ----

fn yaw_gap(a: f64, b: f64) -> f64 {
    ((((a - b) % 360.0) + 540.0) % 360.0 - 180.0).abs()
}

fn f1(x: f64) -> String {
    format!("{}", js_round(x * 10.0) / 10.0)
}

/// setupProblemForItem: why this (already read) set-up doesn't fit the item.
pub fn problem_for_item(s: &Value, item: &ItemShot) -> Option<Problem> {
    let size = s["size"].as_str().and_then(size_of)?;
    let isz = size_of(&item.size).unwrap_or((1536, 1024));
    let aspect = |(w, h): (u32, u32)| f64::from(w) / f64::from(h);
    if (aspect(size) / aspect(isz) - 1.0).abs() > 0.02 {
        return Some(p("size", format!("`size` {}x{} is another shape than the item's reference ({}): the server shoots the reference's shape (within 2%)", size.0, size.1, item.size)));
    }
    if item.framing == "behaviour" {
        return None;
    }
    let c = &s["camera"];
    let rig = c["rig"].as_str().unwrap_or("");
    let kind = s["backdrop"]["kind"].as_str().unwrap_or("");
    let off = |f: &str, got: f64, r: f64, unit: &str, tol: &str| p(f, format!("`{f}` is {}{unit}, but the item's reference is shot at {}{unit} (allowed {tol}): the server refuses a set-up further from its reference", f1(got), f1(r)));
    let g = |o: &Value, k: &str| o[k].as_f64();
    if item.framing == "object" {
        if rig != "orbit" {
            return Some(p("camera.rig", "`camera.rig` is the player's camera, but Evani.app judges this item as an object: a studio still on the orbit camera"));
        }
        if kind != "sweep" {
            return Some(p("backdrop.kind", "`backdrop.kind` puts the object on the sky or a staging, but its reference is a studio still on the grey studio sweep"));
        }
        if let Some(r) = &item.camera {
            let yaw = g(c, "yaw_deg").unwrap_or(0.0);
            if yaw_gap(yaw, r.yaw) > 10.0 {
                return Some(off("camera.yaw_deg", yaw, r.yaw, "°", "±10°"));
            }
            let pitch = g(c, "pitch_deg").unwrap_or(0.0);
            if (pitch - r.pitch).abs() > 5.0 {
                return Some(off("camera.pitch_deg", pitch, r.pitch, "°", "±5°"));
            }
            let d = g(c, "dist_scale").unwrap_or(1.0);
            if (d / r.dist).max(r.dist / d) > 1.25 {
                return Some(off("camera.dist_scale", d, r.dist, "", "within a factor of 1.25"));
            }
            let aim = g(c, "aim_y").unwrap_or(0.0);
            if (aim - r.aim.unwrap_or(0.0)).abs() > 0.15 {
                return Some(off("camera.aim_y", aim, r.aim.unwrap_or(0.0), "", "±0.15"));
            }
            let lens = g(c, "lens_deg").unwrap_or(50.0);
            if (lens - r.lens.unwrap_or(50.0)).abs() > 5.0 {
                return Some(off("camera.lens_deg", lens, r.lens.unwrap_or(50.0), "°", "±5°"));
            }
            let l = &s["light"];
            let sy = g(l, "sun_yaw_deg").unwrap_or(0.0);
            if yaw_gap(sy, r.sun_yaw) > 30.0 {
                return Some(off("light.sun_yaw_deg", sy, r.sun_yaw, "°", "±30°"));
            }
            let sp = g(l, "sun_pitch_deg").unwrap_or(0.0);
            if (sp - r.sun_pitch).abs() > 10.0 {
                return Some(off("light.sun_pitch_deg", sp, r.sun_pitch, "°", "±10°"));
            }
        }
        let b = &s["backdrop"];
        if let (Some(st), Some(bg), Some(fg)) = (&item.studio, g(b, "backdrop_grey"), g(b, "floor_grey")) {
            if (bg - st.backdrop).abs() > 15.0 {
                return Some(off("backdrop.backdrop_grey", bg, st.backdrop, "", "±15"));
            }
            if (fg - st.floor).abs() > 15.0 {
                return Some(off("backdrop.floor_grey", fg, st.floor, "", "±15"));
            }
            let w = g(b, "warmth").unwrap_or(0.0);
            if (w - st.warmth).abs() > 10.0 {
                return Some(off("backdrop.warmth", w, st.warmth, "", "±10"));
            }
        }
        return None;
    }
    if rig != "player" {
        return Some(p("camera.rig", "`camera.rig` is the orbit camera, but Evani.app judges this item as a scene: from the player's camera, standing in it"));
    }
    if kind == "sweep" {
        return Some(p("backdrop.kind", "`backdrop.kind` puts the scene on the grey studio sweep, but Evani.app judges this item in the open"));
    }
    if let Some(sc) = &item.scene {
        if let Some(fov) = g(c, "fov_deg")
            && (fov - sc.fov).abs() > 5.0
        {
            return Some(off("camera.fov_deg", fov, sc.fov, "°", "±5°"));
        }
        let pitch = g(c, "pitch_deg").unwrap_or(0.0);
        if (pitch - sc.pitch).abs() > 3.0 {
            return Some(off("camera.pitch_deg", pitch, sc.pitch, "°", "±3°"));
        }
        if let Some(eye) = g(c, "eye_m")
            && (eye - sc.eye).abs() > 0.5
        {
            return Some(off("camera.eye_m", eye, sc.eye, " m", "±0.5 m"));
        }
        if let Some(shown) = scene_sun(&sc.show, &sc.time) {
            let sp = g(&s["light"], "sun_pitch_deg").unwrap_or(0.0);
            if (sp - shown).abs() > 5.0 {
                return Some(off("light.sun_pitch_deg", sp, shown, "°", "±5° of the sun its reference shows"));
            }
        }
    }
    None
}

// ---- setupNeeds and what the render app can draw ----

/// setupNeeds: what the render app must draw for this set-up.
pub fn needs(s: &Value, framing: &str) -> Vec<&'static str> {
    if framing == "behaviour" {
        return vec![];
    }
    let mut out = vec![];
    let c = &s["camera"];
    if framing == "object" {
        out.push("staging");
        if s["backdrop"].get("backdrop_grey").is_some() || c.get("aim_y").is_some() || c.get("lens_deg").is_some() {
            out.push("studio");
        }
    } else {
        out.push("player");
    }
    if matches!(s["backdrop"]["kind"].as_str(), Some("isolated" | "skyfield")) {
        out.push("stageSet");
    }
    if s["light"].get("exposure").is_some() {
        out.push("exposure");
    }
    out
}

/// What a render app can draw, from the words in its kit source (the server
/// reads the same words in the build: commonsWorker.ts renderCapabilities).
pub fn capabilities(src: &str) -> Vec<&'static str> {
    let has = |w: &str| src.contains(&format!("kit.proc_field.{w}"));
    let mut out = vec![];
    if has("cam_eye_m") && has("cam_fov_deg") {
        out.push("player");
    }
    if has("staging") {
        out.push("staging");
    }
    if has("studio_backdrop") && has("cam_aim_y") && has("cam_lens_deg") {
        out.push("studio");
    }
    if has("stage_set") {
        out.push("stageSet");
    }
    if has("exposure") {
        out.push("exposure");
    }
    out
}

fn need_words(n: &str) -> &'static str {
    match n {
        "staging" => "the grey studio sweep",
        "studio" => "the studio's own greys and the camera's aim and lens",
        "player" => "the player's camera",
        "stageSet" => "its open-air staging (kit.proc_field.stage_set)",
        _ => "its exposure (kit.proc_field.exposure)",
    }
}

/// missingNeeds: the refusal when the render app at `engine` can't draw the set-up.
pub fn missing(needs: &[&str], caps: &[&str], engine: &str) -> Option<String> {
    let miss: Vec<&str> = needs.iter().filter(|n| !caps.contains(n)).map(|n| need_words(n)).collect();
    (!miss.is_empty()).then(|| {
        format!(
            "commons export refused (scene set-up): it asks for {}, which the server's render app at engine commit {} can't draw, so the server couldn't shoot it as it was made. Shoot and pack the round on an engine commit whose render app draws it.",
            miss.join(" and "),
            &engine[..12.min(engine.len())]
        )
    })
}

/// The render app's kit source at `engine` (every .rs file of the kit).
pub fn kit_source_at(root: &Path, engine: &str) -> String {
    let Ok(out) = std::process::Command::new("git").arg("-C").arg(root).args(["ls-tree", "--name-only", engine, &format!("{KIT_SRC}/")]).output() else { return String::new() };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|f| f.ends_with(".rs"))
        .filter_map(|f| crate::commons::git_show_pub(root, engine, f))
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .collect::<Vec<_>>()
        .join("\n")
}

// ---- The record and the export's check ----

/// What the export needs to check a record.
pub struct Check<'a> {
    pub asset: &'a str,
    /// The SHA-256 of the view-0 picture the package carries (its source file).
    pub picture_sha256: Option<&'a str>,
    /// How Evani.app judges the item (`--judged-as`), else the export's own framing.
    pub judged_as: &'a str,
    pub item: &'a ItemShot,
    pub caps: &'a [&'a str],
    pub engine: &'a str,
}

/// The set-up to write as `staging.setup` and the framing, or the refusal.
pub fn checked(record: &Value, k: &Check) -> Result<(Value, String), String> {
    let refuse = |why: String| Err(format!("commons export refused (scene set-up): {why}"));
    if record["format"].as_str() != Some(RECORD_FORMAT) {
        return refuse(format!("--setup is not a set-up record (format {RECORD_FORMAT}, written by tools/studio/scene-setup.mjs shoot beside the round picture); never write one by hand"));
    }
    if record["app"].as_str() != Some(RENDER_APP) {
        return refuse(format!("the record says the round was shot in {}, not the server's render app {RENDER_APP}: a dev scene can't be set up by the server; shoot a new round with tools/studio/scene-setup.mjs", record["app"].as_str().unwrap_or("?")));
    }
    if record["asset"].as_str() != Some(k.asset) {
        return refuse(format!("the record is for {}, not {}", record["asset"].as_str().unwrap_or("?"), k.asset));
    }
    match (record["picture_sha256"].as_str(), k.picture_sha256) {
        (Some(a), Some(b)) if a == b => {}
        (_, None) => return refuse("a set-up needs the round's view-0 picture (--picture) it was recorded with".into()),
        _ => return refuse("the record belongs to another picture than the view-0 --picture (its picture_sha256 differs): pack the picture the record was shot with, or shoot again".into()),
    }
    let s = &record["setup"];
    if let Err(e) = read_scene_setup(s) {
        return refuse(format!("staging.setup {}: {} (the server's readSceneSetup refuses it)", e.field, e.why));
    }
    let made_as = match s["camera"]["rig"].as_str() {
        Some("orbit") => "object",
        _ => "scene",
    };
    let framing = if k.judged_as == "behaviour" { "behaviour" } else { made_as };
    if framing != k.judged_as {
        let w = |x: &str| match x {
            "object" => "an object (a studio still on the orbit camera)",
            "scene" => "a scene (from the player's camera)",
            _ => "a behaviour (its test scene)",
        };
        return refuse(format!("staging.framing: the round was shot as {}, but Evani.app judges this item as {}, so the server would refuse it. Shoot a new round as {}.", w(framing), w(k.judged_as), w(k.judged_as)));
    }
    if let Some(e) = problem_for_item(s, k.item) {
        return refuse(format!("staging.setup {}: {}", e.field, e.why));
    }
    if let Some(m) = missing(&needs(s, framing), k.caps, k.engine) {
        return Err(m);
    }
    Ok((s.clone(), framing.to_string()))
}

/// The record's lines for the export's report.
pub fn summary(setup: &Value) -> String {
    let c = &setup["camera"];
    let b = &setup["backdrop"];
    let l = &setup["light"];
    format!(
        "scene set-up: {} camera yaw {} pitch {}; backdrop {}; sun {}/{}; {} (staging.setup v1, the round's own view 0)",
        c["rig"].as_str().unwrap_or("?"),
        c["yaw_deg"],
        c["pitch_deg"],
        b["kind"].as_str().unwrap_or("?"),
        l["sun_yaw_deg"],
        l["sun_pitch_deg"],
        setup["size"].as_str().unwrap_or("?")
    )
}

/// A plain object from dotted `set`/`del` edits on a base (the fixture's cases).
#[cfg(test)]
pub fn build_case(base: &Value, set: &Value, del: &Value) -> Value {
    let mut s = base.clone();
    for (path, v) in set.as_object().into_iter().flatten() {
        let ks: Vec<&str> = path.split('.').collect();
        let mut o = &mut s;
        for k in &ks[..ks.len() - 1] {
            o = &mut o[*k];
        }
        o[ks[ks.len() - 1]] = v.clone();
    }
    for path in del.as_array().into_iter().flatten().filter_map(Value::as_str) {
        let ks: Vec<&str> = path.split('.').collect();
        let mut o = &mut s;
        for k in &ks[..ks.len() - 1] {
            o = &mut o[*k];
        }
        if let Some(m) = o.as_object_mut() {
            m.remove(ks[ks.len() - 1]);
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A project file, read when the test runs (not include_str!: the engine pack carries tools/xtask, not
    /// tools/studio or the examples, so a compile-time include of them would break its build).
    fn project_file(rel: &str) -> String {
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)).unwrap()
    }

    fn fixture() -> Value {
        serde_json::from_str(&project_file("tools/studio/scene-setup-cases.json")).unwrap()
    }

    fn item_of(v: &Value) -> ItemShot {
        let sc = v["scene"].as_object().map(|o| Scene {
            fov: o["fov"].as_f64().unwrap(),
            horizon: o["horizon"].as_f64().unwrap(),
            pitch: o["pitch"].as_f64().unwrap(),
            eye: o["eye"].as_f64().unwrap(),
            show: o["show"].as_str().unwrap_or("").into(),
            time: o["time"].as_str().unwrap_or("").into(),
        });
        ItemShot { framing: v["framing"].as_str().unwrap().into(), camera: read_camera(&v["camera"]), studio: read_studio(&v["studio"]), size: v["size"].as_str().unwrap().into(), scene: sc }
    }

    #[test]
    fn every_read_case_matches_the_servers_verdict() {
        let f = fixture();
        let mut n = 0;
        for c in f["read"].as_array().unwrap() {
            let s = build_case(&f["bases"][c["base"].as_str().unwrap()], &c["set"], &c["del"]);
            let got = read_scene_setup(&s).err().map(|e| e.field);
            assert_eq!(got.as_deref(), c["field"].as_str(), "{}", c["name"]);
            n += 1;
        }
        assert!(n >= 50, "{n} read cases");
    }

    #[test]
    fn every_item_case_matches_the_servers_verdict() {
        let f = fixture();
        for c in f["item"].as_array().unwrap() {
            let s = build_case(&f["bases"][c["base"].as_str().unwrap()], &c["set"], &c["del"]);
            assert_eq!(read_scene_setup(&s), Ok(()), "{}: a valid set-up", c["name"]);
            let it = item_of(&f["items"][c["item"].as_str().unwrap()]);
            let got = problem_for_item(&s, &it).map(|e| e.field);
            assert_eq!(got.as_deref(), c["field"].as_str(), "{}", c["name"]);
        }
    }

    #[test]
    fn every_needs_case_matches_the_server() {
        let f = fixture();
        for c in f["needs"].as_array().unwrap() {
            let s = build_case(&f["bases"][c["base"].as_str().unwrap()], &c["set"], &c["del"]);
            let want: Vec<&str> = c["needs"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
            assert_eq!(needs(&s, c["framing"].as_str().unwrap()), want, "{}", c["name"]);
        }
    }

    #[test]
    fn the_scene_tilt_uses_the_references_real_size() {
        // Sun and moon discs: 1536x864 -> 13.9 (live); the seed's 1536x1024 trap gave 16.3.
        let cam = json!({ "fov": 60, "horizon": "low in the frame, about 12% up from the bottom, a thin dark strip" });
        assert_eq!(scene_framing(&cam, "", "", "1536x864", 1).pitch, 13.9);
        assert_eq!(scene_framing(&cam, "", "", "1536x1024", 1).pitch, 16.3);
        // The live website cameras (2026-11-14), each from Evani.App's own pitchForHorizon.
        assert_eq!(pitch_for_horizon(75.0, 1536.0 / 864.0, 0.14), 17.3, "Volumetric clouds");
        assert_eq!(pitch_for_horizon(90.0, 1536.0 / 864.0, 0.1), 24.2, "Sky dome");
        assert_eq!(pitch_for_horizon(60.0, 1536.0 / 886.0, 0.74), -9.1, "Flat terrain and Shorelines");
        assert_eq!(pitch_for_horizon(60.0, 1536.0 / 512.0 / 2.0, 0.667), -7.3, "Rolling hills, two views");
        assert_eq!(pitch_for_horizon(60.0, 1536.0 / 886.0, 0.5), 0.0, "Distance fog");
        assert_eq!(pitch_for_horizon(90.0, 1536.0 / 1024.0, 0.1), 28.1, "the dome at the 3:2 default would be off");
        assert_eq!(horizon_of("along the bottom fifth, a strip of open ground"), Ok(0.2));
        assert_eq!(horizon_of("below the frame: the camera looks up at about 45 degrees"), Err(45.0));
        assert_eq!(horizon_of("the camera looks down at 20 deg"), Err(-20.0));
        assert_eq!(horizon_of("near the middle"), Ok(0.5));
        assert_eq!(horizon_of(""), Ok(0.5));
        assert_eq!(shot_size(Some((1920, 1080))), "1536x864");
        assert_eq!(shot_size(None), "1536x1024");
    }

    /// Every live scene item (the website's own read, pinned): the card's shot wins; without it the
    /// catalogue gives the live fov / horizon / pitch at the locked picture's real shape (ref_sizes).
    /// The website stores 1536x1024 for every two-view item but Rolling hills: there the fallback's
    /// tilt is the same words at the real panel shape, and the five held items take their measured
    /// horizon. The 14.5 / 18.6 / -6.3 an earlier Evani.App seed gave are never reached.
    #[test]
    fn the_catalogue_reproduces_every_live_scene_item() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let live: Value = serde_json::from_str(&project_file("tools/studio/commons-tab-test/fixtures/live-scene-items.json")).unwrap();
        let held = [("terrain-terraced-landscapes", 0.58, -3.5), ("water-lakes", 0.63, -5.7), ("water-rivers", 0.65, -9.8), ("roads-road-intersections", 0.56, -4.0), ("roads-roundabouts", 0.6, -4.4)];
        let mut exact = 0;
        for x in live["items"].as_array().unwrap() {
            let asset = x["asset"].as_str().unwrap();
            let category = asset.split('-').next().unwrap();
            let sc = &x["shot"]["scene"];
            let (fov, hz, pitch) = (sc["fov"].as_f64().unwrap(), sc["horizon"].as_f64().unwrap(), sc["pitch"].as_f64().unwrap());
            let card = json!({ "reference_views": x["reference_views"], "shot": x["shot"] });
            let c = item_shot(&root, asset, category, "scene", Some(&card)).scene.unwrap();
            assert_eq!((c.fov, c.horizon, c.pitch), (fov, hz, pitch), "{asset}: the card's own numbers");
            let fb = item_shot(&root, asset, category, "scene", None);
            let s = fb.scene.unwrap();
            let (w, h) = size_of(&fb.size).unwrap();
            let views = x["reference_views"].as_f64().unwrap();
            assert_eq!(s.fov, fov, "{asset}: fov");
            if let Some((_, hh, hp)) = held.iter().find(|(a, _, _)| *a == asset) {
                assert_eq!((s.horizon, s.pitch), (*hh, *hp), "{asset}: its real picture's horizon at its real panel shape");
            } else {
                assert_eq!(s.horizon, hz, "{asset}: horizon");
                if hz < 1.0 {
                    // a horizon in the picture: the tilt that puts it there at the real shape (a ground cover's horizon 1 is
                    // the top edge, clamped: its tilt comes from its aim words, checked against the live value below)
                    assert_eq!(s.pitch, pitch_for_horizon(fov, f64::from(w) / f64::from(h) / views, hz), "{asset}: at the real shape");
                }
                if fb.size == x["shot"]["size"].as_str().unwrap() {
                    assert_eq!(s.pitch, pitch, "{asset}: the live pitch, exactly");
                    exact += 1;
                }
            }
            assert!(![14.5, 18.6, -6.3].contains(&s.pitch), "{asset}: an old seed's wrong tilt");
        }
        assert_eq!(exact, 10, "every one-view item and Rolling hills (Islands: level either way, stored at another shape)");
    }

    #[test]
    fn a_shown_sun_is_read_from_the_references_words() {
        assert_eq!(scene_sun("the sun as a small bright disc", "Golden hour, the sun about 2 degrees above the horizon"), Some(2.0));
        assert_eq!(scene_sun("the sky over open country", "the sun about 2 degrees above the horizon"), None, "not shown");
        assert_eq!(scene_sun("the sun low", "the sun 8.5 deg above the horizon"), Some(8.5));
        assert_eq!(scene_sun("the sun low", "Mid-afternoon. A sun 100 degrees above the horizon"), None);
        assert_eq!(scene_sun("the sun low", "the sun is up. 5 degrees above the horizon"), None, "never across a full stop");
    }

    #[test]
    fn the_catalogue_gives_the_servers_live_values() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let sm = item_shot(&root, "sky-sun-and-moon-discs", "sky", "scene", None);
        let sc = sm.scene.unwrap();
        assert_eq!((sm.size.as_str(), sc.fov, sc.pitch, sc.eye), ("1536x864", 60.0, 13.9, 1.7));
        assert_eq!(scene_sun(&sc.show, &sc.time), Some(2.0));
        let pb = item_shot(&root, "rocks-pebbles", "rocks", "object", None);
        assert!(pb.camera.is_some(), "Pebbles has its reference camera");
        let ap = item_shot(&root, "buildings-apartment-buildings", "buildings", "object", None);
        assert_eq!(ap.camera, None, "Apartment buildings has none: the maker's camera is used as sent");
        // The card's own values win.
        let card = json!({ "shot": { "camera": { "cam_yaw_deg": 30 }, "studio": null, "size": "1536x1024", "scene": null } });
        assert_eq!(item_shot(&root, "buildings-apartment-buildings", "buildings", "object", Some(&card)).camera.map(|c| c.yaw), Some(30.0));
    }

    #[test]
    fn the_render_apps_words_say_what_it_draws() {
        let now = project_file("examples/proc-field/kits/evani-kit-proc-field/src/commons.rs");
        let caps = capabilities(&now);
        for c in ["player", "staging", "studio"] {
            assert!(caps.contains(&c), "{c} in {caps:?}");
        }
        let all = capabilities("kit.proc_field.cam_eye_m kit.proc_field.cam_fov_deg kit.proc_field.staging kit.proc_field.studio_backdrop kit.proc_field.cam_aim_y kit.proc_field.cam_lens_deg kit.proc_field.stage_set kit.proc_field.exposure");
        assert_eq!(all, vec!["player", "staging", "studio", "stageSet", "exposure"]);
        let m = missing(&["player", "stageSet"], &["player"], &"a".repeat(40)).unwrap_or_default();
        assert!(m.contains("refused") && m.contains("open-air staging") && m.contains("aaaaaaaaaaaa"), "{m}");
        assert_eq!(missing(&["staging", "studio"], &all, "x"), None);
    }

    /// The JS side (tools/studio/scene-setup.mjs and field-refused.mjs) on the same cases. Skipped without Node.
    #[test]
    fn the_shoot_tools_tests_pass() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let Ok(out) = std::process::Command::new("node").arg("--test").arg(root.join("tools/studio/scene-setup.test.mjs")).current_dir(&root).output() else {
            eprintln!("node not found: the scene-setup tests were skipped");
            return;
        };
        assert!(out.status.success(), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    }

    fn record(setup: Value, sha: &str) -> Value {
        json!({ "format": RECORD_FORMAT, "app": RENDER_APP, "asset": "buildings-apartment-buildings", "picture": "round1.png", "picture_sha256": sha, "setup": setup })
    }

    #[test]
    fn the_export_check_refuses_naming_the_field() {
        let f = fixture();
        let item = ItemShot { framing: "object".into(), camera: None, studio: None, size: "1536x1024".into(), scene: None };
        let caps = ["player", "staging", "studio"];
        let base = build_case(&f["bases"]["apartment"], &json!({ "size": "1536x1024" }), &json!(["camera.pose"]));
        let k = Check { asset: "buildings-apartment-buildings", picture_sha256: Some("ab"), judged_as: "object", item: &item, caps: &caps, engine: &"e".repeat(40) };
        let (s, fr) = checked(&record(base.clone(), "ab"), &k).unwrap();
        assert_eq!((s, fr.as_str()), (base.clone(), "object"), "written exactly as recorded");
        let err = |r: Value, k: &Check| checked(&r, k).err().unwrap_or_default();
        assert!(err(record(base.clone(), "cd"), &k).contains("another picture"));
        assert!(err(json!({ "format": "x" }), &k).contains("not a set-up record"));
        let mut dev = record(base.clone(), "ab");
        dev["app"] = json!("examples/proc-field/apps/proc-field");
        assert!(err(dev, &k).contains("dev scene"));
        assert!(err(record(build_case(&base, &json!({ "camera.pitch_deg": 120 }), &json!([])), "ab"), &k).contains("staging.setup camera.pitch_deg"));
        let scene = Check { judged_as: "scene", ..k };
        assert!(err(record(base.clone(), "ab"), &scene).contains("staging.framing"), "a round made as an object for an item judged as a scene");
        let old = ["player"];
        let old_k = Check { caps: &old, ..Check { asset: k.asset, picture_sha256: k.picture_sha256, judged_as: "object", item: &item, caps: &caps, engine: k.engine } };
        assert!(err(record(base.clone(), "ab"), &old_k).contains("grey studio sweep"));
        let pebbles = ItemShot { camera: read_camera(&json!({ "cam_yaw_deg": 0, "cam_pitch_deg": 14, "cam_dist_scale": 0.55 })), ..item.clone() };
        let pk = Check { item: &pebbles, ..Check { asset: k.asset, picture_sha256: k.picture_sha256, judged_as: "object", item: &item, caps: &caps, engine: k.engine } };
        assert!(err(record(base, "ab"), &pk).contains("staging.setup camera.yaw_deg"));
    }
}
