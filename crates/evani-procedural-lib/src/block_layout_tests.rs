//! The guard on how a block is registered (2026-12-04): a new block's module
//! and its catalogue-material item are registered by `// evani-block` lines in
//! its own file (read by build.rs), never by a line added to lib.rs, so
//! independent Evani.commons rounds adding different blocks never edit the
//! same line and never conflict when they fold (docs/ASSET_STUDIO_GUIDE.md
//! "Where a new block is registered").

/// The modules lib.rs declares itself, one per line. A new block never goes
/// here: its file says `// evani-block mod: feature = "<its feature>"`.
const LIB_RS_MODULES: &[&str] = &[
    "clock",
    "geometry",
    "generated",
    "effects",
    "textures",
    "agriculture",
    "sky",
    "clouds",
    "fog",
    "mist",
    "skydome",
    "sunmoon",
    "water",
    "shore",
    "river",
    "foam",
    "oceans",
    "trees",
    "oak",
    "vegetation",
    "vines",
    "bushes",
    "rocks",
    "pebbles",
    "medium_rocks",
    "medium_rocks_gothic",
    "jagged_rocks",
    "caves",
    "scree",
    "river_rocks",
    "rock_piles",
    "shrubs",
    "shrubs_gothic",
    "hedgerows",
    "moss",
    "moss_gothic",
    "soil",
    "snow",
    "pine_bark",
    "pine_needles",
    "pine_paint",
    "pine",
    "forest",
    "oak_bark",
    "sand",
    "steel_rail",
    "asphalt",
    "concrete_gothic",
    "flagstone",
    "oak_leaves_gothic",
    "packed_dirt",
    "leaf_litter",
    "fine_blocks",
    "turf",
    "stony_scar",
    "alpine_meadow",
    "roads",
    "concrete_road",
    "drain_grate",
    "buildings",
    "architecture",
    "furniture",
    "props",
    "industrial",
    "city",
    "electricity_poles",
    "flower_beds",
    "bollards",
    "vehicles",
    "bicycle",
    "aircraft",
    "boats",
    "humans",
    "clothing",
    "animals",
    "weapons",
    "template",
    "terrain",
    "flat",
    "canyon",
    "mountain",
    "ranges",
    "office",
    "townhouse",
    "townhouse_gothic",
    "shop_gothic",
    "npc",
    "apartment",
    "apartment_gothic",
    "balcony_gothic",
    "wall_gothic",
    "kerb_gothic",
    "castle_gothic",
    "boulders_gothic",
    "column_gothic",
    "wrapped",
    "hosts",
    "tests",
    "realism_tests",
    "blocks_tests",
    "blocks_table",
    "compose_tests",
    "registry_tests",
    "linked",
    "block_layout_tests",
    // The voxel blocks' one shared module (each block is its own file, listed by build.rs).
    "voxel_blocks",
];

#[test]
fn lib_rs_declares_no_new_module() {
    let lib = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs"),
    )
    .unwrap();
    let declared: Vec<&str> = lib
        .lines()
        .filter_map(|l| {
            l.trim()
                .strip_prefix("pub mod ")
                .or_else(|| l.trim().strip_prefix("mod "))
        })
        .filter_map(|r| r.strip_suffix(';'))
        .collect();
    let extra: Vec<&&str> = declared
        .iter()
        .filter(|m| !LIB_RS_MODULES.contains(m))
        .collect();
    assert!(
        extra.is_empty(),
        "lib.rs declares {extra:?}: a block's module is never added to lib.rs, whose shared lines every round would edit. Give its own file \
         `// evani-block mod: feature = \"<its feature>\"` (and, for a catalogue material, `material: <key> <column number x 100>` and `heap: <expression>`) \
         instead (build.rs; docs/ASSET_STUDIO_GUIDE.md \"Where a new block is registered\")"
    );
}

#[test]
fn every_material_item_is_registered_by_its_own_file() {
    assert!(
        lib_rs_text().find("MATERIAL_ITEMS: &[&str] = &[").is_none(),
        "MATERIAL_ITEMS is written by build.rs from each material's own file"
    );
    let mut n = 0;
    for e in
        std::fs::read_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src")).unwrap()
    {
        let text = std::fs::read_to_string(e.unwrap().path()).unwrap_or_default();
        n += text
            .lines()
            .filter(|l| l.starts_with(&["// evani-block", " material: "].concat()))
            .count();
    }
    assert!(n >= 13, "{n} material items registered");
}

/// The catalogue materials whose art-style heap arm still lives in lib.rs's
/// `material_heap_styled` (none since 2026-12-07: the last four moved into
/// their own files when every block took the caller's seed). A block's styled
/// heap is a line `// evani-block styled: <style> => <expression>` in its own
/// file (build.rs writes `registered_styled_heap_seeded`).
const LIB_RS_STYLED_KEYS: &[&str] = &[];

#[test]
fn lib_rs_adds_no_styled_material_arm() {
    let lib = lib_rs_text();
    let start = lib
        .find("pub fn material_heap_styled(")
        .expect("material_heap_styled is in lib.rs");
    // Both the default-seed entry and its seeded body.
    let seeded = lib
        .find("pub fn material_heap_styled_seeded(")
        .expect("material_heap_styled_seeded is in lib.rs");
    let rest = &lib[seeded..];
    let end = seeded + rest.find("\n}").map_or(rest.len(), |e| e + 2);
    let body = &lib[start.min(seeded)..end];
    let extra: Vec<&str> = body
        .split("key == \"")
        .skip(1)
        .filter_map(|s| s.split('"').next())
        .filter(|k| !LIB_RS_STYLED_KEYS.contains(k))
        .collect();
    assert!(
        extra.is_empty(),
        "material_heap_styled in lib.rs has new arms for {extra:?}: a block's heap in an art style is never added to lib.rs. Give its own file \
         `// evani-block styled: <style expression> => <heap expression>` (beside its `material:` and `heap:` lines) instead \
         (build.rs; docs/ASSET_STUDIO_GUIDE.md \"Where a new block is registered\")"
    );
    assert!(
        body.contains("registered_styled_heap_seeded(key, style, seed)"),
        "material_heap_styled must try the blocks' own styled heaps (registered_styled_heap_seeded)"
    );
}

#[test]
fn a_key_no_block_registers_has_no_styled_heap() {
    assert!(crate::registered_styled_heap("material-no-such-block", "WK16").is_none());
    assert!(crate::material_heap_styled("material-no-such-block", "WK16").is_none());
}

fn lib_rs_text() -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs"))
        .unwrap()
}
