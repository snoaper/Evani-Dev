//! The staging a round was scored with, carried in its Evani.commons package,
//! and a note when the server's old render app couldn't have drawn it.
//!
//! Why (2026-11-13, Sun and moon discs round 1, sent as cs_zRnI8gFHWyjTRq7f):
//! our reviewer scored the round 94 of 100 on the player-camera sky its
//! column drew, and the server scored 1 of 5 on two flat brown discs. Two
//! causes: the server's render app (examples/proc-field/apps/commons-render)
//! drew no engine module, so a module-drawn asset showed nothing or its CPU
//! stand-in; and Evani.app judged the scene item as a studio object, because
//! it had been seeded with the studio wording (references.json recorded no
//! prompt). Nothing between pack and send saw either.
//!
//! Now the export:
//! - writes `staging` into commons.json: the asset's catalogue class, the
//!   framing the round was scored with (the class, or `object` when its
//!   reference prompt is studio-worded: Evani.App's own rule, kindRulesOf),
//!   the engine module that draws the asset (if any) and the modules the
//!   render app at the round's engine commit draws. The tab compares it with
//!   the item's `judged_as` on Evani.app before a send.
//! - notes (refused until 2026-11-21, when trusted rounds stopped being
//!   rendered on the server) a module-drawn asset whose module the render
//!   app at the engine commit can't draw (evani-procedural-lib `hosts::RENDERABLE_HOSTS` there),
//!   or draws in its picture without the asset too (`hosts::LEFT_OUT_HOSTS`
//!   there, 2026-11-14: the sky was in both pictures, so they matched and the
//!   server refused every sky round as "shows almost nothing of the asset").
//!
//! Which assets are module-drawn is read from this checkout's
//! evani-procedural-lib (wrapped.rs `AssetInfo::gpu`, hosts.rs `MODULE_PARTS`):
//! a fact about the asset, known now. What the render app can draw is read at
//! the round's engine commit.

use std::path::Path;

use serde_json::{Value, json};

/// The studio wording's markers (catalog/procedural/ref_classes.json
/// `flag.studio_markers`; Evani.App's protocol STUDIO_MARKERS, the same three).
pub const STUDIO_MARKERS: [&str; 3] = ["studio photo of", "neutral grey backdrop", "studio-photo-"];

const WRAPPED_RS: &str = "crates/evani-procedural-lib/src/wrapped.rs";
const HOSTS_RS: &str = "crates/evani-procedural-lib/src/hosts.rs";

/// Whether a reference prompt is the studio wording.
pub fn studio_worded(prompt: &str) -> bool {
    let p = prompt.to_lowercase();
    STUDIO_MARKERS.iter().any(|m| p.contains(m))
}

/// The framing a scene or behaviour asset is judged with, given the prompt
/// its reference was made with: its class, or `object` for a studio still.
pub fn framing<'a>(ref_class: &'a str, prompt: &str) -> &'a str {
    if ref_class != "object" && studio_worded(prompt) { "object" } else { ref_class }
}

/// Every string literal on `line`, in order.
pub(crate) fn literals(line: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur: Option<String> = None;
    let mut esc = false;
    for ch in line.chars() {
        match (&mut cur, ch) {
            (Some(s), _) if esc => {
                s.push(ch);
                esc = false;
            }
            (Some(_), '\\') => esc = true,
            (Some(s), '"') => {
                out.push(std::mem::take(s));
                cur = None;
            }
            (Some(s), c) => s.push(c),
            (None, '"') => cur = Some(String::new()),
            (None, _) => {}
        }
    }
    out
}

/// The wrapped assets in a wrapped.rs text: `(feature, host)` from each
/// `AssetInfo::gpu("<category>", "<id>", "<name>", "<host>", ..)`.
pub fn wrapped_hosts(wrapped_rs: &str) -> Vec<(String, String)> {
    wrapped_rs
        .lines()
        .filter(|l| l.contains("AssetInfo::gpu(") && !l.trim_start().starts_with("//"))
        .filter_map(|l| {
            let s = literals(l);
            (s.len() >= 4).then(|| (format!("{}-{}", s[0], s[1]), s[3].clone()))
        })
        .collect()
}

/// The `(feature, host)` pairs of hosts.rs `MODULE_PARTS`.
pub fn module_parts(hosts_rs: &str) -> Vec<(String, String)> {
    let Some(l) = hosts_rs.lines().find(|l| l.trim_start().starts_with("pub const MODULE_PARTS")) else { return vec![] };
    let s = literals(l);
    s.chunks(2).filter(|c| c.len() == 2).map(|c| (c[0].clone(), c[1].clone())).collect()
}

