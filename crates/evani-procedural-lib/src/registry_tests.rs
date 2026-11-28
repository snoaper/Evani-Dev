//! The registry's worked example (docs/COMMONS_REGISTRY.md "The oak"): the
//! photoreal oak (`trees-oak-trees`) through the five standard steps, with
//! only its own feature compiled in (never the whole library):
//!
//!   cargo test -p evani-procedural-lib --features manifest,trees-oak-trees registry_tests
//!
//! and its catalogue entry's `generator` block (catalog/procedural/library.json)
//! held to the code: the parameter snapshot is the code's schema, and each
//! example's counts are what the code makes. When the oak's code changes on
//! purpose, run `cargo xtask commons registry discover --asset trees-oak-trees
//! --live` and update the block (and its `version`) to what it prints.

use evani_procedural::manifest::{self, Tolerance};
use evani_procedural::spec::{SpecKind, Value};
use evani_procedural::{Output, REALISM, Registry};
use serde_json::Value as J;

const LIBRARY: &str = include_str!("../../../catalog/procedural/library.json");
const KEY: &str = "trees-oak-trees";

fn block() -> J {
    let lib: J = serde_json::from_str(LIBRARY).unwrap();
    for c in lib["categories"].as_array().unwrap() {
        for a in c["assets"].as_array().unwrap() {
            if a["feature"] == KEY {
                return a["generator"].clone();
            }
        }
    }
    panic!("{KEY} is not in the catalogue");
}

fn f32_of(v: &J) -> f32 {
    v.as_f64().unwrap() as f32
}

/// A catalogue example's settings as the interface reads them.
fn settings(params: &J) -> Vec<(String, Value)> {
    params
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| match v {
            J::Array(c) => (k.clone(), Value::Color([f32_of(&c[0]), f32_of(&c[1]), f32_of(&c[2])])),
            x => (k.clone(), Value::F32(f32_of(x))),
        })
        .collect()
}

const STALE: &str = "the oak's catalogue block no longer matches its code: if the change is meant, run `cargo xtask commons registry discover --asset trees-oak-trees --live`, put what it prints into the block and raise generator.version";

#[test]
fn the_catalogue_snapshot_is_the_oaks_code_schema() {
    let r = crate::registry();
    let code = manifest::describe(&r, KEY).expect("the oak is compiled in");
    let b = block();
    assert_eq!(b["format"], "evani-generator/1");
    assert_eq!(b["compat"]["api"], manifest::API);
    let snap = b["params"].as_array().unwrap();
    assert_eq!(snap.iter().map(|p| p["name"].as_str().unwrap()).collect::<Vec<_>>(), code.params.iter().map(|p| p.name).collect::<Vec<_>>(), "{STALE}");
    for (s, p) in snap.iter().zip(&code.params) {
        match p.kind {
            SpecKind::Num { default, min, max, step, unit } => {
                assert_eq!(s["type"], "number", "{}: {STALE}", p.name);
                assert_eq!([f32_of(&s["default"]), f32_of(&s["min"]), f32_of(&s["max"]), f32_of(&s["step"])], [default, min, max, step], "{}: {STALE}", p.name);
                assert_eq!((s["unit"].as_str().unwrap(), s["whole"].as_bool().unwrap()), (unit, manifest::whole(p)), "{}: {STALE}", p.name);
            }
            SpecKind::Color(c) => {
                assert_eq!(s["type"], "color", "{}: {STALE}", p.name);
                let d = s["default"].as_array().unwrap();
                assert_eq!([f32_of(&d[0]), f32_of(&d[1]), f32_of(&d[2])], c, "{}: {STALE}", p.name);
            }
        }
        assert_eq!(s["describe"].as_str().unwrap(), p.describe, "{}: {STALE}", p.name);
    }
    // The canonical schema text the registry hashes is the same from both sides.
    let lines: String = snap
        .iter()
        .map(|s| match s["type"].as_str().unwrap() {
            "number" => format!("{}|num|{:?}|{:?}|{:?}|{:?}|{}\n", s["name"].as_str().unwrap(), f32_of(&s["default"]), f32_of(&s["min"]), f32_of(&s["max"]), f32_of(&s["step"]), s["unit"].as_str().unwrap()),
            _ => {
                let d = s["default"].as_array().unwrap();
                format!("{}|color|{:?},{:?},{:?}\n", s["name"].as_str().unwrap(), f32_of(&d[0]), f32_of(&d[1]), f32_of(&d[2]))
            }
        })
        .collect();
    assert_eq!(lines, manifest::schema_lines(&code.params));
}

