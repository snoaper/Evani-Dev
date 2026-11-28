//! The stone umbrella feature (`recipe-stone-all`, 2026-11-25): viewer apps
//! that must draw every library item (Evani.commons' render app, the material
//! view, the proc-field rock scenes) enable this one feature, so a new stone
//! piece never needs an app's Cargo.toml edited. These checks keep the list
//! from drifting: a stone piece feature that exists in the crate but is not
//! in the umbrella fails here, with the line to add.
//! docs/materials/SHADER_BUDGET.md "Adding a piece".
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)] // test code

use evani_material_recipes::shader::ALL_PIECES;

const UMBRELLA: &str = "recipe-stone-all";

/// The crate's own `[features]` table as `(name, the text of its list)`.
fn features() -> Vec<(String, String)> {
    let text = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .expect("Cargo.toml readable")
        .replace("\r\n", "\n");
    let start = text.find("\n[features]\n").expect("a [features] table") + "\n[features]\n".len();
    let table = &text[start..];
    let table = &table[..table.find("\n[").unwrap_or(table.len())];
    let mut out: Vec<(String, String)> = Vec::new();
    let mut open: Option<(String, String)> = None;
    for line in table.lines() {
        let code = line.split('#').next().unwrap_or("");
        if let Some((n, mut body)) = open.take() {
            body.push_str(code);
            if code.contains(']') {
                out.push((n, body));
            } else {
                open = Some((n, body));
            }
            continue;
        }
        let Some((name, rest)) = code.split_once('=') else { continue };
        let name = name.trim().to_string();
        if rest.contains(']') {
            out.push((name, rest.to_string()));
        } else {
            open = Some((name, rest.to_string()));
        }
    }
    out
}

/// The features a feature's list turns on (quoted names, `dep:` and `crate/feature` entries kept as written).
fn members(body: &str) -> Vec<String> {
    body.split('"').skip(1).step_by(2).map(str::to_string).collect()
}

#[test]
fn the_umbrella_lists_every_stone_piece_feature() {
    let feats = features();
    let (_, umbrella) = feats.iter().find(|(n, _)| n == UMBRELLA).unwrap_or_else(|| panic!("the crate has no `{UMBRELLA}` feature"));
    let listed = members(umbrella);
    assert!(listed.iter().any(|m| m == "recipe-stone"), "`{UMBRELLA}` turns on `recipe-stone` itself");
    // Every `recipe-stone-<piece>` feature the crate has is in the umbrella.
    for (name, _) in &feats {
        if name.starts_with("recipe-stone-") && name != UMBRELLA {
            assert!(
                listed.contains(name),
                "`{name}` is a stone piece feature but `{UMBRELLA}` in crates/evani-material-recipes/Cargo.toml does not list it: add `\"{name}\",` to its list"
            );
        }
    }
    // Every stone piece that is a part of its own has its feature, and so is in the umbrella.
    for p in ALL_PIECES.iter().filter(|p| p.code == 6) {
        if let Some(part) = p.part {
            let want = format!("recipe-{part}");
            assert!(feats.iter().any(|(n, _)| *n == want), "stone piece `{}` is the part `{part}` but the crate has no `{want}` feature", p.name);
            assert!(listed.contains(&want), "stone piece `{}` (part `{part}`): add `\"{want}\",` to `{UMBRELLA}` in crates/evani-material-recipes/Cargo.toml", p.name);
        }
    }
    // The umbrella names nothing that does not exist.
    for m in &listed {
        assert!(feats.iter().any(|(n, _)| n == m), "`{UMBRELLA}` lists `{m}`, which is not a feature of the crate");
        assert!(m == "recipe-stone" || m.starts_with("recipe-stone-"), "`{UMBRELLA}` lists `{m}`: only stone features belong in it");
    }
}

#[test]
fn the_umbrella_is_never_on_by_default() {
    let feats = features();
    let (_, default) = feats.iter().find(|(n, _)| n == "default").expect("a default feature");
    assert!(members(default).is_empty(), "no feature is on by default: {default}");
    for (name, body) in &feats {
        if name != UMBRELLA {
            assert!(!members(body).iter().any(|m| m == UMBRELLA), "`{name}` turns on `{UMBRELLA}`: it is for viewer apps only, never for a game's feature");
        }
    }
}

/// With the umbrella on, every stone piece is compiled in.
#[cfg(feature = "recipe-stone-all")]
#[test]
fn with_the_umbrella_every_stone_piece_is_compiled() {
    let compiled: Vec<u8> = evani_material_recipes::shader::PIECES.iter().filter(|p| p.code == 6).map(|p| p.id).collect();
    let all: Vec<u8> = ALL_PIECES.iter().filter(|p| p.code == 6).map(|p| p.id).collect();
    assert_eq!(compiled, all, "`{UMBRELLA}` must compile in every stone piece");
}
