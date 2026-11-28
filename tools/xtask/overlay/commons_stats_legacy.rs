//! The triangle counter for a round whose engine is older than 2026-11-21, when
//! `commons_stats` joined the library. `cargo xtask commons export` copies this
//! file, as `crates/evani-procedural-lib/examples/commons_stats.rs`, into the
//! temporary count tree of such a round (never into the round's own branch) and
//! removes it after the count. It changes no asset code: it calls only what the
//! old library already has, the same two things the counter in a new engine
//! calls.
//!
//!  * a registered asset: `Registry::generate` at its default values, mesh
//!    density 1 (the High tier), in the art style given (default Cinematic
//!    Realism);
//!  * a catalogue-material heap (`material-soil-dark-loam`,
//!    `material-snow-fresh-powder`): the library's own `heap(RADIUS, HEIGHT,
//!    seed, 1.0)`, with the seed the proc-field kit draws it with (soil 69,
//!    snow 76), which the new counter's `material_heap` calls too.
//!
//! It prints the render app's own `evani-field-stats {json}` line (`counted` is
//! `native-legacy`), so `commons stats` and `commons export` read it as ever.
//!
//!   cargo run -p evani-procedural-lib --example commons_stats --features <asset key> -- <asset key> [WK01..WK24]

use evani_core::params::ParamRegistry;

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(feature) = args.next() else {
        eprintln!("usage: cargo run -p evani-procedural-lib --example commons_stats --features <asset key> -- <asset key> [style]");
        std::process::exit(2);
    };
    let style = args.next().unwrap_or_else(|| evani_procedural::style::REALISM.to_string());
    match stats_line(&feature, &style) {
        Ok(line) => println!("{line}"),
        Err(why) => {
            eprintln!("commons-stats (legacy): {why}");
            std::process::exit(3);
        }
    }
}

/// The heap of a catalogue-material item at the field's seed and density 1.
#[allow(unused_variables)]
fn heap_of(key: &str) -> Option<Vec<evani_procedural::Part>> {
    #[cfg(feature = "material-soil-dark-loam")]
    if key == "material-soil-dark-loam" {
        return Some(evani_procedural_lib::soil::heap(evani_procedural_lib::soil::RADIUS, evani_procedural_lib::soil::HEIGHT, 69, 1.0));
    }
    #[cfg(feature = "material-snow-fresh-powder")]
    if key == "material-snow-fresh-powder" {
        return Some(evani_procedural_lib::snow::heap(evani_procedural_lib::snow::RADIUS, evani_procedural_lib::snow::HEIGHT, 76, 1.0));
    }
    None
}

fn stats_line(feature: &str, style: &str) -> Result<String, String> {
    if let Some(parts) = heap_of(feature) {
        return Ok(heap_line(&parts, style));
    }
    let lib = evani_procedural_lib::registry();
    lib.get(feature).ok_or_else(|| format!("`{feature}` is not compiled into this build: run it with --features {feature}"))?;
    let reg = ParamRegistry::new();
    let g = lib.generate(&reg, feature, style).ok_or_else(|| format!("`{feature}` generated nothing"))?;
    let triangles = u64::from(g.output.triangles());
    let vertices: u64 = g.output.meshes().iter().map(|m| m.vertices.len() as u64).sum();
    let (lo, hi) = g.output.bounds().unwrap_or(([0.0; 3], [0.0; 3]));
    Ok(format!(
        "evani-field-stats {{\"triangles\":{triangles},\"vertices\":{vertices},\"assets\":1,\"bbox_min\":[{},{},{}],\"bbox_max\":[{},{},{}],\"counted\":\"native-legacy\",\"style\":\"{}\"}}",
        lo[0], lo[1], lo[2], hi[0], hi[1], hi[2], g.style
    ))
}

/// The stats line of a material heap: every part's triangles and vertices and
/// the bounds of the parts that have any.
fn heap_line(parts: &[evani_procedural::Part], style: &str) -> String {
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
        "evani-field-stats {{\"triangles\":{triangles},\"vertices\":{vertices},\"assets\":1,\"bbox_min\":[{},{},{}],\"bbox_max\":[{},{},{}],\"counted\":\"native-legacy-heap\",\"style\":\"{style}\"}}",
        lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]
    )
}
