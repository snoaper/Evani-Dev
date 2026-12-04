//! `cargo xtask commons recipe apply|check <recipe> --app-dir <app folder>`: a game kept outside the
//! engine gets its pinned blocks and its `evani-commons.lock` in its own folder (docs/EVANI_COMMONS.md
//! "Pinned recipes"). Runs the real binary on a throwaway engine (`EVANI_ENGINE_ROOT`) and a game
//! folder outside it; nothing of the real engine's data is read or written.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code: a failed step is a failed test

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const H_FOG: &str = "aaaaaaaaaa01";
const H_PEB: &str = "aaaaaaaaaa03";

fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn fresh(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("evani-recipe-appdir-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn rec(h: &str) -> serde_json::Value {
    serde_json::json!({ "version": h, "content_hash": format!("sha256:{h}{}", "0".repeat(52)), "source": "fold", "round": null })
}

/// A small engine: two library blocks and the in-engine game `demo`.
fn engine(base: &Path) -> PathBuf {
    let r = base.join("engine");
    put(&r, "Cargo.toml", "[workspace]\nmembers = []\n");
    put(&r, "crates/evani-core/Cargo.toml", "[package]\nname = \"evani-core\"\n");
    put(&r, "catalog/procedural/library.json", r#"{"categories":[
        {"id":"sky","assets":[{"feature":"sky-distance-fog","name":"Distance fog"}]},
        {"id":"rocks","assets":[{"feature":"rocks-pebbles","name":"Pebbles"}]}]}"#);
    put(&r, "catalog/procedural/blocks.json", r#"{"landscapes":{},"planned":{},"needs":{}}"#);
    put(&r, "catalog/materials/materials.json", r#"{"rows":[]}"#);
    put(&r, "crates/evani-procedural-lib/Cargo.toml", "[package]\nname = \"evani-procedural-lib\"\n[features]\ndefault = []\ncat-sky = []\nsky-distance-fog = [\"cat-sky\"]\nrocks-pebbles = []\n");
    let mut local = serde_json::Map::new();
    for (id, h) in [("sky-distance-fog@photoreal", H_FOG), ("rocks-pebbles@photoreal", H_PEB)] {
        local.insert(id.into(), rec(h));
    }
    put(&r, "catalog/procedural/commons.json", &serde_json::to_string_pretty(&serde_json::json!({ "format": "evani-commons-adopted/1", "local": local, "adopted": {} })).unwrap());
    put(&r, "catalog/mechanics/mechanics.json", r#"{"format":"evani-mechanics/1","mechanics":[]}"#);
    put(&r, "tools/evani-commons-tab/mechdata.js", "window.ASMECH = {\"version\":1,\"mechanics\":[]};\n");
    put(&r, "kits/evani-kit-demo/Cargo.toml", "[package]\nname = \"evani-kit-demo\"\n\n[dependencies]\nevani-core.workspace = true\n");
    put(&r, "apps/demo/evani.toml", EVANI_TOML);
    put(&r, "apps/demo/Cargo.toml", &app_cargo("workspace = true"));
    r
}

const EVANI_TOML: &str = "name = \"demo\"\nkit = \"demo\"\nlook = \"photoreal\"\neffects = []\n\n[modules]\nphysics = \"none\"\nlive = true\n\n[playground]\nfree_roam = true\n";

fn app_cargo(lib_dep: &str) -> String {
    format!("[package]\nname = \"evani-demo\"\n\n[features]\ndefault = [\n    \"live\",\n]\nprocedural = [\"dep:evani-procedural-lib\"]\nlive = []\n\n[dependencies]\nevani-procedural-lib = {{ {lib_dep}, optional = true }}\n")
}

/// The game outside the engine: its own workspace (an engine path dependency, as `new-game --app-dir` writes it),
/// the app folder `<base>/game/apps/outside`. Returns (workspace folder, app folder).
fn outside_game(base: &Path, engine: &Path) -> (PathBuf, PathBuf) {
    let ws = base.join("game");
    let eng = engine.to_string_lossy().replace('\\', "/");
    put(&ws, "Cargo.toml", &format!("[workspace]\nmembers = [\"apps/outside\"]\n\n[workspace.dependencies]\nevani-core = {{ path = \"{eng}/crates/evani-core\" }}\n"));
    let app = ws.join("apps/outside");
    put(&app, "evani.toml", &EVANI_TOML.replace("name = \"demo\"", "name = \"outside\""));
    put(&app, "Cargo.toml", &app_cargo(&format!("path = \"{eng}/crates/evani-procedural-lib\"")).replace("evani-demo", "evani-outside"));
    (ws, app)
}

fn write_recipe(at: &Path) -> PathBuf {
    let blocks: Vec<serde_json::Value> = [("sky-distance-fog@photoreal", H_FOG), ("rocks-pebbles@photoreal", H_PEB)]
        .iter()
        .map(|(id, h)| serde_json::json!({ "id": id, "name": id, "kind": "model", "category": "Test", "approved": format!("{id}#{h}"), "engine": false }))
        .collect();
    let p = at.join("recipe.json");
    put(at, "recipe.json", &serde_json::json!({ "format": "evani-recipe/1", "note": "", "name": "Outside game", "saved_at": null, "updated_at": "2026-11-28T10:00:00Z", "blocks": blocks }).to_string());
    p
}

fn xtask(engine: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_evani-xtask")).args(args).env("EVANI_ENGINE_ROOT", engine).output().unwrap()
}

fn said(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

#[test]
fn a_game_outside_the_engine_applies_and_checks_its_recipe_with_app_dir() {
    let base = fresh("outside");
    let eng = engine(&base);
    let (ws, app) = outside_game(&base, &eng);
    let recipe = write_recipe(&base);
    let (recipe_s, app_s) = (recipe.to_string_lossy().into_owned(), app.to_string_lossy().into_owned());

    // Apply: the pins land in the game's own files, the lock in the game's own workspace.
    let o = xtask(&eng, &["commons", "recipe", "apply", &recipe_s, "--app-dir", &app_s]);
    assert!(o.status.success(), "recipe apply --app-dir failed:\n{}", said(&o));
    let toml = std::fs::read_to_string(app.join("evani.toml")).unwrap();
    assert!(toml.contains("procedural = [\"sky-distance-fog\", \"rocks-pebbles\"]"), "{toml}");
    assert!(ws.join("evani-commons.lock").is_file(), "the lock is in the outside game's folder");
    assert!(!eng.join("evani-commons.lock").exists() && !eng.join("apps/demo/evani-commons.lock").exists(), "nothing is written into the engine");

    // Check: the same folder, clean; and the `=` spelling the other commands take reads the same.
    for spelling in [vec!["--app-dir", app_s.as_str()], vec![]] {
        let eq = format!("--app-dir={app_s}");
        let mut args = vec!["commons", "recipe", "check"];
        if spelling.is_empty() {
            args.push(&eq);
        } else {
            args.extend(spelling);
        }
        let o = xtask(&eng, &args);
        assert!(o.status.success(), "recipe check {args:?} failed:\n{}", said(&o));
        assert!(said(&o).contains("1 game(s) with a recipe or lock, 0 problem(s)"), "{}", said(&o));
    }

    // Applying again changes nothing (twice is once).
    let before = std::fs::read(ws.join("evani-commons.lock")).unwrap();
    let o = xtask(&eng, &["commons", "recipe", "apply", &recipe_s, "--app-dir", &app_s]);
    assert!(o.status.success(), "{}", said(&o));
    assert_eq!(std::fs::read(ws.join("evani-commons.lock")).unwrap(), before);
}

#[test]
fn the_in_engine_form_still_works_and_other_commons_commands_still_refuse_app_dir() {
    let base = fresh("inengine");
    let eng = engine(&base);
    let (ws, app) = outside_game(&base, &eng);
    let recipe = write_recipe(&base);
    let (recipe_s, app_s) = (recipe.to_string_lossy().into_owned(), app.to_string_lossy().into_owned());

    let o = xtask(&eng, &["commons", "recipe", "apply", &recipe_s, "demo"]);
    assert!(o.status.success(), "in-engine apply failed:\n{}", said(&o));
    assert!(eng.join("apps/demo/evani-commons.lock").is_file());
    assert!(!ws.join("evani-commons.lock").exists(), "the outside game is untouched by the in-engine form");
    let o = xtask(&eng, &["commons", "recipe", "check", "demo"]);
    assert!(o.status.success(), "in-engine check failed:\n{}", said(&o));

    // Nothing else in `commons` accepts --app-dir by accident.
    for args in [
        vec!["commons", "status", "--app-dir", &app_s],
        vec!["commons", "fold", "--round", "x.json", "--app-dir", &app_s],
        vec!["commons", "pack", "--round", "x.json", "--app-dir", &app_s],
        vec!["commons", "import", "somewhere", "--app-dir", &app_s],
        vec!["commons", "own-copy", "--app-dir", &app_s],
        vec!["commons", "keep-local", "--app-dir", &app_s],
    ] {
        let o = xtask(&eng, &args);
        assert!(!o.status.success(), "{args:?} must still refuse --app-dir:\n{}", said(&o));
        assert!(said(&o).contains("takes --app-dir only for `commons recipe apply|check"), "{args:?}: {}", said(&o));
    }
}
