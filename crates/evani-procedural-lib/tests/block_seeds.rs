//! Every block is built to a default seed and can be re-seeded (2026-12-07,
//! the owner; DECISIONS.md "Blocks are built to a seed and can be
//! re-seeded"): each block this build compiles in, built with two different
//! seeds, must give two different outputs, unless `seed_free.txt` lists it
//! with its reason. The Commons fold applies the same rule to what a round
//! brings (`seed_guard`, tools/xtask/src/commons_fold.rs).
//!
//! Run with every block on: `cargo test -p evani-procedural-lib --all-features --test block_seeds`.
//! With fewer features it covers what is on.

use evani_core::params::{ParamRegistry, ParamValue};
use evani_procedural::{DEFAULT_SEED, Output, Part, Path, style::STYLES};

const SEED_FREE: &str = include_str!("../seed_free.txt");
/// The other seed every block is built with.
const OTHER: u32 = DEFAULT_SEED + 1;
/// The mesh density the comparison builds at (the Low tier's: a block's seed
/// is the same at every density, and the builds are quicker).
const DENSITY: f32 = 0.25;
/// Blocks built smaller for the comparison (the same at both seeds): the
/// photoreal NPC line-up's six sculpted bodies took over ten minutes of the
/// test's eleven in a debug build; one person at crowd detail shows the seed.
const SMALLER: &[(&str, &[(&str, f32)])] = &[("humans-full-npc-body-variations", &[("count", 1.0), ("detail", 0.4)])];

/// One block to build at two seeds.
enum Job {
    /// A registered asset in one of its native styles.
    Asset(String, &'static str),
    /// A material item's heap.
    Material(&'static str),
    /// A material item's heap in an art style (when it has one).
    Styled(&'static str, &'static str),
    /// A mix laid in a style (when it has that laying).
    Mix(&'static str, &'static str),
}

impl Job {
    /// `(key, style, whether two seeds give two outputs)`, or `None` for a
    /// style the block has no build in.
    fn run(&self, lib: &evani_procedural::Registry, base: &ParamRegistry, other: &mut ParamRegistry) -> Option<(String, &'static str, bool)> {
        use evani_procedural_lib as l;
        match *self {
            Job::Asset(ref f, style) => {
                let a = lib.get(f)?;
                let prefix = a.info().prefix();
                other.set_by_name(&format!("{prefix}.seed"), ParamValue::F32(OTHER as f32)).unwrap_or_else(|e| panic!("{prefix}.seed: {e:?}"));
                let mut small = ParamRegistry::new();
                if let Some((_, set)) = SMALLER.iter().find(|(k, _)| k == f) {
                    lib.register_params(&mut small).unwrap_or_else(|e| panic!("{f}: register params: {e:?}"));
                    for (name, value) in *set {
                        small.set_by_name(&format!("{prefix}.{name}"), ParamValue::F32(*value)).unwrap_or_else(|e| panic!("{prefix}.{name}: {e:?}"));
                        other.set_by_name(&format!("{prefix}.{name}"), ParamValue::F32(*value)).unwrap_or_else(|e| panic!("{prefix}.{name}: {e:?}"));
                    }
                }
                let base = if SMALLER.iter().any(|(k, _)| k == f) { &small } else { base };
                let (Some(x), Some(y)) = (lib.generate_at(base, f, style, DENSITY), lib.generate_at(other, f, style, DENSITY)) else {
                    panic!("{f} generated nothing in {style}");
                };
                if let Output::Parts(p) = &y.output {
                    assert!(finite(p), "{f}@{style}: seed {OTHER} gives a broken mesh");
                }
                Some((f.clone(), style, !same(&x.output, &y.output)))
            }
            Job::Material(key) => {
                let d = l::material_seed(key)?;
                let (a, b) = (l::material_heap_seeded(key, d)?, l::material_heap_seeded(key, d.wrapping_add(1))?);
                assert!(finite(&b), "{key}: another seed gives a broken mesh");
                Some((key.to_string(), "-", !same_parts(&a, &b)))
            }
            Job::Styled(key, style) => {
                let d = l::material_seed(key)?;
                let a = l::registered_styled_heap_seeded(key, style, d)?;
                let b = l::registered_styled_heap_seeded(key, style, d.wrapping_add(1))?;
                Some((key.to_string(), style, !same_parts(&a, &b)))
            }
            Job::Mix(key, style) => {
                let a = l::mix_parts_seeded(key, Some(style), DEFAULT_SEED)?.ok()?;
                let Some(Ok(b)) = l::mix_parts_seeded(key, Some(style), OTHER) else { panic!("{key}@{style}") };
                Some((key.to_string(), style, !same_parts(&a, &b)))
            }
        }
    }
}

/// `(key, reason)` per line of the seed-free list.
fn seed_free() -> Vec<(String, String)> {
    SEED_FREE
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (k, why) = l.split_once('|').unwrap_or((l, ""));
            (k.trim().to_string(), why.trim().to_string())
        })
        .collect()
}