/// hosts.rs `RENDERABLE_HOSTS` (none in an engine from before it).
pub fn renderable_hosts(hosts_rs: Option<&str>) -> Vec<String> {
    hosts_rs.and_then(|t| t.lines().find(|l| l.trim_start().starts_with("pub const RENDERABLE_HOSTS"))).map(literals).unwrap_or_default()
}

/// hosts.rs `LEFT_OUT_HOSTS`: the modules the render app leaves out of its
/// picture without the asset (none in an engine from before it).
pub fn left_out_hosts(hosts_rs: Option<&str>) -> Vec<String> {
    hosts_rs.and_then(|t| t.lines().find(|l| l.trim_start().starts_with("pub const LEFT_OUT_HOSTS"))).map(literals).unwrap_or_default()
}

/// The engine module that draws `feature`, from these two sources.
pub fn host_in(wrapped_rs: &str, hosts_rs: &str, feature: &str) -> Option<String> {
    wrapped_hosts(wrapped_rs).into_iter().chain(module_parts(hosts_rs)).find(|(f, _)| f == feature).map(|(_, h)| h)
}

/// What a package says about how its round was staged.
#[derive(Debug, Clone, PartialEq)]
pub struct Staging {
    pub ref_class: String,
    pub framing: String,
    pub module: Option<String>,
    pub render_hosts: Vec<String>,
    /// The modules the render app at the engine commit leaves out of its
    /// picture without the asset (not written to the package).
    pub left_out: Vec<String>,
}

impl Staging {
    pub fn json(&self) -> Value {
        json!({ "ref_class": self.ref_class, "framing": self.framing, "module": self.module, "render_hosts": self.render_hosts })
    }

    /// A note (never a refusal since 2026-11-21) for a module-drawn asset the
    /// server's render app at the engine commit can't draw, or draws in its
    /// picture without the asset too. The owner: "we run a trust system we do
    /// not need to check anything in the server": only certified rounds are
    /// packed, the server renders nothing and shows the maker's own pictures,
    /// so what its old render app could draw no longer decides anything.
    pub fn render_note(&self, asset: &str, engine: &str) -> Option<String> {
        let m = self.module.as_deref()?;
        let e = &engine[..12.min(engine.len())];
        if self.render_hosts.iter().any(|h| h == m) {
            if self.left_out.iter().any(|h| h == m) {
                return None;
            }
            return Some(format!(
                "staging: `{asset}` is drawn by the engine's {m} module, which the server's old render app at engine commit {e} also drew without the asset; not a refusal: the round is certified and travels with its own pictures, and the server renders nothing"
            ));
        }
        let can = if self.render_hosts.is_empty() { "no module-drawn assets at all".to_string() } else { format!("only the {} module", self.render_hosts.join(", ")) };
        Some(format!(
            "staging: `{asset}` is drawn by the engine's {m} module; the server's old render app at engine commit {e} draws {can}; not a refusal: the round is certified and travels with its own pictures, and the server renders nothing"
        ))
    }
}

/// The staging of `asset` packed at `engine`, scored against a reference
/// made with `prompt` (`ref_class`: the version's library.json class).
pub fn staging_at(root: &Path, engine: &str, asset: &str, ref_class: Option<&str>, prompt: &str) -> Staging {
    let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap_or_default();
    let module = host_in(&read(WRAPPED_RS), &read(HOSTS_RS), asset);
    let at = crate::commons::git_show_pub(root, engine, HOSTS_RS).and_then(|b| String::from_utf8(b).ok());
    let class = ref_class.unwrap_or("object").to_string();
    Staging { framing: framing(&class, prompt).to_string(), ref_class: class, module, render_hosts: renderable_hosts(at.as_deref()), left_out: left_out_hosts(at.as_deref()) }
}

