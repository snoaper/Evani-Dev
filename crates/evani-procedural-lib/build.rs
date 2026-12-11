//! Registers the library's blocks from their own files, so rounds that add
//! different blocks never edit the same line of lib.rs (2026-12-04: every
//! round used to append its module, its `MATERIAL_ITEMS` entry and its
//! `material_heap` arm at the same places, so whichever round folded first
//! made every other round's branch conflict; docs/ASSET_STUDIO_GUIDE.md
//! "Where a new block is registered").
//!
//! A `src/<module>.rs` may carry `// evani-block` lines:
//!
//! ```text
//! // evani-block mod: <cfg>                  (its module is declared here, under <cfg>)
//! // evani-block material: <key> <order>     (a catalogue-material item; its feature is <key>)
//! // evani-block seed: <expression>          (its default seed, a `u32`: what studio and Commons captures build)
//! // evani-block heap: <expression>          (its heap: a `Vec<evani_procedural::Part>`, built from `seed`)
//! // evani-block styled: <style> => <expression>  (its heap in art style <style>, an expression such as `"WK16"`;
//!                                            one line per style, read by `material_heap_styled`;
//!                                            `material_heap` stays the photoreal heap)
//! // evani-block voxel: <expression>         (a voxel block: a `const evani_voxel::Block`; needs `mod:`;
//!                                            listed in `VOXEL_BLOCKS`, registered as a `voxel` asset)
//! ```
//!
//! Every block is built to a seed and can be re-seeded (DECISIONS.md "Blocks
//! are built to a seed and can be re-seeded"): the heap and styled expressions
//! build from `seed` (a `u32`, the caller's); `material_heap` passes the
//! item's `seed:` default, `material_heap_seeded` a game's own. An item with
//! no `seed:` line is listed in `SEEDLESS_MATERIAL_ITEMS`, which the crate's
//! `block_seeds` test refuses.
//!
//! The modules lib.rs already declared stay there; a new block's module is a
//! single file (a module declared here cannot find a folder of its own
//! submodules by name: give each `#[path = "<module>/<name>.rs"]`).
//!
//! A voxel block (docs/VOXEL_STYLE.md "Voxel blocks as Evani.commons items")
//! is a file of plain data: its `mod:` line and a `voxel:` line naming its
//! `Block` const; its default seed is in the record.
//!
//! Writes `$OUT_DIR/blocks.rs` (lib.rs includes it): the new modules,
//! `MATERIAL_ITEMS`, `SEEDLESS_MATERIAL_ITEMS`, `material_seed`,
//! `material_heap(_seeded)`, `registered_styled_heap(_seeded)` and
//! `VOXEL_BLOCKS`, in order.

use std::fmt::Write as _;
use std::path::Path;

const TAG: &str = "// evani-block ";

#[derive(Debug, Default)]
struct Block {
    file: String,
    module: String,
    module_cfg: Option<String>,
    material: Option<(String, u32)>,
    heap: Option<String>,
    /// Its default seed (`seed:`), an expression.
    seed: Option<String>,
    /// `(style expression, heap expression)`, one per `styled` line.
    styled: Vec<(String, String)>,
    /// A voxel block's `Block` const (`voxel:`).
    voxel: Option<String>,
}