fn listed(free: &[(String, String)], feature: &str, style: &str) -> bool {
    free.iter().any(|(k, _)| k == feature || *k == format!("{feature}@{style}"))
}

/// Bit-exact equality of two outputs (positions, normals, indices, paint).
fn same_parts(a: &[Part], b: &[Part]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            x.mesh.indices == y.mesh.indices
                && x.mesh.vertices.len() == y.mesh.vertices.len()
                && x.mesh.vertices.iter().zip(&y.mesh.vertices).all(|(p, q)| p.iter().zip(q).all(|(u, v)| u.to_bits() == v.to_bits()))
                && x.color.map(f32::to_bits) == y.color.map(f32::to_bits)
                && format!("{:?}", x.surface) == format!("{:?}", y.surface)
                && x.uvs.len() == y.uvs.len()
                && x.uvs.iter().zip(&y.uvs).all(|(p, q)| p[0].to_bits() == q[0].to_bits() && p[1].to_bits() == q[1].to_bits())
        })
}

fn same(a: &Output, b: &Output) -> bool {
    match (a, b) {
        (Output::Mesh(x), Output::Mesh(y)) => same_parts(&[Part::new(x.clone(), [0.0; 3])], &[Part::new(y.clone(), [0.0; 3])]),
        (Output::Parts(x), Output::Parts(y)) => same_parts(x, y),
        (Output::Module, Output::Module) => true,
        _ => false,
    }
}

fn finite(parts: &[Part]) -> bool {
    parts.iter().all(|p| p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())) && p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()))
}

#[test]
fn the_seed_free_list_gives_a_reason_for_every_entry() {
    let free = seed_free();
    for (k, why) in &free {
        assert!(!k.is_empty() && !k.contains(char::is_whitespace), "seed_free.txt: `{k}` is no block key");
        assert!(why.len() >= 12, "seed_free.txt: `{k}` needs a one-line reason why it has no seed");
    }
    let mut keys: Vec<&String> = free.iter().map(|(k, _)| k).collect();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), free.len(), "seed_free.txt names a block twice");
}

