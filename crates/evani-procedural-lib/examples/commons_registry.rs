//! One library generator through the registry interface (evani-procedural's
//! `manifest` feature; docs/COMMONS_REGISTRY.md): its code manifest, or one
//! configured, executed and validated run, as one JSON line. Built with only
//! that asset's feature, natively: no render app, browser or GPU.
//!
//!   cargo run -p evani-procedural-lib --example commons_registry --features manifest,<key> -- describe <key>
//!   cargo run -p evani-procedural-lib --example commons_registry --features manifest,<key> -- run <key> [--params '<json object>'] [--style WK24] [--density 1] [--repeat 2]
//!
//!   cargo run -p evani-procedural-lib --example commons_registry --features manifest,<every key> -- describe-all
//!
//! `describe` prints `evani-registry-describe {json}` (`describe-all`: one
//! `evani-registry-describe-all {"blocks":[..]}` line); `run` prints
//! `evani-registry-run {json}` (exit 4 when a setting is refused, with every
//! problem). `--repeat N` runs it N times and says whether every run
//! reproduced the first within the documented tolerance.
//!
//! The generator code it runs is this checkout's (a package's code is checked
//! by `commons verify`'s code rules before it is ever built). The time it
//! prints is the wall clock of this tool, never part of a generation.

use evani_procedural::manifest::{self, CodeManifest, Fingerprint, Objective, Tolerance};
use evani_procedural::spec::{SpecKind, Value};
use evani_procedural::{Path, Registry};
use serde_json::{Map, Value as J, json};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let r = evani_procedural_lib::registry();
    let code = match (args.first().map(String::as_str), args.get(1)) {
        (Some("describe"), Some(key)) => describe(&r, key),
        (Some("describe-all"), _) => describe_all(&r),
        (Some("run"), Some(key)) => run(&r, key, &args[2..]),
        _ => {
            eprintln!("usage: commons_registry describe <key> | run <key> [--params <json>] [--style WK24] [--density 1] [--repeat N]");
            2
        }
    };
    std::process::exit(code);
}

/// An f32 as its shortest JSON number (the canonical form a catalogue snapshot keeps).
fn num(x: f32) -> J {
    serde_json::from_str(&format!("{x:?}")).unwrap_or(J::Null)
}

fn rgb(c: [f32; 3]) -> J {
    J::Array(c.iter().map(|x| num(*x)).collect())
}

fn manifest_json(m: &CodeManifest) -> J {
    let path = match m.path {
        Path::Cpu => json!("cpu"),
        Path::Gpu { host, params } => json!({ "gpu": host, "params": params }),
    };
    let params: Vec<J> = m
        .params
        .iter()
        .map(|p| match p.kind {
            SpecKind::Num { default, min, max, step, unit } => {
                json!({ "name": p.name, "type": "number", "default": num(default), "min": num(min), "max": num(max), "step": num(step), "unit": unit, "whole": manifest::whole(p), "describe": p.describe })
            }
            SpecKind::Color(c) => json!({ "name": p.name, "type": "color", "default": rgb(c), "describe": p.describe }),
        })
        .collect();
    json!({
        "feature": m.feature, "category": m.category, "id": m.id, "name": m.name, "path": path,
        "styles": m.styles, "api": m.api, "params": params, "schema_lines": manifest::schema_lines(&m.params),
    })
}

fn describe(r: &Registry, key: &str) -> i32 {
    match manifest::describe(r, key) {
        Some(m) => {
            println!("evani-registry-describe {}", manifest_json(&m));
            0
        }
        None => {
            eprintln!("commons-registry: `{key}` is not compiled into this build: run it with --features manifest,{key}");
            3
        }
    }
}

/// Every compiled-in generator's manifest, as one line (`cargo xtask commons
/// scene blocks` builds this with every library feature and keeps the line).
fn describe_all(r: &Registry) -> i32 {
    let all: Vec<J> = r.assets().filter_map(|a| manifest::describe(r, &a.info().feature())).map(|m| manifest_json(&m)).collect();
    println!("evani-registry-describe-all {}", json!({ "blocks": all }));
    0
}

fn opt<'a>(args: &'a [String], k: &str) -> Option<&'a str> {
    args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).map(String::as_str)
}

fn objective_json(o: &Objective) -> J {
    json!({
        "module": o.module, "parts": o.parts, "triangles": o.triangles, "vertices": o.vertices,
        "bad_indices": o.bad_indices, "non_finite": o.non_finite, "degenerate": o.degenerate, "bad_normals": o.bad_normals,
        "uv_mismatched_parts": o.uv_mismatched_parts, "uv_non_finite": o.uv_non_finite, "surfaced_parts": o.surfaced_parts,
        "glb_ok": o.glb_ok, "below_ground": o.below_ground, "mesh_bytes": o.mesh_bytes,
        "bounds": o.bounds.map(|(lo, hi)| json!([lo.map(num), hi.map(num)])),
    })
}