fn main() {
    let dir = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join("src");
    println!("cargo:rerun-if-changed=src");
    let text = match read(&dir).and_then(|b| generate(&dir, &b)) {
        Ok(t) => t,
        Err(e) => panic!("evani-procedural-lib: {e}"),
    };
    let out = Path::new(&std::env::var("OUT_DIR").unwrap_or_default()).join("blocks.rs");
    if let Err(e) = std::fs::write(&out, text) {
        panic!("evani-procedural-lib: {}: {e}", out.display());
    }
}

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
                "mod" => b.module_cfg = Some(value),
                "heap" => b.heap = Some(value),
                "seed" => b.seed = Some(value),
                "voxel" => b.voxel = Some(value),
                "styled" => {
                    let Some((style, heap)) = value.split_once(" => ") else {
                        return Err(format!("{name}: `styled: <style> => <expression>` (got `{value}`)"));
                    };
                    b.styled.push((style.trim().to_string(), heap.trim().to_string()));
                }
                "material" => {
                    let mut w = value.split_whitespace();
                    let (Some(k), Some(order), None) = (w.next(), w.next(), w.next()) else {
                        return Err(format!("{name}: `material: <key> <order>` (got `{value}`)"));
                    };
                    let order = order
                        .parse()
                        .map_err(|_| format!("{name}: order `{order}` is not a whole number"))?;
                    b.material = Some((k.to_string(), order));
                }
                other => {
                    return Err(format!(
                        "{name}: unknown `evani-block {other}` (mod, material, seed, heap, styled, voxel)"
                    ));
                }
            }
        }
        if any {
            if b.material.is_some() != b.heap.is_some() {
                return Err(format!(
                    "{name}: a material item needs both `material: <key> <order>` and `heap: <expression>`"
                ));
            }
            if !b.styled.is_empty() && b.material.is_none() {
                return Err(format!(
                    "{name}: `styled:` lines belong to a material item: add `material: <key> <order>` and `heap: <expression>`"
                ));
            }
            if b.seed.is_some() && b.material.is_none() {
                return Err(format!(
                    "{name}: a `seed:` line belongs to a material item: add `material: <key> <order>` and `heap: <expression>`"
                ));
            }
            if b.voxel.is_some() && (b.module_cfg.is_none() || b.material.is_some()) {
                return Err(format!(
                    "{name}: a voxel block needs its own `mod: feature = \"voxel-block-<name>\"` line and no `material:` line"
                ));
            }
            blocks.push(b);
        }
    }
    Ok(blocks)
}

