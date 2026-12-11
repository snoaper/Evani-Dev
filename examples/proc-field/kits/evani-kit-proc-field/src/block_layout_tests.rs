//! The guard on how a block is registered (2026-12-04): a block in a scene
//! slot lives in its own file (its `// evani-block` lines, read by build.rs),
//! never in lib.rs, so independent Evani.commons rounds adding different
//! blocks never edit the same line and never conflict when they fold
//! (docs/ASSET_STUDIO_GUIDE.md "Where a new block is registered").

use std::path::{Path, PathBuf};

/// The features lib.rs may name: the kit's own scenes and switches, one per
/// line. A new block never goes here; it registers itself in its own file.
const LIB_RS_FEATURES: &[&str] = &[
    "canyon",
    "clouds",
    "commons",
    "community",
    "cone",
    "cube",
    "facet",
    // The scene builds' free-fly camera (scenefly.rs): a switch, not a block.
    "fly",
    "fogstage",
    "granite",
    "gskydome",
    "mountain",
    "npc",
    "oak",
    "oaktree",
    "office",
    "pebbles",
    "procedural",
    "river",
    "shore",
    "skydome",
    "sunmoon",
    "wall",
];

/// The slots build.rs knows; a slot's own scene keeps its place in lib.rs.
const SLOTS: &[&str] = &["oaktree", "pebbles", "shore", "office", "mountain"];

/// The Cargo.toml files every round adds its feature block to: git keeps both
/// sides' new blocks there (`merge=union`) instead of stopping on them.
const UNION_MANIFESTS: &[&str] = &[
    "examples/proc-field/apps/proc-field/Cargo.toml",
    "examples/proc-field/kits/evani-kit-proc-field/Cargo.toml",
    "crates/evani-procedural-lib/Cargo.toml",
];

fn src() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// Every `feature = "<name>"` a text names.
fn features(text: &str) -> Vec<String> {
    text.split("feature = \"")
        .skip(1)
        .filter_map(|s| s.split('"').next())
        .map(String::from)
        .collect()
}

/// (module, feature) of every file with `// evani-block` lines.
fn blocks() -> Vec<(String, String)> {
    let tag = ["// evani-block", " feature: "].concat();
    let mut out = vec![];
    for e in std::fs::read_dir(src()).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_none_or(|x| x != "rs") {
            continue;
        }
        let text = std::fs::read_to_string(&p).unwrap();
        if let Some(f) = text
            .lines()
            .find_map(|l| l.trim_end().strip_prefix(tag.as_str()))
        {
            out.push((
                p.file_stem().unwrap().to_string_lossy().into_owned(),
                f.trim().to_string(),
            ));
        }
    }
    out
}

#[test]
fn lib_rs_names_no_new_feature() {
    let lib = std::fs::read_to_string(src().join("lib.rs")).unwrap();
    let mut extra: Vec<String> = features(&lib)
        .into_iter()
        .filter(|f| !LIB_RS_FEATURES.contains(&f.as_str()))
        .collect();
    extra.sort();
    extra.dedup();
    assert!(
        extra.is_empty(),
        "lib.rs names {extra:?}: a block is never registered in lib.rs, whose shared lines every round would edit. Give its own file \
         `// evani-block slot: <slot> <column number x 100>` and `// evani-block feature: <feature>` lines instead \
         (build.rs; docs/ASSET_STUDIO_GUIDE.md \"Where a new block is registered\")"
    );
}

#[test]
fn a_block_is_declared_only_in_its_own_file() {
    let lib = std::fs::read_to_string(src().join("lib.rs")).unwrap();
    let blocks = blocks();
    assert!(blocks.len() >= 63, "build.rs reads {} blocks", blocks.len());
    for (module, feature) in &blocks {
        assert!(
            !lib.lines().any(|l| l.trim() == format!("pub mod {module};")
                || l.trim() == format!("mod {module};")),
            "lib.rs declares {module}, whose own file registers it"
        );
        assert!(
            SLOTS.contains(&feature.as_str()) || !LIB_RS_FEATURES.contains(&feature.as_str()),
            "{feature} is a block's feature and cannot be one lib.rs names"
        );
    }
}

#[test]
fn the_round_manifests_merge_both_sides_new_blocks() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let attrs = std::fs::read_to_string(root.join(".gitattributes")).unwrap_or_default();
    for m in UNION_MANIFESTS {
        assert!(
            attrs
                .lines()
                .any(|l| l.split_whitespace().collect::<Vec<_>>() == [*m, "merge=union"]),
            ".gitattributes has no `{m} merge=union`"
        );
    }
}
