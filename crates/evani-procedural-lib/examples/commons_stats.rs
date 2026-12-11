//! The mesh stats of one library asset, counted natively: no render app, no
//! browser, no GPU (2026-11-21, the owner: "we run a trust system we do not
//! need to check anything in the server"). It calls the same
//! `Registry::generate` the Evani.commons render app's field calls, at the
//! asset's default values (what the round's code gives: an import never
//! applies `params.json`), at mesh density 1 (the High tier the server's
//! triangle budgets are for), in art style `[style]` (default Cinematic
//! Realism, as the render app's field). A module-drawn asset (one an engine
//! module draws: the sky dome, the grass blades) counts its CPU part only and
//! names its module in `hosts`, as the render app's stats line does.
//!
//! It prints one line in the render app's own format,
//! `evani-field-stats {"triangles", "vertices", "assets", "bbox_min", "bbox_max"[, "hosts"]}`,
//! so `cargo xtask commons stats` (which runs it and writes the file) and
//! `cargo xtask commons export --stats` read it the same way.
//!
//! Built with `compose` and its blocks' features, a composite (an asset the
//! tree links blocks to) also says `"linked": ["<block>", ...]` and
//! `"left_out": [{"block", "why"}]`: what it was assembled from in this build
//! and what it could not use (`cargo xtask commons stats` adds each block's
//! version).
//!
//!   cargo run -p evani-procedural-lib --example commons_stats --features <asset key> -- <asset key> [WK01..WK24]

use evani_core::params::ParamRegistry;

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(feature) = args.next() else {
        eprintln!("usage: cargo run -p evani-procedural-lib --example commons_stats --features <asset key> -- <asset key> [style]");
        std::process::exit(2);
    };
    let given = args.next();
    // A mix (`mix-turf`) is counted as laid in the style its build lays it
    // in when no style is named. Its error leaves by the one exit below.
    let counted = match evani_procedural_lib::mix_parts(&feature, given.as_deref()) {
        Some(laid) => laid.map(|parts| mix_line(&feature, &parts, given.as_deref())),
        None => stats_line(&feature, &given.unwrap_or_else(|| evani_procedural::style::REALISM.to_string())),
    };
    match counted {
        Ok(line) => println!("{line}"),
        Err(why) => {
            eprintln!("commons-stats: {why}");
            std::process::exit(3);
        }
    }
}

fn stats_line(feature: &str, style: &str) -> Result<String, String> {
    // A catalogue-material item (`material-soil-dark-loam`) is a heap the proc-field kit draws, not a registered asset: count its parts.
    #[cfg(feature = "material-needles-pine")]
    if feature == "material-needles-pine" {
        use evani_procedural_lib::pine_needles::gothic;
        if style == gothic::STYLE {
            return Ok(heap_line(&gothic::twig(gothic::SEED, 1.0), style));
        }
    }
    // In the Voxel style dark loam is its block of cubes (column 83).
    // Gothic fresh powder (column 232) is its own drift, as Voxel loam is its block.
    // In the Gothic style (`--style WK16`) oak leaves are the sprig drawn in ink (column 207).
    // Gothic pine bark (column 229) is its upright fragment.
    if let Some(parts) = evani_procedural_lib::material_heap_styled(feature, style)
        .filter(|_| {
            style == "WK08"
                || (style == "WK16"
                    && matches!(feature, "material-snow-fresh-powder" | "material-leaves-oak" | "material-bark-pine"))
        })
    {
        return Ok(heap_line(&parts, style));
    }
    if let Some(parts) = evani_procedural_lib::material_heap(feature) {
        return Ok(heap_line(&parts, style));
    }
    let lib = evani_procedural_lib::registry();
    let asset = lib
        .get(feature)
        .ok_or_else(|| format!("`{feature}` is not compiled into this build: run it with --features {feature}"))?;
    let host = evani_procedural_lib::hosts::host_of(feature, asset.info().path);
    let reg = ParamRegistry::new();
    let g = lib.generate(&reg, feature, style).ok_or_else(|| format!("`{feature}` generated nothing"))?;
    let triangles = u64::from(g.output.triangles());
    let vertices: u64 = g.output.meshes().iter().map(|m| m.vertices.len() as u64).sum();
    let (lo, hi) = g.output.bounds().unwrap_or(([0.0; 3], [0.0; 3]));
    let hosts = host.map_or(String::new(), |h| format!(",\"hosts\":[\"{h}\"]"));
    let style_used = g.style;
    let blocks = linked_part(&lib, &reg, feature, g.output, style);
    Ok(format!(
        "evani-field-stats {{\"triangles\":{triangles},\"vertices\":{vertices},\"assets\":1,\"bbox_min\":[{},{},{}],\"bbox_max\":[{},{},{}]{hosts},\"counted\":\"native\",\"style\":\"{style_used}\"{blocks}}}",
        lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]
    ))
}