fn generate(dir: &Path, blocks: &[Block]) -> Result<String, String> {
    let mut out = String::from(
        "// Generated by evani-procedural-lib's build.rs from the `// evani-block` lines in src/*.rs; edit those.\n\n",
    );
    for b in blocks {
        let Some(cfg) = &b.module_cfg else { continue };
        if dir.join(&b.module).is_dir() {
            return Err(format!(
                "{}: a module declared by `evani-block mod` cannot find src/{}/ by name: declare its submodules with `#[path = \"{}/<name>.rs\"]`",
                b.file, b.module, b.module
            ));
        }
        let _ = writeln!(
            out,
            "#[cfg({cfg})]\n#[path = \"{}\"]\npub mod {};",
            b.file, b.module
        );
    }
    let mut items: Vec<(&str, u32, &str, Option<&str>)> = blocks
        .iter()
        .filter_map(|b| {
            Some((
                b.material.as_ref()?.0.as_str(),
                b.material.as_ref()?.1,
                b.heap.as_deref()?,
                b.seed.as_deref(),
            ))
        })
        .collect();
    items.sort_by_key(|(k, order, _, _)| (*order, *k));
    for (i, a) in items.iter().enumerate() {
        if let Some(b) = items[i + 1..].iter().find(|b| b.0 == a.0 || b.1 == a.1) {
            return Err(format!(
                "material items `{}` and `{}` share a key or the order {}: give a new item its column number times 100",
                a.0, b.0, a.1
            ));
        }
    }
    out.push_str(
        "\n/// The catalogue-material items packed by Evani.commons (`material-<name>`: the\n\
         /// heap of a catalogue material, drawn by the proc-field kit, not registered in\n\
         /// [`registry`]): the feature keys compiled into this build.\n\
         pub const MATERIAL_ITEMS: &[&str] = &[\n",
    );
    for (k, _, _, _) in &items {
        let _ = writeln!(out, "    #[cfg(feature = \"{k}\")]\n    \"{k}\",");
    }
    out.push_str(
        "];\n\n\
         /// The material items compiled into this build that name no default seed (no\n\
         /// `// evani-block seed:` line): the crate's `block_seeds` test refuses them.\n\
         pub const SEEDLESS_MATERIAL_ITEMS: &[&str] = &[\n",
    );
    for (k, _, _, seed) in &items {
        if seed.is_none() {
            let _ = writeln!(out, "    #[cfg(feature = \"{k}\")]\n    \"{k}\",");
        }
    }
    out.push_str(
        "];\n\n\
         /// The default seed of material item `key` (its `// evani-block seed:` line): the\n\
         /// seed studio and Evani.commons captures build it to. `None`: no such item in\n\
         /// this build, or one that names no seed.\n\
         #[allow(unused_variables)]\n\
         pub fn material_seed(key: &str) -> Option<u32> {\n",
    );
    for (k, _, _, seed) in &items {
        if let Some(seed) = seed {
            let _ = writeln!(
                out,
                "    #[cfg(feature = \"{k}\")]\n    if key == \"{k}\" {{\n        return Some({seed});\n    }}"
            );
        }
    }
    out.push_str(
        "    None\n}\n\n\
         /// The heap geometry of material item `key` at its default seed ([`material_seed`])\n\
         /// and the mesh density the Evani.commons field uses (the High tier, density 1),\n\
         /// or `None` when `key` is no material item compiled into this build. `commons\n\
         /// stats` counts it.\n\
         pub fn material_heap(key: &str) -> Option<Vec<evani_procedural::Part>> {\n    \
         material_heap_seeded(key, material_seed(key).unwrap_or(0))\n}\n\n\
         /// [`material_heap`] built to the caller's `seed`: a game's own variation in the\n\
         /// same style (at [`material_seed`] it is [`material_heap`], byte for byte).\n\
         #[allow(unused_variables)]\n\
         pub fn material_heap_seeded(key: &str, seed: u32) -> Option<Vec<evani_procedural::Part>> {\n",
    );
    for (k, _, heap, _) in &items {
        let _ = writeln!(
            out,
            "    #[cfg(feature = \"{k}\")]\n    if key == \"{k}\" {{\n        return Some({heap});\n    }}"
        );
    }
    out.push_str("    None\n}\n");
    // The material items' heaps in an art style, tried by `material_heap_styled` after its own arms.
    out.push_str(
        "\n/// A material item's heap in the art style a block's own file names with `// evani-block styled:`,\n\
         /// or `None` (`material_heap_styled` then falls back to [`material_heap`]), at the\n\
         /// item's default seed.\n\
         pub fn registered_styled_heap(key: &str, style: &str) -> Option<Vec<evani_procedural::Part>> {\n    \
         registered_styled_heap_seeded(key, style, material_seed(key).unwrap_or(0))\n}\n\n\
         /// [`registered_styled_heap`] built to the caller's `seed`.\n\
         #[allow(unused_variables)]\n\
         pub fn registered_styled_heap_seeded(key: &str, style: &str, seed: u32) -> Option<Vec<evani_procedural::Part>> {\n",
    );
    for b in blocks {
        let Some((k, _)) = &b.material else { continue };
        for (style, heap) in &b.styled {
            let _ = writeln!(
                out,
                "    #[cfg(feature = \"{k}\")]\n    if key == \"{k}\" && style == {style} {{\n        return Some({heap});\n    }}"
            );
        }
    }
    out.push_str("    None\n}\n");
    // The voxel blocks, each under its module's own cfg.
    out.push_str(
        "\n/// The voxel blocks compiled into this build (`// evani-block voxel:` lines;\n\
         /// docs/VOXEL_STYLE.md \"Voxel blocks as Evani.commons items\"), each registered\n\
         /// as an asset of the `voxel` category by `voxel_blocks::register`.\n\
         #[cfg(feature = \"voxel-blocks\")]\n\
         pub const VOXEL_BLOCKS: &[&evani_voxel::Block] = &[\n",
    );
    for b in blocks {
        let (Some(block), Some(cfg)) = (&b.voxel, &b.module_cfg) else { continue };
        let _ = writeln!(out, "    #[cfg({cfg})]\n    &{block},");
    }
    out.push_str("];\n");
    Ok(out)
}