fn fingerprint_json(f: &Fingerprint) -> J {
    json!({
        "module": f.module, "triangles": f.triangles, "vertices": f.vertices, "area": f.area, "centroid": f.centroid,
        "bounds": f.bounds.map(|(lo, hi)| json!([lo.map(num), hi.map(num)])),
        "parts": f.parts.iter().map(|p| json!({ "triangles": p.triangles, "vertices": p.vertices, "material": p.material, "surfaced": p.surfaced, "uvs": p.uvs, "area": p.area, "bounds": [p.bounds.0.map(num), p.bounds.1.map(num)] })).collect::<Vec<_>>(),
    })
}

fn run(r: &Registry, key: &str, args: &[String]) -> i32 {
    let Some(m) = manifest::describe(r, key) else {
        eprintln!("commons-registry: `{key}` is not compiled into this build: run it with --features manifest,{key}");
        return 3;
    };
    let given: Map<String, J> = match opt(args, "--params").map(serde_json::from_str::<J>) {
        None => Map::new(),
        Some(Ok(J::Object(o))) => o,
        Some(_) => {
            eprintln!("commons-registry: --params must be one JSON object of settings");
            return 2;
        }
    };
    // Settings as the schema reads them: a number, or a colour [r, g, b].
    let mut set: Vec<(&str, Value)> = Vec::new();
    let mut problems: Vec<J> = Vec::new();
    for (k, v) in &given {
        match v {
            J::Number(n) => set.push((k.as_str(), Value::F32(n.as_f64().unwrap_or(f64::NAN) as f32))),
            J::Array(a) if a.len() == 3 && a.iter().all(J::is_number) => {
                let c: Vec<f32> = a.iter().map(|x| x.as_f64().unwrap_or(f64::NAN) as f32).collect();
                set.push((k.as_str(), Value::Color([c[0], c[1], c[2]])));
            }
            _ => problems.push(json!({ "param": k, "why": "a number or a colour [r, g, b] is needed" })),
        }
    }
    let values = match manifest::configure(&m.params, &set) {
        Ok(v) if problems.is_empty() => v,
        Ok(_) => {
            println!("evani-registry-run {}", json!({ "feature": key, "configured": false, "problems": problems }));
            return 4;
        }
        Err(ps) => {
            problems.extend(ps.into_iter().map(|p| json!({ "param": p.param, "why": p.why })));
            println!("evani-registry-run {}", json!({ "feature": key, "configured": false, "problems": problems }));
            return 4;
        }
    };
    let style = opt(args, "--style").unwrap_or(evani_procedural::REALISM);
    let density = opt(args, "--density").and_then(|d| d.parse::<f32>().ok()).unwrap_or(1.0);
    let repeat = opt(args, "--repeat").and_then(|n| n.parse::<u32>().ok()).unwrap_or(1).clamp(1, 10);
    let started = std::time::Instant::now();
    let Some(first) = manifest::execute(r, key, &values, style, density) else {
        eprintln!("commons-registry: `{key}` generated nothing");
        return 3;
    };
    let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
    let print = manifest::fingerprint(&first.output);
    let objective = manifest::check(&first.output);
    let mut differences: Vec<String> = Vec::new();
    for _ in 1..repeat {
        if let Err(d) = manifest::reproduce(r, key, &values, style, density, &print, Tolerance::STRUCTURAL) {
            differences.extend(d);
        }
    }
    let used: Map<String, J> = m
        .params
        .iter()
        .map(|p| {
            let v = match values.get(p.name) {
                Some(Value::F32(x)) => num(x),
                Some(Value::Color(c)) => rgb(c),
                None => J::Null,
            };
            (p.name.to_string(), v)
        })
        .collect();
    println!(
        "evani-registry-run {}",
        json!({
            "feature": key, "configured": true, "api": m.api, "values": used, "style": first.style, "fallback": first.fallback,
            "seed": first.seed, "density": num(first.density), "objective": objective_json(&objective), "fingerprint": fingerprint_json(&print),
            "repeats": repeat, "reproduced": differences.is_empty(), "differences": differences,
            "tolerance": { "name": "structural/1", "counts": "exact", "length": Tolerance::STRUCTURAL.length, "area": Tolerance::STRUCTURAL.area },
            "generation_ms": elapsed_ms, "timing": "this tool's wall clock, never part of the generation",
        })
    );
    0
}
