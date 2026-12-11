//! Registers the dev scene's slot blocks from their own files, so rounds that
//! add different blocks never edit the same line (2026-12-04: every round used
//! to append its feature to the same one-line `not(any(...))` lists in
//! lib.rs, so whichever round folded first made every other round's branch
//! conflict; docs/ASSET_STUDIO_GUIDE.md "Where a new block is registered").
//!
//! Every `src/<module>.rs` that carries `// evani-block` lines is one block in
//! a scene slot (the oak trees', the pebbles', the shoreline's, the office
//! building's or the mountains' scene):
//!
//! ```text
//! // evani-block slot: pebbles 18100     (its slot, and its order in it)
//! // evani-block feature: gkerb          (its own kit feature)
//! // evani-block beats: <feature>, ...   (optional: drawn in their place)
//! // evani-block mod: <cfg>              (optional: when its module compiles; default `feature = "<feature>"`)
//! // evani-block run: <cfg>              (optional: when it is built and drawn)
//! // evani-block draw: <cfg>             (optional: when it is drawn, if not `run`)
//! ```
//!
//! With no `run`, a block is built and drawn when its feature is on and no
//! block before it in its slot is (the slot's own scene, whose feature every
//! block in the slot turns on, apart), as every block before it was: the
//! blocks already there win over a new one. The slot's own scene steps aside
//! for every block without a `run`, and a block steps aside for every block
//! that `beats` it (a block that turns on another's feature to reuse its code
//! and is drawn in its place). The blocks registered before this file existed
//! keep their exact `run` (and `draw`) conditions, moved here unchanged.
//!
//! Writes `$OUT_DIR/blocks.rs` (lib.rs includes it): each block's module
//! declaration, and per slot `build_slot_<slot>` and `draw_slot_<slot>`, which
//! build and draw its blocks in order.

use std::fmt::Write as _;
use std::path::Path;

/// The slots, each named by its own scene's feature (and module).
const SLOTS: &[&str] = &["oaktree", "pebbles", "shore", "office", "mountain"];
const TAG: &str = "// evani-block ";

#[derive(Debug, Default)]
struct Block {
    file: String,
    module: String,
    slot: String,
    order: u32,
    feature: String,
    beats: Vec<String>,
    module_cfg: Option<String>,
    run: Option<String>,
    draw: Option<String>,
}

fn main() {
    let dir = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join("src");
    println!("cargo:rerun-if-changed=src");
    let blocks = match read(&dir) {
        Ok(b) => b,
        Err(e) => panic!("evani-kit-proc-field: {e}"),
    };
    let text = match generate(&blocks) {
        Ok(t) => t,
        Err(e) => panic!("evani-kit-proc-field: {e}"),
    };
    let out = Path::new(&std::env::var("OUT_DIR").unwrap_or_default()).join("blocks.rs");
    if let Err(e) = std::fs::write(&out, text) {
        panic!("evani-kit-proc-field: {}: {e}", out.display());
    }
}

/// Every block in `dir`, sorted by slot then order.
fn read(dir: &Path) -> Result<Vec<Block>, String> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    let mut blocks = vec![];
    for path in files {
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if let Some(b) = parse(&path, &text)? {
            // A module declared from OUT_DIR cannot find a folder of its own
            // submodules by name.
            if dir.join(&b.module).is_dir() {
                return Err(format!(
                    "{}: a block's module cannot find src/{}/ by name: declare its submodules with `#[path = \"{}/<name>.rs\"]`",
                    b.file, b.module, b.module
                ));
            }
            blocks.push(b);
        }
    }
    blocks.sort_by(|a, b| {
        (SLOTS.iter().position(|s| *s == a.slot), a.order, &a.module).cmp(&(
            SLOTS.iter().position(|s| *s == b.slot),
            b.order,
            &b.module,
        ))
    });
    Ok(blocks)
}

/// A file's block, from its `// evani-block` lines (None: it has none).
fn parse(path: &Path, text: &str) -> Result<Option<Block>, String> {
    let name = path.display().to_string().replace('\\', "/");
    let module = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_string();
    let mut b = Block {
        file: name.clone(),
        module,
        ..Block::default()
    };
    let mut any = false;
    for line in text.lines() {
        let Some(rest) = line.trim_end().strip_prefix(TAG) else {
            continue;
        };
        any = true;
        let Some((key, value)) = rest.split_once(':') else {
            return Err(format!("{name}: `{line}` has no `key: value`"));
        };
        let value = value.trim().to_string();
        match key.trim() {
            "slot" => {
                let mut w = value.split_whitespace();
                let (Some(slot), Some(order), None) = (w.next(), w.next(), w.next()) else {
                    return Err(format!("{name}: `slot: <slot> <order>` (got `{value}`)"));
                };
                if !SLOTS.contains(&slot) {
                    return Err(format!(
                        "{name}: slot `{slot}` is none of {}",
                        SLOTS.join(", ")
                    ));
                }
                b.slot = slot.to_string();
                b.order = order
                    .parse()
                    .map_err(|_| format!("{name}: order `{order}` is not a whole number"))?;
            }
            "feature" => b.feature = value,
            "beats" => {
                b.beats = value
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            }
            "mod" => b.module_cfg = Some(value),
            "run" => b.run = Some(value),
            "draw" => b.draw = Some(value),
            other => {
                return Err(format!(
                    "{name}: unknown `evani-block {other}` (slot, feature, beats, mod, run, draw)"
                ));
            }
        }
    }
    if !any {
        return Ok(None);
    }
    if b.slot.is_empty() || b.feature.is_empty() {
        return Err(format!(
            "{name}: a block needs `slot: <slot> <order>` and `feature: <feature>`"
        ));
    }
    Ok(Some(b))
}

