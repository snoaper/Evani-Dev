//! Each art style's official style reference (Chris, 2026-11-22: "the reverence
//! style image is referenced when making images so that we continue to stay
//! true to the original style and do not drift").
//!
//! Every style WK01..WK24 in `kits/evani-kit-material-view/data/styles.json`
//! carries a `style_ref`: its preview picture on <https://evani.app/styles>,
//! kept byte-identical in `catalog/styles/refs/<id>.webp`, with that file's
//! SHA-256, the page address `https://evani.app/styles#<id>` and the picture's
//! own address. Pictures, Asset Studio and Evani.commons rounds, reviews and
//! preview redos made in a style use it as their image reference
//! (docs/ASSET_STUDIO_GUIDE.md "Style reference"). [`problems`] is the check:
//! a style without one, a missing copy, or a hash or address that is off.

use std::path::Path;

use serde_json::Value;
use sha2::{Digest, Sha256};

pub use crate::playground::Problem;

/// The styles file, from the engine root.
pub const STYLES: &str = "kits/evani-kit-material-view/data/styles.json";
/// Where the reference copies live, from the engine root.
pub const REFS_DIR: &str = "catalog/styles/refs";
/// The public styles page; `#<id>` opens one style.
pub const PAGE: &str = "https://evani.app/styles";
/// The tool that copies the previews in and writes every `style_ref`.
const SYNC: &str = "node tools/style-previews/refs.mjs --write --from <folder with the gallery's web-size <id>.webp pictures>";

fn problem(what: String, fix: String) -> Problem {
    Problem { what, fix }
}

fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Every way the styles' references are off, each with its fix. No styles
/// file (a game's own checkout): nothing to check.
pub fn problems(root: &Path) -> Vec<Problem> {
    let Ok(text) = std::fs::read_to_string(root.join(STYLES)) else { return Vec::new() };
    let v: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => return vec![problem(format!("{STYLES} is not valid JSON: {e}"), "Fix the JSON.".into())],
    };
    let mut out = Vec::new();
    for s in v.get("styles").and_then(Value::as_array).into_iter().flatten() {
        let Some(id) = s.get("id").and_then(Value::as_str) else { continue };
        let image = format!("{REFS_DIR}/{id}.webp");
        let url = format!("{PAGE}#{id}");
        let Some(r) = s.get("style_ref") else {
            out.push(problem(
                format!("style {id} has no style reference (`style_ref` in {STYLES})"),
                format!("Every style needs its preview from {url} as its reference: copy the web-size picture to {image} and write its `style_ref` with `{SYNC}`."),
            ));
            continue;
        };
        let field = |k: &str| r.get(k).and_then(Value::as_str).unwrap_or("");
        if field("image") != image {
            out.push(problem(format!("style {id}: `style_ref.image` is `{}`, expected `{image}`", field("image")), format!("Run `{SYNC}`.")));
        }
        if field("url") != url {
            out.push(problem(format!("style {id}: `style_ref.url` is `{}`, expected `{url}`", field("url")), format!("Run `{SYNC}`.")));
        }
        let Ok(bytes) = std::fs::read(root.join(&image)) else {
            out.push(problem(
                format!("style {id}: its reference picture {image} is missing"),
                format!("Copy the style's web-size preview (the picture {url} shows) to {image}: `{SYNC}`. Never make a new picture to fill the gap."),
            ));
            continue;
        };
        let have = hex(&bytes);
        if have != field("sha256") {
            out.push(problem(
                format!("style {id}: {image} hashes to {have} but `style_ref.sha256` says `{}`", field("sha256")),
                format!("If the preview was redone on purpose (made from the old one as its image reference, then imported to the gallery), run `{SYNC}` in the same commit; otherwise restore {image} from git."),
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("evani-style-refs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join(REFS_DIR)).unwrap();
        std::fs::create_dir_all(d.join("kits/evani-kit-material-view/data")).unwrap();
        d
    }

    fn styles(root: &Path, json: &str) {
        std::fs::write(root.join(STYLES), json).unwrap();
    }

    #[test]
    fn the_engine_styles_all_carry_a_matching_reference() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let p = problems(&root);
        assert!(p.is_empty(), "{:?}", p.iter().map(|p| &p.what).collect::<Vec<_>>());
    }

    #[test]
    fn a_style_without_a_reference_or_with_a_wrong_hash_is_an_error() {
        let root = tmp("bad");
        std::fs::write(root.join(REFS_DIR).join("WK02.webp"), b"picture").unwrap();
        let good = hex(b"picture");
        styles(
            &root,
            &format!(
                r#"{{"styles": [
                {{"id": "WK01"}},
                {{"id": "WK02", "style_ref": {{"image": "catalog/styles/refs/WK02.webp", "sha256": "{good}", "url": "https://evani.app/styles#WK02"}}}},
                {{"id": "WK03", "style_ref": {{"image": "catalog/styles/refs/WK03.webp", "sha256": "{good}", "url": "https://evani.app/styles#WK03"}}}}
            ]}}"#
            ),
        );
        let p = problems(&root);
        assert_eq!(p.len(), 2, "{:?}", p.iter().map(|p| &p.what).collect::<Vec<_>>());
        assert!(p[0].what.contains("WK01") && p[0].what.contains("no style reference"));
        assert!(p[1].what.contains("WK03") && p[1].what.contains("missing"));
        assert!(p.iter().all(|p| p.fix.contains("refs.mjs")));

        std::fs::write(root.join(REFS_DIR).join("WK02.webp"), b"redrawn").unwrap();
        let p = problems(&root);
        assert!(p.iter().any(|p| p.what.contains("WK02") && p.what.contains("hashes to")));
        let _ = std::fs::remove_dir_all(&root);
    }
}