#[test]
fn the_oak_is_discovered_configured_executed_validated_and_reproduced() {
    let r = crate::registry();
    // 1. Discover: the oak is among the compiled-in generators, a CPU asset of the trees.
    let all = manifest::discover(&r);
    let m = all.iter().find(|m| m.feature == KEY).expect("discovered");
    assert_eq!((m.category, m.id, m.path), ("trees", "oak-trees", evani_procedural::Path::Cpu));
    // 2. Configure: settings outside the schema are refused before anything runs.
    for (bad, why) in [
        (vec![("height", Value::F32(41.0))], "outside its limits"),
        (vec![("height", Value::F32(1.0))], "outside its limits"),
        (vec![("grove", Value::F32(2.5))], "whole number"),
        (vec![("seed", Value::F32(-1.0))], "outside"),
        (vec![("leaves", Value::F32(f32::NAN))], "finite"),
        (vec![("color", Value::Color([0.1, 2.0, 0.1]))], "0..1"),
        (vec![("trunk", Value::F32(1.0))], "no such setting"),
    ] {
        let e = manifest::configure(&m.params, &bad).unwrap_err();
        assert!(e[0].why.contains(why), "{bad:?}: {e:?}");
    }
    let b = block();
    let budget = b["validation"]["triangle_budget"].as_u64().unwrap();
    let max_degenerate = b["validation"]["max_degenerate"].as_f64().unwrap();
    let examples = b["examples"].as_array().unwrap();
    assert!(examples.len() >= 3);
    let mut prints = Vec::new();
    for ex in examples {
        let name = ex["name"].as_str().unwrap();
        let given = settings(&ex["params"]);
        let given: Vec<(&str, Value)> = given.iter().map(|(k, v)| (k.as_str(), *v)).collect();
        let values = manifest::configure(&m.params, &given).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let density = manifest::density_of(ex["quality"].as_str().unwrap(), None).unwrap();
        let style = ex["style"].as_str().unwrap_or(REALISM);
        // 3. Execute.
        let run = manifest::execute(&r, KEY, &values, style, density).unwrap();
        assert!(!run.fallback, "{name}: the oak builds Realism natively");
        assert!(matches!(run.output, Output::Parts(_)));
        // 4. Validate: the objective checks pass under the oak's own limits, and the counts are the catalogue's.
        let o = manifest::check(&run.output);
        let problems = o.problems(max_degenerate, Some(budget));
        assert!(problems.is_empty(), "{name}: {problems:?}");
        assert!(o.glb_ok && o.surfaced_parts == 2, "{name}: both parts are surfaced and write a GLB");
        let expect = &ex["expect"];
        assert_eq!((u64::from(o.parts), o.triangles, o.vertices), (expect["parts"].as_u64().unwrap(), expect["triangles"].as_u64().unwrap(), expect["vertices"].as_u64().unwrap()), "{name}: {STALE}");
        // 5. Reproduce: the same version, settings, seed and quality give the same structure within the documented tolerance.
        let print = manifest::fingerprint(&run.output);
        let again = manifest::reproduce(&r, KEY, &values, style, density, &print, Tolerance::STRUCTURAL).unwrap_or_else(|d| panic!("{name}: {d:?}"));
        assert_eq!(again, print, "{name}: on one build a reproduction is equal, not only close");
        prints.push(print);
    }
    // Another seed is another oak (the seed reaches the output).
    let other = manifest::configure(&m.params, &[("seed", Value::F32(2.0))]).unwrap();
    let o2 = manifest::fingerprint(&manifest::execute(&r, KEY, &other, REALISM, 1.0).unwrap().output);
    assert!(!manifest::compare(&prints[0], &o2, Tolerance::STRUCTURAL).is_empty(), "seed 2 must differ from seed 1");
}

#[test]
fn the_registry_run_is_the_live_params_generation() {
    use evani_core::params::{ParamRegistry, ParamValue};
    let r = crate::registry();
    let mut reg = ParamRegistry::default();
    r.register_params(&mut reg).unwrap();
    reg.set_by_name("procedural.trees.oak_trees.seed", ParamValue::F32(7.0)).unwrap();
    reg.set_by_name("procedural.trees.oak_trees.gnarl", ParamValue::F32(1.0)).unwrap();
    let live = r.generate_at(&reg, KEY, REALISM, 0.7).unwrap();
    let specs = Registry::specs(r.get(KEY).unwrap());
    let v = manifest::configure(&specs, &[("seed", Value::F32(7.0)), ("gnarl", Value::F32(1.0))]).unwrap();
    assert_eq!(manifest::execute(&r, KEY, &v, REALISM, 0.7).unwrap().output, live.output, "a registry run is exactly what a game's live params make");
}