/// Every registered asset (each native style), every material item (each art
/// style it has a heap of) and every mix (each style it is laid in) gives
/// another output at another seed; a block that doesn't is on the seed-free
/// list, and an entry there that does respond is taken off it.
#[test]
fn every_block_responds_to_its_seed() {
    let free = seed_free();
    let mut ignore = Vec::new();
    let mut stale = Vec::new();
    let mut check = |key: &str, style: &str, differs: bool| {
        match (differs, listed(&free, key, style)) {
            (false, false) => ignore.push(format!("{key}@{style}")),
            (true, true) => stale.push(format!("{key}@{style}")),
            _ => {}
        }
    };
    // Every build, on a few threads pulling from one queue (each thread its
    // own registry): every block is built twice, and the slowest dominate.
    let lib = evani_procedural_lib::registry();
    let mut jobs: Vec<Job> = Vec::new();
    for a in lib.assets() {
        let f = a.info().feature();
        if a.info().path != Path::Cpu {
            check(&f, "-", false);
            continue;
        }
        jobs.extend(a.styles().iter().copied().map(|s| Job::Asset(f.clone(), s)));
    }
    for key in evani_procedural_lib::MATERIAL_ITEMS {
        if evani_procedural_lib::material_seed(key).is_some() {
            jobs.push(Job::Material(key));
            jobs.extend(STYLES.iter().copied().map(|s| Job::Styled(key, s)));
        }
    }
    for key in evani_procedural_lib::MIX_ITEMS {
        jobs.extend(STYLES.iter().copied().map(|s| Job::Mix(key, s)));
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, |n| (n.get() / 4).clamp(1, 4));
    let mut results: Vec<(String, &str, bool, f32)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let lib = evani_procedural_lib::registry();
                    let base = ParamRegistry::new();
                    let mut other = ParamRegistry::new();
                    lib.register_params(&mut other).unwrap();
                    let mut out = Vec::new();
                    while let Some(job) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                        let t0 = std::time::Instant::now();
                        let got = job.run(&lib, &base, &mut other);
                        if let Some((key, style, differs)) = got {
                            out.push((key, style, differs, t0.elapsed().as_secs_f32()));
                        }
                    }
                    out
                })
            })
            .collect();
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    for (key, style, differs, _) in &results {
        check(key, style, *differs);
    }
    results.sort_by(|a, b| b.3.total_cmp(&a.3));
    let slowest: Vec<String> = results.iter().take(6).map(|(k, s, _, t)| format!("{k}@{s} {t:.0}s")).collect();
    eprintln!("block_seeds: {} builds on {threads} threads; slowest: {}", results.len(), slowest.join(", "));
    for key in evani_procedural_lib::SEEDLESS_MATERIAL_ITEMS {
        ignore.push(format!("{key} (no `// evani-block seed:` line)"));
    }
    assert!(
        ignore.is_empty(),
        "these blocks ignore the caller's seed (two seeds, one output): {ignore:?}. Fix: build each from the seed it is given (a registered asset: the `seed` its \
         generator receives, never a fixed number, the clock or an unseeded random source; a fixed shape: `let v = &v.varied(PARAMS, s);`; a material item: \
         `// evani-block seed: <default>` and heap lines that pass `seed`), keeping its default-seed output the same. Only a block with truly nothing random \
         in it goes on crates/evani-procedural-lib/seed_free.txt, with its reason (docs/PROCEDURAL.md \"Seeds\")"
    );
    assert!(stale.is_empty(), "these blocks are on seed_free.txt but do respond to their seed: take them off: {stale:?}");
}

/// The default-seed entry points are their seeded ones at the default seed.
#[test]
fn the_default_is_the_seeded_build_at_the_default_seed() {
    for key in evani_procedural_lib::MATERIAL_ITEMS {
        let Some(d) = evani_procedural_lib::material_seed(key) else { continue };
        assert!(same_parts(&evani_procedural_lib::material_heap(key).unwrap(), &evani_procedural_lib::material_heap_seeded(key, d).unwrap()), "{key}");
    }
    for key in evani_procedural_lib::MIX_ITEMS {
        let (Some(Ok(a)), Some(Ok(b))) = (evani_procedural_lib::mix_parts(key, None), evani_procedural_lib::mix_parts_seeded(key, None, DEFAULT_SEED)) else { continue };
        assert!(same_parts(&a, &b), "{key}");
    }
    assert_eq!(evani_procedural::registry::SEED.default_value(), evani_procedural::Value::F32(DEFAULT_SEED as f32));
}
