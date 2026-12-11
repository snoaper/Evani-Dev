//! Writes (or checks) `catalog/materials/palette_styles.json`, the Materials
//! list of every art style (`evani_procedural_lib::palette_index`).
//!
//!   cargo run -p evani-procedural-lib --example palette_index --features palette-index,<every material-* feature> -- write|check

use evani_procedural_lib::palette_index;
use std::path::Path;

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "check".into());
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(palette_index::PATH);
    let fresh = match palette_index::render() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("palette-index: {e}");
            std::process::exit(3);
        }
    };
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    match mode.as_str() {
        "write" => {
            if old == fresh {
                println!("palette-index: {} is current", palette_index::PATH);
            } else if let Err(e) = std::fs::write(&path, &fresh) {
                eprintln!("palette-index: {}: {e}", path.display());
                std::process::exit(3);
            } else {
                println!("palette-index: wrote {}", palette_index::PATH);
            }
        }
        _ if old == fresh => println!("palette-index: {} is current", palette_index::PATH),
        _ => {
            eprintln!(
                "palette-index: {} is stale: run with `write`",
                palette_index::PATH
            );
            std::process::exit(1);
        }
    }
}