/// A composite's blocks (feature `compose`): the asset assembled from its
/// links against this build (`linked::assemble`), as two more fields of the
/// stats line. `linked` names every block the tree gives it that this build
/// holds; `left_out` names each one it could not use, with the engine's own
/// plain reason (a block that isn't compiled in is reported, never faked).
/// Nothing for an asset with no links.
#[cfg(feature = "compose")]
fn linked_part(lib: &evani_procedural::Registry, reg: &ParamRegistry, feature: &str, parent: evani_procedural::Output, style: &str) -> String {
    use evani_procedural::compose::{Graph, Options};
    fn leaves(graph: &'static Graph, id: &str, depth: usize, out: &mut Vec<&'static str>) {
        if depth > 8 {
            return;
        }
        for e in graph.edges(id) {
            if e.block.starts_with("planned:") {
                leaves(graph, e.block, depth + 1, out);
            } else if !out.contains(&e.block) {
                out.push(e.block);
            }
        }
    }
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let mut blocks = Vec::new();
    leaves(evani_procedural_lib::composition().graph, feature, 0, &mut blocks);
    if blocks.is_empty() {
        return String::new();
    }
    let a = evani_procedural_lib::linked::assemble(lib, reg, feature, parent, style, &Options { max_instances: 0, ..Options::default() });
    let left: Vec<(&str, &str)> = a.missing.iter().map(|m| m.split_once(": ").unwrap_or((m.as_str(), ""))).collect();
    let linked: Vec<String> = blocks.iter().filter(|b| !left.iter().any(|(l, _)| l == *b)).map(|b| format!("\"{}\"", esc(b))).collect();
    let left_out: Vec<String> = left.iter().map(|(b, why)| format!("{{\"block\":\"{}\",\"why\":\"{}\"}}", esc(b), esc(why))).collect();
    format!(",\"linked\":[{}],\"left_out\":[{}]", linked.join(","), left_out.join(","))
}

/// A build with no `compose` assembles nothing: the stats line is as it always was.
#[cfg(not(feature = "compose"))]
fn linked_part(_lib: &evani_procedural::Registry, _reg: &ParamRegistry, _feature: &str, _parent: evani_procedural::Output, _style: &str) -> String {
    String::new()
}

/// The stats line of a mix laid from its parts: the laid mesh's triangles and
/// vertices and bounds (a module-drawn part counts no mesh and names its
/// module in `hosts`) and the style (left out: photoreal, the style a mix is
/// laid in when none is named; the voxel turf is counted with `WK08` named).
fn mix_line(key: &str, parts: &[evani_procedural::Part], given: Option<&str>) -> String {
    // A mix's parts are used as their best rounds left them, not as
    // Evani.commons versions, so its line names no `linked` blocks (a list
    // the round's check holds to recorded versions); its module-drawn part
    // is named in `hosts`.
    let (_, host) = evani_procedural_lib::mix_blocks(key).unwrap_or((&[], None));
    let hosts = host.map_or(String::new(), |h| format!(",\"hosts\":[\"{h}\"]"));
    parts_line(parts, given.unwrap_or(evani_procedural::style::REALISM), "native-mix", &hosts)
}

/// The stats line of a material heap: every part's triangles and vertices and
/// the bounds of the parts that have any (the render app's line, `counted` says how).
fn heap_line(parts: &[evani_procedural::Part], style: &str) -> String {
    parts_line(parts, style, "native-heap", "")
}

/// A stats line of laid parts, `counted` as said, `more` fields after the style.
fn parts_line(parts: &[evani_procedural::Part], style: &str, counted: &str, more: &str) -> String {
    let triangles: u64 = parts.iter().map(|p| u64::from(p.mesh.triangles())).sum();
    let vertices: u64 = parts.iter().map(|p| p.mesh.vertices.len() as u64).sum();
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for p in parts.iter().filter(|p| !p.mesh.vertices.is_empty()) {
        let (l, h) = evani_procedural::geo::bounds(&p.mesh);
        for k in 0..3 {
            lo[k] = lo[k].min(l[k]);
            hi[k] = hi[k].max(h[k]);
        }
    }
    if parts.iter().all(|p| p.mesh.vertices.is_empty()) {
        (lo, hi) = ([0.0; 3], [0.0; 3]);
    }
    format!(
        "evani-field-stats {{\"triangles\":{triangles},\"vertices\":{vertices},\"assets\":1,\"bbox_min\":[{},{},{}],\"bbox_max\":[{},{},{}],\"counted\":\"{counted}\",\"style\":\"{style}\"{more}}}",
        lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]
    )
}