/// The catalogue's problems with references Evani.app is seeded from: every
/// scene or behaviour item with a reference records the wording that made
/// it (`prompt`, with `prompt_sha256` the picture it belongs to) or says it
/// isn't known (`prompt_unknown`), and no recorded wording is the studio's
/// (Evani.app would judge the item as a studio object). `picture_hash` gives
/// the SHA-256 of the referenced file or its published lock. Run over the real
/// catalogue by `the_catalogue_records_every_scene_references_wording` (the
/// xtask tests, so `cargo xtask check --full`).
#[cfg(test)]
pub fn catalogue_problems(library: &Value, references: &Value, picture_hash: &dyn Fn(&str) -> Option<String>) -> Vec<String> {
    let mut class = std::collections::BTreeMap::new();
    for c in library["categories"].as_array().into_iter().flatten() {
        for a in c["assets"].as_array().into_iter().flatten() {
            if let Some(f) = a["feature"].as_str() {
                class.insert(f.to_string(), a["ref_class"].as_str().or(c["ref_class"].as_str()).unwrap_or("object").to_string());
            }
        }
    }
    let mut out = vec![];
    for (item, r) in references["assets"].as_object().into_iter().flatten() {
        let c = class.get(item).map_or("object", String::as_str);
        let Some(file) = r["reference"].as_str() else { continue };
        if c == "object" {
            continue;
        }
        let where_ = format!("catalog/procedural/references.json assets.{item}");
        match (r["prompt"].as_str(), r["prompt_unknown"].as_str()) {
            (Some(p), None) => {
                if p.trim().len() < 40 {
                    out.push(format!("{where_}.prompt: under 40 characters (Evani.app's seed ignores it and uses the studio wording)"));
                }
                if studio_worded(p) {
                    out.push(format!("{where_}.prompt is the studio wording on a {c} item: Evani.app would judge it as a studio object, not from the player's camera"));
                }
                match (r["prompt_sha256"].as_str(), picture_hash(file)) {
                    (Some(s), Some(hash)) if s == hash => {}
                    (Some(_), Some(_)) => out.push(format!("{where_}.prompt_sha256 is not the reference picture's ({file}): the picture changed and its wording wasn't updated")),
                    (None, _) => out.push(format!("{where_}: a prompt needs prompt_sha256 (the picture it was made for)")),
                    (Some(_), None) => out.push(format!("{where_}: its reference picture {file} can't be read")),
                }
            }
            (None, Some(why)) if !why.trim().is_empty() => {}
            (Some(_), Some(_)) => out.push(format!("{where_}: both prompt and prompt_unknown")),
            _ => out.push(format!("{where_}: a {c} item's reference records neither its prompt (with prompt_sha256) nor prompt_unknown; Evani.app would be seeded with the studio wording and judge it as a studio object")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // The public engine does not redistribute the reference pictures. Only a
    // missing file may use its independent lock from the public Commons API.
    // A changed file or a read error must still fail validation.
    fn reference_hash(file: std::io::Result<Vec<u8>>, lock: &Value) -> Option<String> {
        match file {
            Ok(bytes) => Some(crate::commons::sha_hex(&bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let hash = lock["sha256"].as_str()?;
                (hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit())).then(|| hash.to_owned())
            }
            Err(_) => None,
        }
    }

    #[test]
    fn only_a_missing_picture_can_use_its_published_hash() {
        use std::io::ErrorKind::{NotFound, PermissionDenied};
        let hash = crate::commons::sha_hex(b"published");
        let lock = json!({ "sha256": hash });
        assert_eq!(reference_hash(Err(NotFound.into()), &lock).as_ref(), Some(&hash));
        assert_ne!(reference_hash(Ok(b"changed".to_vec()), &lock).as_ref(), Some(&hash));
        assert_eq!(reference_hash(Err(PermissionDenied.into()), &lock), None);
        assert_eq!(reference_hash(Err(NotFound.into()), &Value::Null), None);
        assert_eq!(reference_hash(Err(NotFound.into()), &json!({"sha256":"abc"})), None);
    }

    const WRAPPED: &str = include_str!("../../../crates/evani-procedural-lib/src/wrapped.rs");
    const HOSTS: &str = include_str!("../../../crates/evani-procedural-lib/src/hosts.rs");

    #[test]
    fn module_drawn_assets_are_read_from_the_library_sources() {
        assert_eq!(host_in(WRAPPED, HOSTS, "sky-dynamic-sky-dome").as_deref(), Some("sky"));
        assert_eq!(host_in(WRAPPED, HOSTS, "sky-sun-and-moon-discs").as_deref(), Some("sky"));
        assert_eq!(host_in(WRAPPED, HOSTS, "vegetation-short-grass").as_deref(), Some("grass"));
        assert_eq!(host_in(WRAPPED, HOSTS, "water-oceans").as_deref(), Some("nature"));
        assert_eq!(host_in(WRAPPED, HOSTS, "rocks-pebbles"), None);
        assert_eq!(renderable_hosts(Some(HOSTS)), vec!["sky".to_string()]);
        assert!(renderable_hosts(None).is_empty(), "an engine from before hosts.rs draws no module");
        assert_eq!(left_out_hosts(Some(HOSTS)), vec!["sky".to_string()]);
        assert!(left_out_hosts(Some("pub const RENDERABLE_HOSTS: &[&str] = &[\"sky\"];")).is_empty(), "an engine from before it leaves nothing out");
    }

    #[test]
    fn framing_follows_the_reference_wording() {
        assert_eq!(framing("scene", "Player-camera photo of Sun and moon discs (Sky): ..."), "scene");
        assert_eq!(framing("scene", "Studio photo of Sun and moon discs (Sky, weather and atmosphere), whole object in frame"), "object");
        assert_eq!(framing("object", "Studio photo of Pebbles"), "object");
        assert_eq!(framing("behaviour", "Photoreal sheet of four frames"), "behaviour");
    }

    #[test]
    fn a_module_drawn_asset_the_render_app_cant_draw_is_only_noted() {
        let st = |module: Option<&str>, hosts: &[&str]| Staging { ref_class: "scene".into(), framing: "scene".into(), module: module.map(String::from), render_hosts: hosts.iter().map(|s| s.to_string()).collect(), left_out: hosts.iter().map(|s| s.to_string()).collect() };
        let e = "fbc77e77b2029e627f7c57815d141ca914258832";
        let old = st(Some("sky"), &[]).render_note("sky-sun-and-moon-discs", e).unwrap_or_default();
        assert!(old.contains("not a refusal") && old.contains("fbc77e77b202") && old.contains("no module-drawn assets"), "{old}");
        // Column 82 (Short grass, 2026-11-21): the grass module is noted, never refused.
        let grass = st(Some("grass"), &["sky"]).render_note("vegetation-short-grass", e).unwrap_or_default();
        assert!(grass.contains("only the sky module") && grass.contains("not a refusal") && !grass.contains("refused"), "{grass}");
        assert_eq!(st(Some("sky"), &["sky"]).render_note("sky-sun-and-moon-discs", e), None);
        assert_eq!(st(None, &[]).render_note("rocks-pebbles", e), None, "a CPU asset has no note");
        let mut both = st(Some("sky"), &["sky"]);
        both.left_out.clear();
        let p = both.render_note("sky-sun-and-moon-discs", e).unwrap_or_default();
        assert!(p.contains("not a refusal") && p.contains("without the asset"), "{p}");
        let j = st(Some("sky"), &["sky"]).json();
        assert_eq!(j["framing"], "scene");
        assert_eq!(j["module"], "sky");
    }

    /// The catalogue as it is: every scene and behaviour reference records
    /// its wording (for the picture it belongs to) or says it isn't known.
    #[test]
    fn the_catalogue_records_every_scene_references_wording() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let lib: Value = serde_json::from_str(include_str!("../../../catalog/procedural/library.json")).unwrap();
        let refs: Value = serde_json::from_str(include_str!("../../../catalog/procedural/references.json")).unwrap();
        let assets = root.join("apps/material-view/assets");
        let index: Value = serde_json::from_slice(&std::fs::read(assets.join("proc-refs/index.json")).unwrap()).unwrap();
        let read = |f: &str| reference_hash(std::fs::read(assets.join(f)), &index["references"][f]);
        let p = catalogue_problems(&lib, &refs, &read);
        assert!(p.is_empty(), "{}", p.join("\n"));
        // The sun and moon discs: their player-camera wording, not the studio's.
        let d = &refs["assets"]["sky-sun-and-moon-discs"];
        assert!(d["prompt"].as_str().is_some_and(|s| s.starts_with("Player-camera photo of Sun and moon discs")));
    }

    #[test]
    fn the_catalogue_check_catches_each_gap() {
        let lib = json!({ "categories": [{ "id": "sky", "ref_class": "scene", "assets": [{ "feature": "sky-a" }, { "feature": "sky-b", "ref_class": "object" }] }] });
        let pic = |_: &str| reference_hash(Ok(b"picture".to_vec()), &Value::Null);
        let sha = crate::commons::sha_hex(b"picture");
        let case = |r: Value| catalogue_problems(&lib, &json!({ "assets": { "sky-a": r } }), &pic);
        assert!(case(json!({ "reference": "a.jpg" }))[0].contains("neither its prompt"));
        assert!(case(json!({ "reference": "a.jpg", "prompt": "Studio photo of the sky (Sky), whole object in frame, three-quarter view", "prompt_sha256": sha }))[0].contains("studio wording"));
        assert!(case(json!({ "reference": "a.jpg", "prompt": "Player-camera photo of the sky over open country at noon", "prompt_sha256": "0".repeat(64) }))[0].contains("picture changed"));
        assert!(case(json!({ "reference": "a.jpg", "prompt": "Player-camera photo of the sky over open country at noon", "prompt_sha256": sha })).is_empty());
        assert!(case(json!({ "reference": "a.jpg", "prompt_unknown": "none in the project" })).is_empty());
        // An object item needs nothing.
        assert!(catalogue_problems(&lib, &json!({ "assets": { "sky-b": { "reference": "b.jpg" } } }), &pic).is_empty());
    }
}
