//! The default-seed hash dump: every block this build compiles in, at its
//! default seed, hashed, one line each. It proves a seed change keeps every
//! block's default output byte for byte (docs/PROCEDURAL.md "Seeds"): dump
//! before the change, dump after, compare the two files.
//!
//! ```text
//! EVANI_SEED_HASHES=<file> cargo test -p evani-procedural-lib --all-features --test seed_hashes
//! ```
//!
//! Without `EVANI_SEED_HASHES` it does nothing (the gate's two-seed test is
//! `block_seeds`). Lines: `<kind> <key> <style> <fnv64>`, sorted; kinds are
//! `asset` (a registered CPU asset, per native style), `material` (a material
//! item's heap), `styled` (its heap in an art style, where it differs) and
//! `mix` (a mix laid in a style it has).

use evani_core::params::ParamRegistry;
use evani_procedural::{Output, Part, Path, style::STYLES};

/// FNV-1a, 64 bits: stable across runs and platforms (no std hasher).
struct Fnv(u64);

impl Fnv {
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
    fn bytes(&mut self, b: &[u8]) {
        for x in b {
            self.0 ^= u64::from(*x);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
    fn f32s(&mut self, v: &[f32]) {
        for x in v {
            self.bytes(&x.to_bits().to_le_bytes());
        }
    }
    fn u32s(&mut self, v: &[u32]) {
        for x in v {
            self.bytes(&x.to_le_bytes());
        }
    }
}

fn mesh(h: &mut Fnv, m: &evani_render::mesh::Mesh) {
    h.u32s(&[m.vertices.len() as u32, m.indices.len() as u32]);
    for v in &m.vertices {
        h.f32s(v);
    }
    h.u32s(&m.indices);
}

fn part(h: &mut Fnv, p: &Part) {
    mesh(h, &p.mesh);
    h.f32s(&p.color);
    h.bytes(p.material.as_bytes());
    h.bytes(format!("{:?}", p.surface).as_bytes());
    for uv in &p.uvs {
        h.f32s(uv);
    }
}

/// The hash of a block's whole output.
pub fn parts_hash(parts: &[Part]) -> u64 {
    let mut h = Fnv::new();
    h.u32s(&[parts.len() as u32]);
    for p in parts {
        part(&mut h, p);
    }
    h.0
}

pub fn output_hash(o: &Output) -> u64 {
    match o {
        Output::Mesh(m) => {
            let mut h = Fnv::new();
            h.bytes(b"mesh");
            mesh(&mut h, m);
            h.0
        }
        Output::Parts(p) => parts_hash(p),
        Output::Module => 0,
    }
}

#[test]
fn dump_default_seed_hashes() {
    let Ok(file) = std::env::var("EVANI_SEED_HASHES") else { return };
    let mut lines = Vec::new();
    let lib = evani_procedural_lib::registry();
    let reg = ParamRegistry::new();
    // `EVANI_SEED_ALT=<n>`: also each asset at seed n (`alt` lines), to see which ignore it.
    let alt: Option<f32> = std::env::var("EVANI_SEED_ALT").ok().and_then(|s| s.parse().ok());
    let mut reg_alt = ParamRegistry::new();
    if alt.is_some() {
        lib.register_params(&mut reg_alt).unwrap();
    }
    for a in lib.assets() {
        if a.info().path != Path::Cpu {
            continue;
        }
        let f = a.info().feature();
        if let Some(n) = alt {
            let name = format!("{}.seed", a.info().prefix());
            reg_alt.set_by_name(&name, evani_core::params::ParamValue::F32(n)).unwrap();
        }
        for style in a.styles() {
            if let Some(g) = lib.generate(&reg, &f, style) {
                lines.push(format!("asset {f} {style} {:016x}", output_hash(&g.output)));
            }
            if alt.is_some()
                && let Some(g) = lib.generate(&reg_alt, &f, style)
            {
                lines.push(format!("alt {f} {style} {:016x}", output_hash(&g.output)));
            }
        }
    }
    for key in evani_procedural_lib::MATERIAL_ITEMS {
        let Some(plain) = evani_procedural_lib::material_heap(key) else { continue };
        let ph = parts_hash(&plain);
        lines.push(format!("material {key} - {ph:016x}"));
        for style in STYLES {
            if let Some(s) = evani_procedural_lib::material_heap_styled(key, style) {
                let sh = parts_hash(&s);
                if sh != ph {
                    lines.push(format!("styled {key} {style} {sh:016x}"));
                }
            }
        }
    }
    for key in evani_procedural_lib::MIX_ITEMS {
        if let Some(Ok(p)) = evani_procedural_lib::mix_parts(key, None) {
            lines.push(format!("mix {key} - {:016x}", parts_hash(&p)));
        }
        for style in STYLES {
            if let Some(Ok(p)) = evani_procedural_lib::mix_parts(key, Some(style)) {
                lines.push(format!("mix {key} {style} {:016x}", parts_hash(&p)));
            }
        }
    }
    lines.sort();
    lines.dedup();
    let text = lines.join("\n") + "\n";
    if let Err(e) = std::fs::write(&file, text) {
        panic!("{file}: {e}");
    }
    eprintln!("seed hashes: {} lines to {file}", lines.len());
}