fn feat(f: &str) -> String {
    format!("feature = \"{f}\"")
}

/// `all(<cfg>, not(any(<features>)))`, or `<cfg>` when there are none.
fn without(cfg: &str, features: &[&str]) -> String {
    if features.is_empty() {
        return cfg.to_string();
    }
    let list: Vec<String> = features.iter().map(|f| feat(f)).collect();
    format!("all({cfg}, not(any({})))", list.join(", "))
}

fn generate(blocks: &[Block]) -> Result<String, String> {
    for (i, a) in blocks.iter().enumerate() {
        for b in &blocks[i + 1..] {
            if a.module == b.module {
                return Err(format!("two blocks are module `{}`", a.module));
            }
            if a.feature == b.feature {
                return Err(format!(
                    "{} and {} are both feature `{}`",
                    a.file, b.file, a.feature
                ));
            }
            if a.slot == b.slot && a.order == b.order {
                return Err(format!(
                    "{} and {} are both order {} in slot {}: give a new block its column number times 100",
                    a.file, b.file, a.order, a.slot
                ));
            }
        }
        for x in &a.beats {
            if !blocks.iter().any(|b| b.slot == a.slot && b.feature == *x) {
                return Err(format!(
                    "{}: beats `{x}`, which is no block in slot {}",
                    a.file, a.slot
                ));
            }
        }
    }
    let mut out = String::from(
        "// Generated by evani-kit-proc-field's build.rs from the `// evani-block` lines in src/*.rs; edit those.\n\n",
    );
    // When each block is built and drawn.
    let mut run = vec![];
    let mut draw = vec![];
    for (i, b) in blocks.iter().enumerate() {
        let beaten_by: Vec<&str> = blocks
            .iter()
            .filter(|o| o.beats.contains(&b.feature))
            .map(|o| o.feature.as_str())
            .collect();
        let (r, d) = if b.feature == b.slot {
            // The slot's own scene: steps aside for every block without a `run`.
            let newer: Vec<&str> = blocks
                .iter()
                .filter(|o| o.slot == b.slot && o.feature != b.slot && o.run.is_none())
                .map(|o| o.feature.as_str())
                .collect();
            let base = b.run.clone().unwrap_or_else(|| feat(&b.feature));
            let mut all = newer;
            all.extend(&beaten_by);
            (
                without(&base, &all),
                b.draw.as_ref().map(|d| without(d, &all)),
            )
        } else if let Some(r) = &b.run {
            (
                without(r, &beaten_by),
                b.draw.as_ref().map(|d| without(d, &beaten_by)),
            )
        } else {
            let mut earlier: Vec<&str> = blocks[..i]
                .iter()
                .filter(|o| {
                    o.slot == b.slot && o.feature != b.slot && !b.beats.contains(&o.feature)
                })
                .map(|o| o.feature.as_str())
                .collect();
            earlier.extend(&beaten_by);
            (without(&feat(&b.feature), &earlier), None)
        };
        // A call compiles only where its module does: a slot's own scene's
        // `draw` was written inside a draw fn that already required it.
        let m = b.module_cfg.clone().unwrap_or_else(|| feat(&b.feature));
        let guard = |c: String| {
            if c == m || c.starts_with(&format!("all({m}, ")) {
                c
            } else {
                format!("all({m}, {c})")
            }
        };
        draw.push(guard(d.unwrap_or_else(|| r.clone())));
        run.push(guard(r));
    }
    for b in blocks {
        let cfg = b.module_cfg.clone().unwrap_or_else(|| feat(&b.feature));
        let _ = writeln!(
            out,
            "#[cfg({cfg})]\n#[path = \"{}\"]\npub mod {};",
            b.file, b.module
        );
    }
    for slot in SLOTS {
        let _ = writeln!(
            out,
            "\n/// Builds the blocks in the {slot} scene's slot, in order.\n#[allow(dead_code, unused_variables)]\npub(crate) fn build_slot_{slot}(kit: &mut PluginContext) -> Result<(), PluginError> {{"
        );
        for (i, b) in blocks.iter().enumerate().filter(|(_, b)| b.slot == *slot) {
            let _ = writeln!(
                out,
                "    #[cfg({})]\n    {}::build(kit)?;",
                run[i], b.module
            );
        }
        let _ = writeln!(
            out,
            "    Ok(())\n}}\n\n/// Draws the blocks in the {slot} scene's slot, in order.\n#[allow(dead_code, unused_variables)]\npub(crate) fn draw_slot_{slot}(world: &mut World) {{"
        );
        for (i, b) in blocks.iter().enumerate().filter(|(_, b)| b.slot == *slot) {
            let _ = writeln!(
                out,
                "    #[cfg({})]\n    {}::draw(world);",
                draw[i], b.module
            );
        }
        let _ = writeln!(out, "}}");
    }
    Ok(out)
}
