//! Tests for `cargo xtask commons` (Evani.commons packages). Each test makes
//! its own small git repository in the system temp folder: a base commit
//! (the engine) and a column round on a branch.

use super::*;
use std::cell::Cell;

fn git_ok() -> bool {
    Command::new("git")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

fn run(dir: &Path, args: &[&str]) {
    let o = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
}

fn git_out(dir: &Path, args: &[&str]) -> String {
    let o = Command::new("git").arg("-C").arg(dir).args(args).output().unwrap();
    assert!(o.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("evani-commons-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn rocks(changed: &[(usize, &str)]) -> String {
    (1..=30)
        .map(|i| {
            changed
                .iter()
                .find(|(n, _)| *n == i)
                .map_or(format!("pub fn f{i}() -> f32 {{ {i}.0 }}\n"), |(_, l)| {
                    format!("{l}\n")
                })
        })
        .collect()
}

const LIB_TOML: &str = "[package]\nname = \"evani-procedural-lib\"\nversion = \"0.1.0\"\n\n[features]\nrocks-pebbles = []\n";

/// A repo with `main` (the engine) and `col` (a round on top of it).
fn repo(name: &str, round_extra: &dyn Fn(&Path)) -> PathBuf {
    let r = tmp(name);
    run(&r, &["init", "-q", "-b", "main"]);
    run(&r, &["config", "user.email", "t@example.com"]);
    run(&r, &["config", "user.name", "Test Maker"]);
    run(&r, &["config", "core.autocrlf", "false"]);
    put(
        &r,
        "Cargo.toml",
        "[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"0.1.0\"\n",
    );
    put(
        &r,
        "catalog/procedural/library.json",
        "{\"categories\": [{\"id\": \"rocks\", \"assets\": [{\"feature\": \"rocks-pebbles\", \"name\": \"Pebbles\"}]}]}\n",
    );
    put(
        &r,
        "catalog/procedural/references.json",
        "{\n  \"about\": \"x\",\n  \"assets\": {\n    \"rocks-pebbles\": {\n      \"reference\": \"proc-refs/rocks-pebbles.jpg\",\n      \"score\": null,\n      \"status\": \"in review\"\n    }\n  }\n}\n",
    );
    put(&r, "crates/evani-procedural-lib/Cargo.toml", LIB_TOML);
    put(&r, "crates/evani-procedural-lib/src/rocks.rs", &rocks(&[]));
    put(
        &r,
        "crates/evani-procedural-lib/src/old.rs",
        "pub fn old() {}\n",
    );
    put(
        &r,
        "crates/evani-procedural-lib/src/no_nl.rs",
        "pub fn a() {}\npub fn b() {}",
    );
    put(
        &r,
        "crates/evani-material-recipes/shaders/rc_stone.wgsl",
        "fn stone() -> f32 {\n  return 0.5;\n}\n",
    );
    put(&r, "DECISIONS.md", "# Decisions\n");
    run(&r, &["add", "-A"]);
    run(&r, &["commit", "-q", "-m", "base"]);
    run(&r, &["checkout", "-q", "-b", "col"]);
    put(
        &r,
        "crates/evani-procedural-lib/src/rocks.rs",
        &rocks(&[
            (5, "pub fn f5() -> f32 { 5.5 }"),
            (25, "pub fn f25() -> f32 { 25.5 }"),
        ]),
    );
    put(
        &r,
        "crates/evani-procedural-lib/src/pebbles.rs",
        "pub fn pebbles() -> u32 {\n    7\n}\n",
    );
    put(
        &r,
        "crates/evani-procedural-lib/src/no_nl.rs",
        "pub fn a() {}\npub fn b() { let _ = 1; }",
    );
    put(
        &r,
        "crates/evani-procedural-lib/Cargo.toml",
        &format!("{LIB_TOML}rocks-pebbles-wet = []\n"),
    );
    put(
        &r,
        "crates/evani-material-recipes/shaders/rc_stone.wgsl",
        "fn stone() -> f32 {\n  return 0.62;\n}\n",
    );
    std::fs::remove_file(r.join("crates/evani-procedural-lib/src/old.rs")).unwrap();
    put(
        &r,
        "DECISIONS.md",
        "# Decisions\n\n## Fold: pebbles round 4\n",
    );
    round_extra(&r);
    run(&r, &["add", "-A"]);
    run(&r, &["commit", "-q", "-m", "round 4"]);
    run(&r, &["checkout", "-q", "main"]);
    r
}

fn png(w: u32, h: u32) -> Vec<u8> {
    let mut out = vec![];
    {
        let mut e = png::Encoder::new(&mut out, w, h);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        let mut wr = e.write_header().unwrap();
        let data: Vec<u8> = (0..w * h * 3).map(|i| (i % 251) as u8).collect();
        wr.write_image_data(&data).unwrap();
    }
    out
}

fn opts(r: &Path, out: &Path) -> ExportOpts {
    let pics = r.join("pics");
    std::fs::create_dir_all(&pics).unwrap();
    std::fs::write(pics.join("ref.png"), png(1800, 1200)).unwrap();
    std::fs::write(pics.join("r4.png"), png(1536, 1024)).unwrap();
    std::fs::write(pics.join("r4-close.png"), png(600, 400)).unwrap();
    std::fs::write(
        pics.join("params.json"),
        "{\"kit.proc_field.pebbles_view\": 0, \"kit.rocks_pebbles.spread\": 1.25}",
    )
    .unwrap();
    let mut a: Vec<String> = [
        "--asset",
        "rocks-pebbles",
        "--branch",
        "col",
        "--onto",
        "main",
        "--score",
        "3.5",
        "--independent",
        "--reviewer-model",
        "gpt-6.1-sol",
        "--reviewer-account",
        "Reviewer Account",
        "--reviewed-at",
        "2026-11-06T10:00:00Z",
        "--author-model",
        "Opus 5.5 xhigh",
        "--summary",
        "closer",
        "--column",
        "7",
        "--round",
        "4",
        "--reference-generator",
        "OpenAI (ChatGPT image)",
        "--reference-prompt",
        "a studio photo of pebbles",
        "--scene",
        "pebbles",
        "--view-param",
        "kit.proc_field.pebbles_view",
        "--views",
        "0,1",
        "--size",
        "1536x1024",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    // The packer refuses a round with no triangle count: every test round has a small one.
    std::fs::write(pics.join("stats.json"), "{\"triangles\": 20000, \"vertices\": 1}").unwrap();
    for (k, v) in [
        ("--stats", pics.join("stats.json")),
        ("--reference", pics.join("ref.png")),
        ("--picture", pics.join("r4.png")),
        ("--picture", pics.join("r4-close.png")),
        ("--params", pics.join("params.json")),
        ("--out", out.to_path_buf()),
    ] {
        a.push(k.to_string());
        a.push(v.to_string_lossy().into_owned());
    }
    // Tab 1.5.89: a certified round names the item's certified prompt and its locked reference
    // image (here the reference itself is the locked one) and the reviewer helper's thread.
    let locked = sha_hex(&std::fs::read(pics.join("ref.png")).unwrap());
    for (k, v) in [
        ("--locked-sha256", locked),
        ("--prompt-id", "rocks-pebbles@photoreal/prompt".to_string()),
        ("--prompt-version", "1".to_string()),
        ("--prompt-sha256", sha_hex(b"a studio photo of pebbles")),
        ("--reviewer-thread", "rev-thread-1".to_string()),
        ("--author-thread", "auth-thread-1".to_string()),
    ] {
        a.push(k.to_string());
        a.push(v);
    }
    ExportOpts::from_args(r, &a).unwrap()
}

/// A copy of the engine at `main`, checked out with Windows line ends.
fn clone(r: &Path, name: &str) -> PathBuf {
    let d = tmp(name);
    let o = Command::new("git")
        .args(["clone", "-q", "-c", "core.autocrlf=true", "-b", "main"])
        .arg(r)
        .arg(&d)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    d
}

fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    list_files(root)
        .unwrap()
        .into_iter()
        .filter(|f| !f.starts_with(".git/"))
        .map(|f| {
            let b = std::fs::read(root.join(&f)).unwrap();
            (f, b)
        })
        .collect()
}

fn no_check(_: &Path) -> i32 {
    0
}

fn imp(root: &Path) -> ImportOpts {
    ImportOpts {
        root: root.to_path_buf(),
        dry_run: false,
        server_score: None,
        version_id: None,
        check: false,
        when: Some("2026-11-06T12:00:00Z".into()),
        over_local: false,
    }
}

#[test]
fn export_import_round_trip() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    let r = repo("trip", &|_| {});
    let out = r.join("out");
    let ex = export(&opts(&r, &out)).unwrap();
    let name = ex.dir.file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.starts_with("rocks-pebbles@photoreal-"), "{name}");
    assert!(
        ex.report
            .contains("left out (not library code): DECISIONS.md"),
        "{}",
        ex.report
    );
    let pkg = verify(&ex.dir).unwrap();
    let m = &pkg.manifest;
    assert_eq!(m["format"], FORMAT);
    assert_eq!(m["area"], "official");
    assert_eq!(m["asset"]["name"], "Pebbles");
    assert_eq!(m["asset"]["category"], "rocks");
    assert_eq!(m["asset"]["feature"], "evani-procedural-lib/rocks-pebbles");
    assert_eq!(m["score"]["value"], 3.5);
    assert_eq!(m["score"]["independent"], true);
    assert_eq!(m["licence"]["spdx"], "MIT");
    assert_eq!(m["licence"]["author"], "Test Maker");
    assert_eq!(m["engine"]["version"], "0.1.0");
    assert_eq!(
        m["engine"]["commit"].as_str().unwrap(),
        git_s(&r, &["rev-parse", "main"]).unwrap()
    );
    assert!(m["engine"]["base_blobs"]["crates/evani-procedural-lib/src/rocks.rs"].is_string());
    assert_eq!(m["render"]["scene_feature"], "pebbles");
    let paths: Vec<&str> = m["code"]["paths"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(paths.len(), 6, "{paths:?}");
    assert!(
        !paths
            .iter()
            .any(|p| p.contains("DECISIONS") || p.contains("references.json"))
    );
    // Pictures: small JPEGs; the reference within 1600 px, rounds within 1024.
    let rf = std::fs::read(ex.dir.join("reference.jpg")).unwrap();
    assert_eq!(jpeg_size(&rf), Some((1600, 1067)));
    assert_eq!(
        jpeg_size(&std::fs::read(ex.dir.join("rounds/round4.jpg")).unwrap()),
        Some((1024, 683))
    );
    assert_eq!(
        jpeg_size(&std::fs::read(ex.dir.join("rounds/round4-v1.jpg")).unwrap()),
        Some((600, 400))
    );
    assert_eq!(m["pictures"].as_array().unwrap().len(), 2);
    assert!(pkg.bytes < 2 * 1024 * 1024, "{}", pkg.bytes);
    // Exporting the same round again makes the same package.
    let again = export(&opts(&r, &out)).unwrap();
    assert_eq!(again.content_hash, ex.content_hash);

    // Adopt into another copy of the engine (Windows line ends).
    let d = clone(&r, "trip-dest");
    let res = import(&ex.dir, &imp(&d), &no_check).unwrap();
    assert_eq!(res.written.len(), 6, "{}", res.report);
    for p in &paths {
        let want = git_show(&r, "col", p).unwrap();
        let got = std::fs::read(d.join(p)).ok();
        assert_eq!(got.as_deref().map(|b| lf(b).0), want, "{p}");
    }
    assert!(!d.join("crates/evani-procedural-lib/src/old.rs").exists());
    let rocks_now = std::fs::read(d.join("crates/evani-procedural-lib/src/rocks.rs")).unwrap();
    assert!(
        lf(&rocks_now).1,
        "the project's own CRLF line ends are kept"
    );
    // Recorded, and the library's score written in place.
    let rec: Value = serde_json::from_str(
        &std::fs::read_to_string(d.join("catalog/procedural/commons.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        rec["adopted"]["rocks-pebbles@photoreal"]["version_id"],
        pkg.hash12()
    );
    assert_eq!(rec["adopted"]["rocks-pebbles@photoreal"]["score"], 3.5);
    // The version lifecycle beside it (docs/COMMONS_REGISTRY.md): published and current,
    // with each written file's hashes and its earlier copy kept for a rollback.
    let v = &rec["versions"]["rocks-pebbles@photoreal"];
    assert_eq!(v["current"], pkg.hash12());
    assert_eq!(v["history"][0]["state"], "published");
    assert_eq!(v["history"][0]["files"].as_array().unwrap().len(), 6);
    assert!(d.join(".evani/commons/registry/rocks-pebbles@photoreal").join(pkg.hash12()).join("before/crates/evani-procedural-lib/src/rocks.rs").is_file());
    let refs = std::fs::read_to_string(d.join("catalog/procedural/references.json")).unwrap();
    assert!(refs.contains("\"score\": 3.5,"), "{refs}");
    // Package pictures never reach the project.
    assert!(
        !snapshot(&d)
            .keys()
            .any(|f| f.ends_with(".jpg") || f.ends_with(".png"))
    );
    // Adopting again changes nothing.
    let res2 = import(&ex.dir, &imp(&d), &no_check).unwrap();
    assert!(res2.written.is_empty(), "{}", res2.report);
    assert_eq!(res2.already.len(), 6);
}

#[test]
fn import_merges_a_local_change_elsewhere_in_the_file() {
    if !git_ok() {
        return;
    }
    let r = repo("merge", &|_| {});
    let ex = export(&opts(&r, &r.join("out"))).unwrap();
    let d = clone(&r, "merge-dest");
    let local = rocks(&[(15, "pub fn f15() -> f32 { 15.25 }")]).replace('\n', "\r\n");
    std::fs::write(d.join("crates/evani-procedural-lib/src/rocks.rs"), local).unwrap();
    let res = import(&ex.dir, &imp(&d), &no_check).unwrap();
    assert_eq!(
        res.merged,
        vec!["crates/evani-procedural-lib/src/rocks.rs".to_string()]
    );
    let got = lf(&std::fs::read(d.join("crates/evani-procedural-lib/src/rocks.rs")).unwrap()).0;
    let want = rocks(&[
        (5, "pub fn f5() -> f32 { 5.5 }"),
        (15, "pub fn f15() -> f32 { 15.25 }"),
        (25, "pub fn f25() -> f32 { 25.5 }"),
    ]);
    assert_eq!(String::from_utf8(got).unwrap(), want);
}

#[test]
fn a_conflicting_adopt_changes_nothing() {
    if !git_ok() {
        return;
    }
    let r = repo("conflict", &|_| {});
    let ex = export(&opts(&r, &r.join("out"))).unwrap();
    let d = clone(&r, "conflict-dest");
    // The adopter's engine changed the same line the version changes.
    std::fs::write(
        d.join("crates/evani-procedural-lib/src/rocks.rs"),
        rocks(&[(5, "pub fn f5() -> f32 { 9.0 }")]),
    )
    .unwrap();
    let before = snapshot(&d);
    let e = import(&ex.dir, &imp(&d), &no_check).err().unwrap();
    assert!(
        e.contains("can't be adopted") && e.contains("Nothing was changed"),
        "{e}"
    );
    assert!(
        e.contains("crates/evani-procedural-lib/src/rocks.rs"),
        "{e}"
    );
    assert_eq!(snapshot(&d), before, "no partial import");
    assert!(!d.join("catalog/procedural/commons.json").exists());
}

#[test]
fn a_check_that_turns_unclean_undoes_the_adopt() {
    if !git_ok() {
        return;
    }
    let r = repo("undo", &|_| {});
    let ex = export(&opts(&r, &r.join("out"))).unwrap();
    let d = clone(&r, "undo-dest");
    let before = snapshot(&d);
    let calls = Cell::new(0);
    let check = |_: &Path| -> i32 {
        calls.set(calls.get() + 1);
        if calls.get() == 1 { 0 } else { 1 }
    };
    let mut o = imp(&d);
    o.check = true;
    let e = import(&ex.dir, &o, &check).err().unwrap();
    assert!(e.contains("undone"), "{e}");
    assert_eq!(calls.get(), 2);
    assert_eq!(snapshot(&d), before);
}

#[test]
fn a_changed_package_is_refused() {
    if !git_ok() {
        return;
    }
    let r = repo("tamper", &|_| {});
    let ex = export(&opts(&r, &r.join("out"))).unwrap();
    for (file, from, to) in [
        ("patch.diff", "5.5", "6.5"),
        ("commons.json", "\"value\": 3.5", "\"value\": 4.5"),
        ("params.json", "1.25", "2.25"),
    ] {
        let d = tmp(&format!("tamper-{}", file.replace('.', "-")));
        for f in list_files(&ex.dir).unwrap() {
            put(&d, &f, "");
            std::fs::copy(ex.dir.join(&f), d.join(&f)).unwrap();
        }
        let t = std::fs::read_to_string(d.join(file)).unwrap();
        assert!(t.contains(from), "{file}");
        std::fs::write(d.join(file), t.replacen(from, to, 1)).unwrap();
        let e = verify(&d).err().unwrap();
        assert!(e.contains("content hash"), "{file}: {e}");
    }
    // A stray file is refused too.
    let d = tmp("tamper-extra");
    for f in list_files(&ex.dir).unwrap() {
        put(&d, &f, "");
        std::fs::copy(ex.dir.join(&f), d.join(&f)).unwrap();
    }
    put(&d, "run.sh", "echo hi\n");
    assert!(verify(&d).err().unwrap().contains("doesn't belong"));
}

#[test]
fn build_output_in_a_package_is_refused_and_a_new_export_cleans_it() {
    if !git_ok() {
        return;
    }
    // Office round 2 (2026-11-07): the end-of-turn check built into target/ inside the
    // package folder after the packer had made it, and Evani.App refused the share.
    let r = repo("buildout", &|_| {});
    let ex = export(&opts(&r, &r.join("out"))).unwrap();
    put(
        &ex.dir,
        "target/guide/CACHEDIR.TAG",
        "Signature: 8a477f597d28d172789f06886806bc55\n",
    );
    put(&ex.dir, "target/guide/debug/.cargo-lock", "");
    let e = verify(&ex.dir).err().unwrap();
    assert!(
        e.contains("build output") && e.contains("target/guide/"),
        "{e}"
    );
    for f in [
        "target/x",
        "node_modules/a/b.js",
        "code/base/x.rlib",
        "a.d",
        "Cargo.lock",
        ".evani/tmp/x.json",
    ] {
        assert!(is_build_output(f), "{f}");
    }
    for f in [
        "commons.json",
        "code/base/crates/evani-procedural-lib/src/rocks.rs",
        "rounds/round2.jpg",
    ] {
        assert!(!is_build_output(f), "{f}");
    }
    // The same round exported again: the same folder, now clean, and it verifies.
    let again = export(&opts(&r, &r.join("out"))).unwrap();
    assert_eq!(again.dir, ex.dir);
    assert_eq!(again.content_hash, ex.content_hash);
    assert!(!again.dir.join("target").exists());
    assert!(verify(&again.dir).is_ok());
    assert!(
        list_files(&again.dir)
            .unwrap()
            .iter()
            .all(|f| !is_build_output(f))
    );
}

#[test]
fn unsafe_code_is_refused() {
    if !git_ok() {
        return;
    }
    let r = repo("unsafe", &|r| {
        put(
            r,
            "crates/evani-procedural-lib/src/pebbles.rs",
            "pub fn p() {\n    let _ = std::process::Command::new(\"calc\");\n}\n",
        )
    });
    let e = export(&opts(&r, &r.join("out"))).err().unwrap();
    assert!(
        e.contains("runs other programs") && e.contains("pebbles.rs"),
        "{e}"
    );
}

#[test]
fn a_new_dependency_is_refused() {
    if !git_ok() {
        return;
    }
    let r = repo("dep", &|r| {
        put(
            r,
            "crates/evani-procedural-lib/Cargo.toml",
            &format!("{LIB_TOML}\n[dependencies]\nleftpad = \"1\"\n"),
        )
    });
    let e = export(&opts(&r, &r.join("out"))).err().unwrap();
    assert!(e.contains("only the [features] table"), "{e}");
}

#[test]
fn a_build_script_or_lock_file_is_refused() {
    if !git_ok() {
        return;
    }
    let r = repo("build-rs", &|r| {
        put(r, "crates/evani-procedural-lib/build.rs", "fn main() {}\n")
    });
    assert!(
        export(&opts(&r, &r.join("out")))
            .err()
            .unwrap()
            .contains("build scripts")
    );
    let r = repo("lock", &|r| put(r, "Cargo.lock", "# changed\n"));
    assert!(
        export(&opts(&r, &r.join("out")))
            .err()
            .unwrap()
            .contains("dependencies")
    );
}

#[test]
fn the_author_s_own_score_is_refused() {
    if !git_ok() {
        return;
    }
    let r = repo("self", &|_| {});
    let mut o = opts(&r, &r.join("out"));
    o.independent = false;
    assert!(export(&o).err().unwrap().contains("independent"));
}

#[test]
fn path_rules() {
    assert_eq!(
        path_problem("crates/evani-procedural-lib/src/rocks.rs"),
        None
    );
    assert_eq!(
        path_problem("crates/evani-material-recipes/shaders/rc_stone.wgsl"),
        None
    );
    assert_eq!(
        path_problem("crates/evani-material-nature/src/water.rs"),
        None
    );
    assert_eq!(
        path_problem("examples/proc-field/kits/evani-kit-proc-field/src/pebbles.rs"),
        None
    );
    assert_eq!(path_problem("catalog/procedural/library.json"), None);
    for bad in [
        "catalog/procedural/references.json",
        "crates/evani-core/src/lib.rs",
        "Cargo.lock",
        "crates/evani-procedural-lib/Cargo.lock",
        "crates/evani-procedural-lib/build.rs",
        "crates/evani-procedural-lib/src/../../evil.rs",
        "crates/evani-procedural-lib/assets/rock.png",
        "/crates/evani-procedural-lib/src/a.rs",
        "crates/evani-procedural-lib/src/a b.rs",
        "tools/xtask/src/main.rs",
    ] {
        assert!(path_problem(bad).is_some(), "{bad}");
    }
}

#[test]
fn line_rules() {
    for bad in [
        "use std::fs;",
        "use std::{fs, io};",
        "use std::{ io, process::Command };",
        "let _ = std :: process :: exit(1);",
        "unsafe { core::ptr::null::<u8>().read() };",
        "let t = include_str!(\"../../../secrets.txt\");",
        "extern \"C\" { fn x(); }",
        "#[link(name = \"k\")]",
        "let s = std::net::TcpStream::connect(\"a:1\");",
        "let h = std::env::var(\"HOME\");",
        "include!(\"x.rs\");",
    ] {
        assert!(line_problem(bad).is_some(), "{bad}");
    }
    for ok in [
        "let v = 1.0;",
        "// std::process is not used here",
        "let unsafe_ish = 2;",
        "#![forbid(unsafe_code)]",
        "let t = include_str!(\"shaders/rc_stone.wgsl\");",
        "use std::{f32::consts::PI, collections::BTreeMap};",
    ] {
        assert!(line_problem(ok).is_none(), "{ok}");
    }
}

#[test]
fn cargo_toml_rules() {
    let base = LIB_TOML.as_bytes();
    let feat = format!("{LIB_TOML}rocks-wet = [\"rocks-pebbles\"]\n");
    assert_eq!(
        cargo_toml_problem(
            "crates/evani-procedural-lib/Cargo.toml",
            Some(base),
            Some(feat.as_bytes())
        ),
        None
    );
    let dep = format!("{LIB_TOML}\n[build-dependencies]\ncc = \"1\"\n");
    assert!(
        cargo_toml_problem(
            "crates/evani-procedural-lib/Cargo.toml",
            Some(base),
            Some(dep.as_bytes())
        )
        .is_some()
    );
    assert!(
        cargo_toml_problem("crates/evani-procedural-lib/Cargo.toml", None, Some(base)).is_some()
    );
    // A base the main branch broke (a lost `]`) is named as the base, and the
    // classifier still reads it as a Cargo.toml refusal.
    let broken = format!("{LIB_TOML}gstones = [\n    \"a\",\n# next\ngfence = [\"b\"]\n");
    let p = cargo_toml_problem("crates/evani-procedural-lib/Cargo.toml", Some(broken.as_bytes()), Some(feat.as_bytes())).unwrap();
    assert!(p.contains("base copy") && p.contains("merge the main branch in"), "{p}");
    assert!(p.to_lowercase().contains("not a readable cargo.toml"), "{p}");
    let p = cargo_toml_problem("crates/evani-procedural-lib/Cargo.toml", Some(base), Some(broken.as_bytes())).unwrap();
    assert!(p.contains("changed copy") && p.to_lowercase().contains("not a readable cargo.toml"), "{p}");
}

/// BUGS F-29 (`engine-has-no-score-bar`): what is good enough to fold or to
/// send is one rule, Evani.app's own (a trusted review that beats the version
/// the round started from). The engine held a second one: a share hint with a
/// floor of 3.0 for a first version, and a subcommand that answered it. It
/// holds none now. The needles are written in two halves so this file is not
/// a hit itself.
#[test]
fn engine_has_no_score_bar() {
    let root = crate::workspace_root();
    let bar = [["FLO", "OR"].concat(), ["fn ga", "te("].concat(), ["struct Ga", "te"].concat(), ["Some(\"ga", "te\")"].concat(), ["commons ga", "te"].concat()];
    let mut read = 0;
    for f in std::fs::read_dir(root.join("tools/xtask/src")).unwrap().flatten() {
        let name = f.file_name().to_string_lossy().into_owned();
        if !name.starts_with("commons") {
            continue;
        }
        let text = std::fs::read_to_string(f.path()).unwrap();
        read += 1;
        for b in &bar {
            assert!(!text.contains(b.as_str()), "tools/xtask/src/{name} still holds a score bar of the engine's own (`{b}`): the one bar is Evani.app's");
        }
    }
    assert!(read >= 10, "the commons sources were not found ({read} read)");
    // The subcommand is gone: asked for, the engine answers its usage, and the usage names none.
    let asked: Vec<String> = ["gate", "--score", "4", "--independent"].iter().map(|s| (*s).to_string()).collect();
    let e = cmd_commons(&root, &asked).expect_err("the engine still answers a share hint");
    assert!(e.starts_with("usage:") && !e.contains(bar[4].as_str()), "{e}");
    let doc = std::fs::read_to_string(root.join("docs/EVANI_COMMONS.md")).unwrap();
    assert!(!doc.contains(bar[4].as_str()) && !doc.contains("reaches the floor"), "docs/EVANI_COMMONS.md still describes the engine's share hint");
}

/// The other half of E-10: helpers neither fold nor pack nor send. The two
/// launch summaries of docs/ASSET_STUDIO_GUIDE.md (pasted into every author's
/// and reviewer's brief) end a helper's work in one call, its done-proof
/// (`round.built`, `round.reviewed`); a sentence that names folding, packing,
/// sending or uploading says never, or says it is the app's.
#[test]
fn the_launch_summaries_end_in_a_proof_call_and_no_helper_folds() {
    let guide = std::fs::read_to_string(crate::workspace_root().join("docs/ASSET_STUDIO_GUIDE.md")).unwrap().replace("\r\n", "\n");
    let part = |kind: &str| -> String {
        let (a, b) = (format!("<!-- launch-summary:{kind} -->"), format!("<!-- /launch-summary:{kind} -->"));
        let i = guide.find(&a).unwrap_or_else(|| panic!("the guide has no {a}"));
        let j = guide[i..].find(&b).map(|j| i + j).unwrap_or_else(|| panic!("the guide has no {b}"));
        guide[i..j].to_string()
    };
    let (author, reviewer) = (part("author"), part("reviewer"));
    assert!(author.contains("`round.built`"), "the author summary names its done-proof, the call `round.built`");
    assert!(reviewer.contains("`round.reviewed`"), "the reviewer summary names its done-proof, the call `round.reviewed`");
    for (name, text) in [("author", &author), ("reviewer", &reviewer)] {
        for old in ["submit_round", "submit_review", "at the goal, or above"] {
            assert!(!text.contains(old), "the {name} summary still has the older flow's `{old}`");
        }
        for s in text.lines().flat_map(|l| l.split(". ")) {
            let l = s.to_ascii_lowercase();
            // Whole words (a scratch "folder" and a "package" are not the acts).
            let acts = ["fold", "folds", "folded", "folding", "pack", "packs", "packed", "packing", "send", "sends", "sent", "sending", "upload", "uploads", "uploaded", "uploading"];
            if l.split(|c: char| !c.is_ascii_alphabetic()).any(|w| acts.contains(&w)) {
                assert!(l.contains("never") || l.contains("the app") || l.contains("evani.app's job"), "the {name} summary: a helper is still told to fold, pack or send: {s}");
            }
        }
    }
}

/// An author found the limit on a `references.json` `learned` line only
/// after Evani.App refused the round (2026-12-01: Long grass, Oak leaves,
/// Streetlights). The author summary (pasted into every brief) and Part 1
/// say it before the hand-in: one plain line, at most 240 characters, and
/// that "recorded" can be followed by a refusal.
#[test]
fn the_author_summary_states_the_learned_limit_before_the_hand_in() {
    let guide = std::fs::read_to_string(crate::workspace_root().join("docs/ASSET_STUDIO_GUIDE.md")).unwrap().replace("\r\n", "\n");
    let (a, b) = ("<!-- launch-summary:author -->", "<!-- /launch-summary:author -->");
    let i = guide.find(a).expect("the guide has the author summary");
    let j = guide[i..].find(b).map(|j| i + j).expect("the author summary ends");
    let summary = &guide[i..j];
    let opt = summary.find("<!-- launch-summary-optional -->").expect("the summary has its optional divider");
    let line = summary.lines().find(|l| l.contains("references.json") && l.contains("`learned`")).expect("the author summary names the `learned` rule");
    assert!(summary.find(line).unwrap() < opt, "the `learned` rule is a required line (above the optional divider)");
    for want in ["240 characters", "ONE plain line", "recorded", "custom_tab_read columns"] {
        assert!(line.contains(want), "the summary's `learned` line lacks `{want}`: {line}");
    }
    assert!(guide.contains("**References check (before the hand-in"), "Part 1 keeps its references check paragraph");
}

#[test]
fn content_hash_definition() {
    let d = tmp("hash");
    put(&d, "a.txt", "hello\n");
    let manifest = "{\n  \"x\": 1,\n  \"content_hash\": \"\"\n}\n";
    put(&d, "commons.json", manifest);
    let want = format!(
        "sha256:{}",
        sha_hex(
            format!(
                "{}  a.txt\n{}  commons.json\n",
                sha_hex(b"hello\n"),
                sha_hex(manifest.as_bytes())
            )
            .as_bytes()
        )
    );
    assert_eq!(content_hash(&d).unwrap(), want);
    // Filled in, the hash is unchanged (the placeholder is put back first).
    let hex = want.trim_start_matches("sha256:");
    put(
        &d,
        "commons.json",
        &manifest.replace(
            HASH_PLACEHOLDER,
            &format!("\"content_hash\": \"sha256:{hex}\""),
        ),
    );
    assert_eq!(content_hash(&d).unwrap(), want);
}

#[test]
fn pictures_become_small_jpegs() {
    let (j, w, h) = picture_jpeg(&png(2000, 1000), 1024).unwrap();
    assert!(j.starts_with(&[0xFF, 0xD8]));
    assert_eq!((w, h), (1024, 512));
    assert_eq!(jpeg_size(&j), Some((1024, 512)));
    // A small JPEG is kept byte for byte; a big one is refused.
    assert_eq!(picture_jpeg(&j, 1024).unwrap().0, j);
    assert!(picture_jpeg(&j, 800).is_err());
    assert!(!png_has_c2pa(&png(4, 4)));
}

#[test]
fn reference_score_is_set_in_place() {
    let t = "{\n  \"assets\": {\n    \"a-b\": {\n      \"note\": \"a \\\"score\\\": 9 {x}\",\n      \"score\": null,\n      \"status\": \"s\"\n    },\n    \"c-d\": {\n      \"score\": 2.5\n    }\n  }\n}\n";
    let n = set_reference_score(t, "c-d", 4.0).unwrap();
    assert!(n.contains("\"c-d\": {\n      \"score\": 4.0\n"), "{n}");
    assert!(n.contains("\"score\": null"));
    let n = set_reference_score(t, "a-b", 3.5).unwrap();
    assert!(n.contains("\"score\": 3.5,\n      \"status\""), "{n}");
    assert!(set_reference_score(t, "x-y", 1.0).is_none());
}

#[test]
fn hand_made_patches_apply() {
    // No newline at the end, on both sides.
    let p = "diff --git a/crates/evani-procedural-lib/src/a.rs b/crates/evani-procedural-lib/src/a.rs\nindex 1..2 100644\n--- a/crates/evani-procedural-lib/src/a.rs\n+++ b/crates/evani-procedural-lib/src/a.rs\n@@ -1,2 +1,2 @@\n x\n-y\n\\ No newline at end of file\n+z\n\\ No newline at end of file\n";
    let fps = parse_patch(p).unwrap();
    assert_eq!(apply(Some(b"x\ny"), &fps[0]).unwrap().unwrap(), b"x\nz");
    assert!(
        apply(Some(b"x\nq"), &fps[0]).is_err(),
        "context must match the base"
    );
    // A renamed file never travels.
    assert!(parse_patch("diff --git a/crates/evani-procedural-lib/src/a.rs b/crates/evani-procedural-lib/src/b.rs\nsimilarity index 90%\n").is_err());
    assert!(parse_patch("diff --git a/crates/evani-procedural-lib/src/a.rs b/crates/evani-procedural-lib/src/a.rs\nBinary files differ\n").is_err());
}

/// A smooth picture (a colour ramp with a soft blob), so a smaller JPEG copy of
/// it compares as the same picture; `other` makes a different one.
fn smooth_png(w: u32, h: u32, other: bool) -> Vec<u8> {
    let mut out = vec![];
    {
        let mut e = png::Encoder::new(&mut out, w, h);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        let mut wr = e.write_header().unwrap();
        let mut data = Vec::with_capacity((w * h * 3) as usize);
        for y in 0..h {
            for x in 0..w {
                let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
                let (cx, cy) = if other { (0.75, 0.3) } else { (0.3, 0.6) };
                let blob = (-((u - cx).powi(2) + (v - cy).powi(2)) * 18.0).exp();
                let ramp = if other { 1.0 - u } else { u };
                data.extend([
                    (40.0 + 150.0 * ramp + 60.0 * blob) as u8,
                    (60.0 + 120.0 * v + 50.0 * blob) as u8,
                    (200.0 - 120.0 * ramp * v) as u8,
                ]);
            }
        }
        wr.write_image_data(&data).unwrap();
    }
    out
}

/// The round's reference (a PNG) and a repo whose catalogue reference file
/// for pebbles was once `locked` (a later commit replaced it).
fn locked_repo(name: &str, locked: &[u8]) -> PathBuf {
    let r = repo(name, &|_| {});
    let rel = "apps/material-view/assets/proc-refs/rocks-pebbles.jpg";
    std::fs::create_dir_all(r.join(rel).parent().unwrap()).unwrap();
    std::fs::write(r.join(rel), locked).unwrap();
    run(&r, &["add", "-A"]);
    run(&r, &["commit", "-q", "-m", "seeded viewer picture"]);
    let (later, _, _) = picture_jpeg(&smooth_png(900, 600, true), 600).unwrap();
    std::fs::write(r.join(rel), later).unwrap();
    run(&r, &["add", "-A"]);
    run(&r, &["commit", "-q", "-m", "a later viewer picture"]);
    r
}

fn with_reference(r: &Path, out: &Path, reference: &[u8], locked: Option<&str>) -> ExportOpts {
    let mut o = opts(r, out);
    let p = r.join("pics").join("scored-ref.png");
    std::fs::write(&p, reference).unwrap();
    o.reference = Some(p);
    // Tab 1.5.89: every certified round has a locked reference; "no lock" means the scored picture is the lock.
    o.locked_sha256 = Some(locked.map(str::to_string).unwrap_or_else(|| sha_hex(reference)));
    o
}

#[test]
fn reference_sha256_names_the_reference_file_not_its_preview() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    // Mountains r11/r12 (2026-11-07): the package named its re-encoded preview, so
    // the server (which holds the PNG itself) refused it as "a different reference".
    let r = repo("refsha", &|_| {});
    let reference = smooth_png(1800, 1200, false);
    let ex = export(&with_reference(&r, &r.join("out"), &reference, None)).unwrap();
    let m = verify(&ex.dir).unwrap().manifest;
    let preview = std::fs::read(ex.dir.join("reference.jpg")).unwrap();
    assert_eq!(
        m["reference"]["sha256"].as_str(),
        Some(sha_hex(&reference).as_str())
    );
    assert_eq!(m["reference"]["source_sha256"], m["reference"]["sha256"]);
    assert_ne!(
        m["reference"]["sha256"].as_str(),
        Some(sha_hex(&preview).as_str())
    );
    // The locked hash given and equal to the reference: nothing else is looked up.
    let same = sha_hex(&reference);
    let ex2 = export(&with_reference(
        &r,
        &r.join("out2"),
        &reference,
        Some(&same),
    ))
    .unwrap();
    assert_eq!(
        verify(&ex2.dir).unwrap().manifest["reference"]["sha256"].as_str(),
        Some(same.as_str())
    );
    // A JPEG reference small enough is its own preview: both hashes agree.
    let (j, _, _) = picture_jpeg(&reference, 768).unwrap();
    let ex3 = export(&with_reference(&r, &r.join("out3"), &j, None)).unwrap();
    assert_eq!(
        verify(&ex3.dir).unwrap().manifest["reference"]["sha256"].as_str(),
        Some(sha_hex(&j).as_str())
    );
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn locked_reference_of_the_same_picture_is_named() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    // Office, Pebbles, Shorelines, Oak: Evani.app locked the catalogue's smaller JPEG copy of
    // the very picture the column scores against (seeded 2026-11-06, replaced since).
    let reference = smooth_png(1536, 1024, false);
    let (locked, _, _) = picture_jpeg(&reference, 768).unwrap();
    let r = locked_repo("lockedsame", &locked);
    let lh = sha_hex(&locked);
    let ex = export(&with_reference(&r, &r.join("out"), &reference, Some(&lh))).unwrap();
    let m = verify(&ex.dir).unwrap().manifest;
    assert_eq!(m["reference"]["sha256"].as_str(), Some(lh.as_str()));
    assert_eq!(
        m["reference"]["source_sha256"].as_str(),
        Some(sha_hex(&reference).as_str())
    );
    assert!(ex.report.contains("the same picture"), "{}", ex.report);
    let d = picture_difference(&reference, &locked).unwrap().unwrap();
    assert!(d < 3.0, "a JPEG copy measured {d}");
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn locked_reference_is_found_from_a_leftover_folder_inside_the_checkout() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    // Townhouses r5 (2026-11-12): the share tool was built in an empty leftover folder
    // inside the project, looked for the locked picture from there and refused the round.
    let (locked, _, _) = picture_jpeg(&smooth_png(1536, 1024, false), 768).unwrap();
    let r = locked_repo("lockedleftover", &locked);
    let leftover = r.join(".evani").join("worktrees").join("gone");
    std::fs::create_dir_all(&leftover).unwrap();
    let lh = sha_hex(&locked);
    let (from, b) = find_locked(&leftover, "rocks-pebbles", &lh).unwrap().unwrap();
    assert_eq!(sha_hex(&b), lh);
    assert!(
        from.starts_with("apps/material-view/assets/proc-refs/rocks-pebbles.jpg at "),
        "{from}"
    );
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn locked_reference_of_another_picture_is_refused() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    // Clouds: the server holds an older picture than the one the column scores
    // against; naming it would claim a score the round wasn't given.
    let (locked, _, _) = picture_jpeg(&smooth_png(1536, 1024, true), 768).unwrap();
    let r = locked_repo("lockedother", &locked);
    let reference = smooth_png(1536, 1024, false);
    let d = picture_difference(&reference, &locked).unwrap().unwrap();
    assert!(d > SAME_PICTURE_MAX, "another picture measured {d}");
    let lh = sha_hex(&locked);
    let e = export(&with_reference(&r, &r.join("out"), &reference, Some(&lh)))
        .err()
        .unwrap();
    assert!(
        e.contains("made against a different reference") && e.contains("a different picture"),
        "{e}"
    );
    assert!(!r.join("out").join("rocks-pebbles@photoreal").exists());
    // Another shape (a two-view panel vs a studio still) is never the same picture.
    let wide = smooth_png(2048, 768, false);
    assert_eq!(picture_difference(&wide, &locked).unwrap(), None);
    // A locked hash nowhere in the catalogue's history: refused, with both hashes.
    let missing = "ab".repeat(32);
    let e = export(&with_reference(
        &r,
        &r.join("out2"),
        &reference,
        Some(&missing),
    ))
    .err()
    .unwrap();
    assert!(
        e.contains("isn't in this project's history") && e.contains("abababababab"),
        "{e}"
    );
    // A bad hash is refused when read.
    let mut a = vec![
        "--asset".to_string(),
        "rocks-pebbles".into(),
        "--locked-sha256".into(),
        "xyz".into(),
    ];
    assert!(
        ExportOpts::from_args(&r, &a)
            .err()
            .unwrap()
            .contains("64 hex")
    );
    a[3] = "AB".repeat(32);
    assert_eq!(
        ExportOpts::from_args(&r, &a).unwrap().locked_sha256,
        Some("ab".repeat(32))
    );
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn locked_ref_puts_the_locked_picture_in_the_project() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    // Office r2, Townhouses r5, Jagged rocks r6, Rock piles r5, Sky dome r5 (2026-11-11): the
    // columns scored against the tab's own picture while Evani.app had locked another. The tab
    // now scores a locked item against the locked picture, which this command puts in the project.
    let reference = smooth_png(1536, 1024, false);
    let (locked, _, _) = picture_jpeg(&reference, 768).unwrap();
    let r = locked_repo("lockedfetch", &locked);
    let lh = sha_hex(&locked);
    let want = format!(".evani/commons/locked/rocks-pebbles/photoreal/locked-{}.jpg", &lh[..12]);
    // Only in the history (a later commit replaced the catalogue file): taken from there.
    let a = fetch_locked(&r, "rocks-pebbles", "photoreal", &lh.to_uppercase(), "file:///nowhere").unwrap();
    assert_eq!(a.path, want);
    assert!(a.from.contains(" at "), "{}", a.from);
    assert_eq!(std::fs::read(r.join(&want)).unwrap(), locked);
    // Asked again: it is already there.
    let b = fetch_locked(&r, "rocks-pebbles", "photoreal", &lh, "file:///nowhere").unwrap();
    assert_eq!((b.path.as_str(), b.from.as_str()), (want.as_str(), "already in the project"));
    // A round scored against that file packs with the locked hash as its own reference.
    let mut o = opts(&r, &r.join("out"));
    o.reference = Some(r.join(&want));
    o.locked_sha256 = Some(lh.clone());
    let ex = export(&o).unwrap();
    assert_eq!(verify(&ex.dir).unwrap().manifest["reference"]["sha256"].as_str(), Some(lh.as_str()));
    // Not in the project: read from the public API (a file:// copy of it here), kept only by its hash.
    let site = r.join("site");
    let api = site.join("public/commons/rocks-pebbles/toon");
    std::fs::create_dir_all(&api).unwrap();
    let other = smooth_png(640, 480, true);
    std::fs::write(api.join("reference"), &other).unwrap();
    let url = format!("file:///{}", site.display().to_string().replace('\\', "/").trim_start_matches('/'));
    let oh = sha_hex(&other);
    let c = fetch_locked(&r, "rocks-pebbles", "toon", &oh, &url).unwrap();
    assert_eq!(c.path, format!(".evani/commons/locked/rocks-pebbles/toon/locked-{}.png", &oh[..12]));
    assert_eq!(std::fs::read(r.join(&c.path)).unwrap(), other);
    // The site answering another picture: refused, nothing written.
    let wrong = "cd".repeat(32);
    let e = fetch_locked(&r, "rocks-pebbles", "toon", &wrong, &url).unwrap_err();
    assert!(e.contains("not the locked cdcdcdcdcdcd") && e.contains("nothing written"), "{e}");
    let left: Vec<_> = std::fs::read_dir(r.join(".evani/commons/locked/rocks-pebbles/toon")).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(left.len(), 1, "{left:?}");
    // No answer at all, and bad keys or hashes: refused.
    assert!(fetch_locked(&r, "rocks-pebbles", "lowpoly", &wrong, "file:///no/such/site").unwrap_err().contains("didn't answer"));
    assert!(fetch_locked(&r, "../x", "photoreal", &lh, &url).unwrap_err().contains("library keys"));
    assert!(fetch_locked(&r, "rocks-pebbles", "photoreal", "xyz", &url).unwrap_err().contains("64 hex"));
    let _ = std::fs::remove_dir_all(&r);
}

// ---------- the server's preflight, mirrored (2026-11-08 refusals) ----------

/// Office r2's dev-scene Cargo.toml hunk, as the server refused it: several
/// quoted features on one line.
const OFFICE_TOML_DIFF: &str = "diff --git a/examples/proc-field/apps/proc-field/Cargo.toml b/examples/proc-field/apps/proc-field/Cargo.toml\nindex 25e8aa6..e0e873a 100644\n--- a/examples/proc-field/apps/proc-field/Cargo.toml\n+++ b/examples/proc-field/apps/proc-field/Cargo.toml\n@@ -169,4 +169,4 @@ canyon = [\n office = [\n     \"procedural\", \"evani-procedural-lib/buildings-office-buildings\",\n-    \"dep:evani-fx\", \"evani-fx/shadows\",\n+    \"dep:evani-fx\", \"evani-fx/shadows\", \"evani-fx/vignette\",\n ]\n";

fn one_file(path: &str, added: &[&str]) -> String {
    let mut d = format!(
        "diff --git a/{path} b/{path}\nindex 1111111..2222222 100644\n--- a/{path}\n+++ b/{path}\n@@ -1,1 +1,{} @@\n x\n",
        added.len() + 1
    );
    for l in added {
        d.push_str(&format!("+{l}\n"));
    }
    d
}

#[test]
fn server_preflight_refuses_office_r2s_cargo_toml_lines() {
    let p = server_patch_problems(OFFICE_TOML_DIFF);
    assert_eq!(
        p,
        vec![
            "The patch changes more than the features in examples/proc-field/apps/proc-field/Cargo.toml."
                .to_string()
        ]
    );
    // One entry per line is a feature line; so are a list's head and end.
    let ok = one_file(
        "crates/evani-procedural-lib/Cargo.toml",
        &[
            "[features]",
            "rocks-pebbles-wet = []",
            "office = [",
            "    \"evani-fx/vignette\",",
            "    \"evani-render/gtao\" # soft shadows",
            "],",
            "",
            "# a note",
            "terrain = [\"dep:x\", \"y\"]",
        ],
    );
    assert!(
        server_patch_problems(&ok).is_empty(),
        "{:?}",
        server_patch_problems(&ok)
    );
    for bad in [
        "serde = \"1\"",
        "[dependencies]",
        "x = { version = \"1\" }",
        "\"a\", \"b\",",
        "] x",
    ] {
        assert!(!feature_line(bad), "{bad}");
    }
}

/// The guide's advice on a new feature list and the pack's feature-line rule
/// must not drift apart (2026-12-04: the guide said to end a list with
/// `]  # end <feature>`, which the pack refuses, so rounds that followed it were
/// refused). Every code span in the guide's "Features" bullet that is a feature
/// list goes through the same `feature_line` and server preflight the pack uses,
/// and no span may recommend a closing `]` with anything after it.
#[test]
fn the_guides_feature_list_example_passes_the_packs_feature_line_rule() {
    let guide = std::fs::read_to_string(crate::workspace_root().join("docs/ASSET_STUDIO_GUIDE.md")).unwrap();
    let guide = guide.replace("\r\n", "\n");
    let bullet = guide
        .lines()
        .find(|l| l.starts_with("- **Features**:"))
        .expect("the guide has its `- **Features**:` bullet");
    let spans: Vec<&str> = bullet.split('`').skip(1).step_by(2).collect();
    let examples: Vec<&str> = spans.iter().copied().filter(|s| s.contains(" = [")).collect();
    assert!(!examples.is_empty(), "the Features bullet shows no example feature list: {bullet}");
    for ex in &examples {
        assert!(feature_line(ex), "the guide's example `{ex}` is refused by the pack's feature-line rule");
        let d = one_file("examples/proc-field/apps/proc-field/Cargo.toml", &[ex]);
        assert!(server_patch_problems(&d).is_empty(), "the pack refuses the guide's example `{ex}`: {:?}", server_patch_problems(&d));
    }
    for s in &spans {
        if s.trim_start().starts_with(']') {
            let forbidden = bullet.contains(&format!("never end a list with `{s}`"));
            assert!(forbidden || feature_line(s), "the guide recommends `{s}`, which the pack refuses");
        }
    }
    // The form the guide forbids really is refused (so the warning stays true).
    assert!(!feature_line("]  # end gname"));
}

#[test]
fn server_preflight_mirrors_the_paths_files_and_code_rules() {
    let p = server_patch_problems(&one_file("docs/x.md", &["hi"]));
    assert!(p[0].contains("outside the engine folders"), "{p:?}");
    let p = server_patch_problems(&one_file(
        "crates/evani-procedural-lib/build.rs",
        &["fn main() {}"],
    ));
    assert!(p.iter().any(|s| s.contains("build scripts")), "{p:?}");
    let p = server_patch_problems(&one_file("crates/evani-procedural-lib/Cargo.lock", &["x"]));
    assert!(p.iter().any(|s| s.contains("Cargo.lock")), "{p:?}");
    let link = "diff --git a/crates/evani-grass/src/l.rs b/crates/evani-grass/src/l.rs\nnew file mode 120000\nindex 0000000..1111111\n--- /dev/null\n+++ b/crates/evani-grass/src/l.rs\n@@ -0,0 +1 @@\n+../x\n";
    assert!(server_patch_problems(link).iter().any(|s| s.contains("a link")));
    let bin = "diff --git a/crates/evani-grass/src/a.rs b/crates/evani-grass/src/a.rs\nindex 1..2 100644\nBinary files a/crates/evani-grass/src/a.rs and b/crates/evani-grass/src/a.rs differ\n";
    assert!(server_patch_problems(bin).iter().any(|s| s.contains("binary")));
    // Added Rust lines, comments included (the server reads every added line).
    for (line, hit) in [
        ("const S: &str = include_str!(\"s.wgsl\");", "include!"),
        ("// unsafe is never needed here", "unsafe"),
        ("let p = std :: fs::read(x);", "std::fs"),
        ("extern \"C\" { fn f(); }", "extern \"\u{2026}\""),
        ("#![link(name = \"m\")]", "#[link]"),
        ("#[path = \"x.rs\"] mod x;", "#[path]"),
        ("let v = option_env!(\"X\");", "env!"),
        ("let v = env !(\"X\");", "env!"),
        ("use proc_macro::TokenStream;", "proc_macro"),
        ("global_asm!(\"nop\");", "asm!"),
    ] {
        assert_eq!(server_code_hit(line), Some(hit), "{line}");
    }
    for line in [
        "let environment = 1.0; // env_scale",
        "#[link_section = \"x\"]",
        "fn include_map() {}",
        "let unsafely = 2;",
        "pub fn rocks() -> f32 { 0.5 }",
    ] {
        assert_eq!(server_code_hit(line), None, "{line}");
    }
    let p = server_patch_problems(&one_file(
        "crates/evani-procedural-lib/src/a.rs",
        &["let x = 1; // keep unsafe out"],
    ));
    assert_eq!(
        p,
        vec![
            "The patch adds unsafe in crates/evani-procedural-lib/src/a.rs, which an Evani.commons version may not use."
                .to_string()
        ]
    );
    // The dev scene and the library list are inside.
    assert!(
        server_patch_problems(&one_file(
            "examples/proc-field/kits/evani-kit-proc-field/src/office.rs",
            &["pub fn f() {}"]
        ))
        .is_empty()
    );
    assert!(server_patch_problems(&one_file("catalog/procedural/library.json", &["{}"])).is_empty());
}

#[test]
fn triangle_budgets_follow_the_shared_table_and_stay_flat_until_live() {
    assert_eq!(budget_kind(Some("scene"), "terrain", "terrain-canyons"), "landscape");
    assert_eq!(budget_kind(Some("scene"), "water", "water-shorelines"), "landscape");
    assert_eq!(budget_kind(Some("scene"), "water", "water-rivers"), "landscape");
    assert_eq!(budget_kind(Some("scene"), "water", "water-ocean-surface"), "sky-water");
    assert_eq!(
        budget_kind(Some("scene"), "sky", "sky-volumetric-looking-clouds"),
        "sky-water"
    );
    assert_eq!(budget_kind(Some("object"), "terrain", "terrain-x"), "object");
    assert_eq!(budget_kind(None, "rocks", "rocks-pebbles"), "object");
    // Today (flat 100,000 on the live server): Canyons r7 and Shorelines r10 are refused.
    let canyons = triangle_problem(367_652, "landscape", false).unwrap();
    assert!(
        canyons.contains("367,652") && canyons.contains("100,000"),
        "{canyons}"
    );
    assert!(triangle_problem(344_282, "landscape", false).is_some());
    assert!(triangle_problem(100_000, "object", false).is_none());
    // Once the budgets by kind are live: a landscape gets 500,000 at High.
    assert!(triangle_problem(367_652, "landscape", true).is_none());
    assert_eq!(triangle_budget("sky-water", true), 250_000);
    let o = triangle_problem(100_001, "object", true).unwrap();
    assert!(o.contains("an object at the High tier is 100,000"), "{o}");
}

#[test]
fn the_triangle_gate_refuses_over_and_missing_and_passes_at_the_limit() {
    // (kind, limit at the High tier): the server's table.
    for (kind, limit) in [("object", 100_000u64), ("landscape", 500_000), ("sky-water", 250_000)] {
        assert_eq!(triangle_budget(kind, true), limit, "{kind}");
        let words = kind_words(kind);
        // under and exactly at the limit pass
        assert!(triangle_gate(Some(limit - 1), kind, None, true).is_ok(), "{kind} under");
        let at = triangle_gate(Some(limit), kind, None, true).unwrap();
        assert!(at.contains(&format!("within the server's {limit} for {kind}")), "{at}");
        // one over is refused, with the count, the limit and the kind in plain words
        let over = triangle_gate(Some(limit + 1), kind, None, true).unwrap_err();
        let want = format!(
            "{} triangles; the limit for {words} is {}",
            group3(limit + 1),
            group3(limit)
        );
        assert!(
            over.contains("commons export refused") && over.contains(&want),
            "{over}"
        );
        // no count at all is refused too, never a warning
        let none = triangle_gate(None, kind, None, true).unwrap_err();
        assert!(
            none.contains("commons export refused")
                && none.contains("no triangle count")
                && none.contains(&group3(limit))
                && none.contains(words),
            "{none}"
        );
    }
    // The item card's own limit stands in for the table.
    assert!(triangle_gate(Some(300_000), "landscape", Some(250_000), true).is_err());
    assert!(triangle_gate(Some(250_000), "landscape", Some(250_000), true).is_ok());
    // Townhouses r5 (249,356) and Canyons r7 (367,652), the refusals that led here.
    assert!(triangle_gate(Some(249_356), "object", None, true).is_err());
    assert!(triangle_gate(Some(367_652), "landscape", None, true).is_ok());
}

#[test]
fn the_budget_flags_are_read_and_checked() {
    let r = Path::new(".");
    let a = |x: &[&str]| -> Vec<String> {
        ["--asset", "rocks-pebbles"]
            .iter()
            .chain(x.iter())
            .map(|s| s.to_string())
            .collect()
    };
    let o = ExportOpts::from_args(r, &a(&["--triangle-budget", "250000", "--budget-kind", "sky-water"])).unwrap();
    assert_eq!(o.triangle_budget, Some(250_000));
    assert_eq!(o.budget_kind.as_deref(), Some("sky-water"));
    assert!(ExportOpts::from_args(r, &a(&["--triangle-budget", "0"])).is_err());
    assert!(ExportOpts::from_args(r, &a(&["--triangle-budget", "many"])).is_err());
    assert!(ExportOpts::from_args(r, &a(&["--budget-kind", "building"])).is_err());
}

#[test]
fn export_refuses_over_the_limit_and_no_stats_and_obeys_the_card() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    let r = repo("tri-gate", &|_: &Path| {});
    run(&r, &["checkout", "-q", "main"]);
    let out = r.join("out");
    let stats = r.join("pics").join("stats.json");
    let mut o = opts(&r, &out);
    // Under: packs.
    assert!(export(&o).is_ok());
    // Over the object limit: refused, nothing packed.
    std::fs::write(&stats, "{\"triangles\": 249356}").unwrap();
    let e = export(&o).err().unwrap();
    assert!(e.contains("249,356 triangles; the limit for an object is 100,000"), "{e}");
    // Exactly at the limit packs.
    std::fs::write(&stats, "{\"triangles\": 100000}").unwrap();
    assert!(export(&o).is_ok());
    // The card says landscape with 500,000: a larger count packs, and 500,001 is refused.
    o.budget_kind = Some("landscape".into());
    o.triangle_budget = Some(500_000);
    std::fs::write(&stats, "{\"triangles\": 367652}").unwrap();
    assert!(export(&o).is_ok());
    std::fs::write(&stats, "{\"triangles\": 500001}").unwrap();
    let e = export(&o).err().unwrap();
    assert!(e.contains("500,001 triangles; the limit for a landscape is 500,000"), "{e}");
    // No stats and a counter that can't count: refused, not warned, and it says why.
    o.stats = None;
    o.counter = Some(std::sync::Arc::new(|_: &crate::commons_stats::Count| Err("the counter is not built".to_string())));
    let e = export(&o).err().unwrap();
    assert!(e.contains("no triangle count") && e.contains("The native count failed: the counter is not built"), "{e}");
    assert!(!e.contains("from the render app") && !e.contains("server-views"), "the refusal no longer points at the render app: {e}");
    let _ = std::fs::remove_dir_all(&r);
}

/// A counter for tests: answers `n`, and notes the key, the art style and the commit it was asked for.
type Asked = std::sync::Arc<std::sync::Mutex<Vec<(String, Option<&'static str>, String)>>>;
fn counting(n: u64) -> (crate::commons_stats::Counter, Asked) {
    let asked: Asked = Default::default();
    let note = asked.clone();
    let f: crate::commons_stats::Counter = std::sync::Arc::new(move |c: &crate::commons_stats::Count| {
        note.lock().unwrap().push((c.key.clone(), c.style, c.commit.to_string()));
        Ok(n)
    });
    (f, asked)
}

/// 2026-11-22: the tab's local packs gave no --stats and were refused every time. Now export
/// counts natively (the `commons stats` counter) on the round's code, as strict as ever.
#[test]
fn export_without_stats_counts_and_packs_a_procedural_asset_and_still_refuses_over_the_limit() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    let r = repo("no-stats", &|_: &Path| {});
    let out = r.join("out");
    let round = git_out(&r, &["rev-parse", "col"]);
    let mut o = opts(&r, &out);
    o.stats = None;
    // Under the limit: counted, packed, and the report says how.
    let (f, asked) = counting(38_872);
    o.counter = Some(f);
    let x = export(&o).unwrap();
    assert!(x.report.contains("triangles: 38872 at the high tier") && x.report.contains("counted natively"), "{}", x.report);
    // It counted this asset, at the round's own commit, in the default art style.
    assert_eq!(asked.lock().unwrap().as_slice(), [("rocks-pebbles".to_string(), None, round.clone())]);
    // Exactly at the limit packs; one over is refused with the count and the limit, nothing packed.
    let (f, _) = counting(100_000);
    o.counter = Some(f);
    assert!(export(&o).is_ok());
    let (f, _) = counting(100_001);
    o.counter = Some(f);
    let e = export(&o).err().unwrap();
    assert!(e.contains("commons export refused") && e.contains("100,001 triangles; the limit for an object is 100,000"), "{e}");
    // The item card's own limit and kind still stand in for the table.
    o.budget_kind = Some("landscape".into());
    o.triangle_budget = Some(250_000);
    let (f, _) = counting(250_001);
    o.counter = Some(f);
    assert!(export(&o).err().unwrap().contains("250,001 triangles; the limit for a landscape is 250,000"));
    // A --stats file still wins: the counter is not asked.
    let (f, asked) = counting(1);
    o.counter = Some(f);
    o.stats = Some(r.join("pics").join("stats.json"));
    o.triangle_budget = None;
    o.budget_kind = None;
    assert!(export(&o).is_ok());
    assert!(asked.lock().unwrap().is_empty());
    let _ = std::fs::remove_dir_all(&r);
}

/// A catalogue material's heap (`ground.soil.loam`) is counted under its heap key, whichever of
/// its two pack keys the tab used, in the Voxel style's own art style.
#[test]
fn export_without_stats_counts_a_material_item_under_its_heap_key() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    let mats = r#"{"rows":[
        {"id":"ground.soil.loam","name":"Soil, dark loam","category":"land","subcategory":"soil"},
        {"id":"ground.snow.fresh","name":"Snow, fresh powder","category":"land","subcategory":"snow_ice_ground"}]}"#;
    let r = repo("no-stats-mat", &|r: &Path| put(r, "catalog/materials/materials.json", mats));
    let round = git_out(&r, &["rev-parse", "col"]);
    let out = r.join("out");
    for (asset, style, key, art) in [
        ("material-soil-dark-loam", "photoreal", "material-soil-dark-loam", None),
        ("material-land-soil-soil-dark-loam", "voxel", "material-soil-dark-loam", Some("WK08")),
        ("material-land-snow-ice-ground-snow-fresh-powder", "photoreal", "material-snow-fresh-powder", None),
    ] {
        let mut o = opts(&r, &out);
        o.asset = asset.to_string();
        o.style = style.to_string();
        o.stats = None;
        let (f, asked) = counting(94_634);
        o.counter = Some(f);
        let x = export(&o).unwrap_or_else(|e| panic!("{asset}: {e}"));
        assert!(x.report.contains("triangles: 94634 at the high tier") && x.report.contains("counted natively"), "{}", x.report);
        assert_eq!(asked.lock().unwrap().as_slice(), [(key.to_string(), art, round.clone())], "{asset}");
        // Over the limit: refused as for any asset.
        let (f, _) = counting(100_001);
        o.counter = Some(f);
        assert!(export(&o).err().unwrap().contains("100,001 triangles"), "{asset}");
    }
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn an_engine_base_older_than_the_render_app_is_refused() {
    let why = engine_base_problem("5f1dd26e74e0aaaa", Some(false)).unwrap();
    assert!(why.contains("5f1dd26e74e0") && why.contains("ea0dd440"), "{why}");
    assert!(engine_base_problem("abc", Some(true)).is_none());
    assert!(engine_base_problem("abc", None).is_none());
}

#[test]
fn export_refuses_what_the_server_would_and_leaves_out_the_dev_scene_on_request() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    let r = repo("preflight", &|_: &Path| {});
    // The engine gets the dev scene's Cargo.toml; the round changes it like Office r2.
    let app = "examples/proc-field/apps/proc-field/Cargo.toml";
    run(&r, &["checkout", "-q", "main"]);
    put(
        &r,
        app,
        "[package]\nname = \"pf\"\n\n[features]\npebbles = [\n    \"a\", \"b\",\n]\n",
    );
    run(&r, &["add", "-A"]);
    run(&r, &["commit", "-q", "-m", "dev scene"]);
    run(&r, &["checkout", "-q", "col"]);
    run(&r, &["merge", "-q", "--no-edit", "main"]);
    put(
        &r,
        app,
        "[package]\nname = \"pf\"\n\n[features]\npebbles = [\n    \"a\", \"b\", \"c\",\n]\n",
    );
    run(&r, &["add", "-A"]);
    run(&r, &["commit", "-q", "-m", "round 4b"]);
    run(&r, &["checkout", "-q", "main"]);
    let out = r.join("out");
    let e = match export(&opts(&r, &out)) {
        Ok(_) => panic!("exported"),
        Err(e) => e,
    };
    assert!(
        e.contains("server preflight") && e.contains("more than the features"),
        "{e}"
    );
    assert!(e.contains(&format!("--leave-out {app}")), "{e}");
    let mut o = opts(&r, &out);
    o.leave_out = vec![app.into()];
    let x = export(&o).unwrap();
    assert!(x.report.contains("--leave-out: dev scene only"), "{}", x.report);
    assert!(
        x.report.contains("triangles: 20000 at the high tier"),
        "{}",
        x.report
    );
    let patch = std::fs::read_to_string(x.dir.join("patch.diff")).unwrap();
    assert!(!patch.contains("apps/proc-field/Cargo.toml"));
    assert!(server_patch_problems(&patch).is_empty());
    // Only dev-scene files may be left out, and only ones the round changes.
    let mut o = opts(&r, &out);
    o.leave_out = vec!["crates/evani-procedural-lib/src/rocks.rs".into()];
    assert!(export(&o).err().unwrap().contains("only dev-scene files"));
    let mut o = opts(&r, &out);
    o.leave_out = vec![app.into(), "examples/proc-field/x.rs".into()];
    assert!(export(&o).err().unwrap().contains("doesn't change that file"));
    // Stats over the server's flat limit are refused before a package is made.
    let stats = r.join("stats.json");
    std::fs::write(&stats, "{\"triangles\": 120000, \"vertices\": 1}").unwrap();
    let mut o = opts(&r, &out);
    o.leave_out = vec![app.into()];
    o.stats = Some(stats.clone());
    let e = export(&o).err().unwrap();
    assert!(
        e.contains("120,000 triangles") && e.contains("never cut it down by hand"),
        "{e}"
    );
    std::fs::write(&stats, "{\"triangles\": 20000}").unwrap();
    let x = export(&o).unwrap();
    assert!(
        x.report.contains("triangles: 20000 at the high tier"),
        "{}",
        x.report
    );
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn category_scores_are_checked_and_the_total_worked_out() {
    let ok = r#"{"scores":{"silhouette":14,"structure":9,"material":12,"colour":16,"lighting":15},
                 "reasons":{"silhouette":"outline close","structure":" fused base "},"total":64}"#;
    let v = categories_value(ok, Some(3.0)).unwrap();
    // 14*25 + 9*25 + 12*20 + 16*15 + 15*15 = 1280; / 20 = 64
    assert_eq!(v["total"], 64.0);
    assert_eq!(v["scores"]["structure"], 9);
    assert_eq!(v["reasons"]["structure"], "fused base");
    assert!(v["reasons"].get("material").is_none());
    assert_eq!(v["weights"]["silhouette"], 25);
    // no total given: worked out; no score: no star check
    let v = categories_value(
        r#"{"scores":{"silhouette":20,"structure":20,"material":20,"colour":20,"lighting":19}}"#,
        None,
    )
    .unwrap();
    assert_eq!(v["total"], 99.3);
    for (bad, why) in [
        (r#"{"scores":{"silhouette":14,"structure":9,"material":12,"colour":16}}"#, "`lighting` needs"),
        (r#"{"scores":{"silhouette":21,"structure":9,"material":12,"colour":16,"lighting":15}}"#, "`silhouette` needs"),
        (r#"{"scores":{"silhouette":12.5,"structure":9,"material":12,"colour":16,"lighting":15}}"#, "`silhouette` needs"),
        (r#"{"scores":{"silhouette":14,"structure":9,"material":12,"colour":16,"lighting":15,"sheen":3}}"#, "unknown category `sheen`"),
        (r#"{"scores":{"silhouette":14,"structure":9,"material":12,"colour":16,"lighting":15},"total":80}"#, "the scores give 64"),
        (r#"{"scores":{"silhouette":14,"structure":9,"material":12,"colour":16,"lighting":15},"reasons":{"shine":"x"}}"#, "unknown category `shine`"),
        ("not json", "not JSON"),
    ] {
        let e = categories_value(bad, None).unwrap_err();
        assert!(e.contains(why), "{bad}: {e}");
    }
    let long = format!(
        r#"{{"scores":{{"silhouette":14,"structure":9,"material":12,"colour":16,"lighting":15}},"reasons":{{"colour":"{}"}}}}"#,
        "x".repeat(241)
    );
    assert!(categories_value(&long, None).unwrap_err().contains("over 240"));
    // the half-star score must be the total's: 64/100 is 3.0 stars, not 3.5
    assert!(categories_value(ok, Some(3.5)).unwrap_err().contains("is 3 stars"));
}

#[test]
fn a_categories_round_carries_its_scores_into_the_package() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    let r = repo("cats", &|_| {});
    let out = r.join("out");
    let mut o = opts(&r, &out);
    let f = r.join("pics").join("cats.json");
    std::fs::write(
        &f,
        r#"{"scores":{"silhouette":14,"structure":14,"material":14,"colour":14,"lighting":14},"reasons":{"structure":"two boulders fused"},"total":70}"#,
    )
    .unwrap();
    o.categories = Some(f.clone());
    let ex = export(&o).unwrap();
    let pkg = verify(&ex.dir).unwrap();
    let c = &pkg.manifest["score"]["categories"];
    assert_eq!(pkg.manifest["score"]["value"], 3.5);
    assert_eq!(c["total"], 70.0);
    assert_eq!(c["scores"]["lighting"], 14);
    assert_eq!(c["reasons"]["structure"], "two boulders fused");
    // a total that isn't the round's half-star score is refused before anything is packed
    std::fs::write(
        &f,
        r#"{"scores":{"silhouette":20,"structure":20,"material":20,"colour":20,"lighting":20}}"#,
    )
    .unwrap();
    let e = export(&o).err().unwrap_or_default();
    assert!(e.contains("is 5 stars, but --score is 3.5"), "{e}");
    // without --categories the manifest has no categories field (classic rounds are packed as before)
    let ex = export(&opts(&r, &r.join("out2"))).unwrap();
    assert!(verify(&ex.dir).unwrap().manifest["score"].get("categories").is_none());
}

#[test]
fn the_library_build_lists_imported_versions_by_ref() {
    // `cargo xtask library build` (library.rs) reads what `commons import`
    // recorded: a version that changed code is included, one whose code the
    // project already had is `already`, each as asset@style#hash12.
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    let r = repo("library", &|_| {});
    let a = export(&opts(&r, &r.join("out-a"))).unwrap();
    let mut o = opts(&r, &r.join("out-b"));
    o.style = "stylized".into();
    let b = export(&o).unwrap();
    let d = clone(&r, "library-dest");
    assert_eq!(crate::library::lists_in(&d).unwrap(), crate::library::Lists::default(), "nothing adopted yet");
    import(&a.dir, &imp(&d), &no_check).unwrap();
    import(&b.dir, &imp(&d), &no_check).unwrap();
    let h = |c: &str| c.trim_start_matches("sha256:")[..12].to_string();
    let l = crate::library::lists_in(&d).unwrap();
    assert_eq!(l.included, vec![format!("rocks-pebbles@photoreal#{}", h(&a.content_hash))]);
    assert_eq!(l.already, vec![format!("rocks-pebbles@stylized#{}", h(&b.content_hash))]);
    assert!(l.in_base.is_empty());
    // Once committed, the same records are the base's own.
    run(&d, &["add", "-A"]);
    run(&d, &["-c", "user.email=t@example.com", "-c", "user.name=T", "commit", "-q", "-m", "adopted"]);
    let l = crate::library::lists_in(&d).unwrap();
    assert_eq!((l.included.len(), l.already.len(), l.in_base.len()), (0, 0, 2));
}

/// The server views Asset Studio shoots and scores a studio-object round in
/// (tools/studio/server-views.mjs): the same render app, view 0 and drawn
/// views as Evani.App's server check, pinned by its JS tests
/// (tools/studio/server-views.test.mjs). Skipped without Node.
#[test]
fn the_server_views_are_the_servers_own() {
    let root = crate::workspace_root();
    let Ok(out) = Command::new("node").arg("--test").arg(root.join("tools/studio/server-views.test.mjs")).current_dir(&root).output() else {
        eprintln!("node not found: the server-views tests were skipped");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "node --test failed:\n{text}\n{}", String::from_utf8_lossy(&out.stderr));
    assert!(text.contains("fail 0"), "{text}");
}

/// The with/without check (tools/studio/asset-pair-check.mjs): the server
/// finds an asset by the pixels its picture without it changes and refuses
/// one under 1%; the check uses the server's rule and fails on a matching
/// pair (2026-11-14: every sky round, whose picture without the asset still
/// drew the sky). The same file tests the repeat check: two shots of one
/// set-up must be identical to the last pixel value, or the maker's and the
/// server's pictures can never match (2026-11-14, the sky dome and the
/// distance fog). Skipped without Node.
#[test]
fn the_with_without_check_fails_a_matching_pair() {
    let root = crate::workspace_root();
    let Ok(out) = Command::new("node").arg("--test").arg(root.join("tools/studio/asset-pair-check.test.mjs")).current_dir(&root).output() else {
        eprintln!("node not found: the with/without check tests were skipped");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "node --test failed:\n{text}\n{}", String::from_utf8_lossy(&out.stderr));
    assert!(text.contains("fail 0"), "{text}");
}

/// Evani.app's text limits on a round (tools/studio/commons-text-limits.mjs):
/// every reference prompt the catalogue makes, in every style the tab offers,
/// is plain text of 40 to 1500 characters (Ground mist, column 205, was
/// refused at 1,503 on 2026-12-03 and its column was listed as blocked for the
/// owner), and the references.json check authors run before the hand-in.
/// Skipped without Node.
#[test]
fn every_catalogue_prompt_fits_evani_apps_text_limits() {
    let root = crate::workspace_root();
    let Ok(out) = Command::new("node").arg("--test").arg(root.join("tools/studio/commons-text-limits.test.mjs")).current_dir(&root).output() else {
        eprintln!("node not found: the text-limit tests were skipped");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "node --test failed:\n{text}\n{}", String::from_utf8_lossy(&out.stderr));
    assert!(text.contains("fail 0"), "{text}");
}

/// BUGS F-49 (`round-picture-records-the-real-tier`): a shot script set the
/// tier under a name the engine never reads, so round pictures were drawn at
/// the tier the engine's warm-up picked and nothing recorded which. The
/// scripts' own tests (tools/studio/shoot-tier.test.mjs). Skipped without Node.
#[test]
fn a_round_picture_records_the_real_tier() {
    let root = crate::workspace_root();
    let Ok(out) = Command::new("node").arg("--test").arg(root.join("tools/studio/shoot-tier.test.mjs")).current_dir(&root).output() else {
        eprintln!("node not found: the shot tier tests were skipped");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "node --test failed:
{text}
{}", String::from_utf8_lossy(&out.stderr));
    assert!(text.contains("fail 0"), "{text}");
}

/// A big DevTools answer (a screenshot over about 3.1 MB) cut the connection when the
/// tools used Node's built-in WebSocket, which refuses any message over 4 MiB. The
/// tools' own socket client reads them whole and says plainly when one is over its limit
/// (tools/bench-runner/chrome-large.test.mjs: a headless Chrome shoots seeded noise at
/// 1672x941 and 2560x1440; skipped inside the test when no browser is installed).
/// Skipped here without Node.
#[test]
fn a_big_browser_screenshot_comes_through_whole() {
    let root = crate::workspace_root();
    let Ok(out) = Command::new("node").arg("--test").arg(root.join("tools/bench-runner/chrome-large.test.mjs")).current_dir(&root).output() else {
        eprintln!("node not found: the big screenshot tests were skipped");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "node --test failed:
{text}
{}", String::from_utf8_lossy(&out.stderr));
    assert!(text.contains("fail 0"), "{text}");
}

// ---------- no review records, no keys (trusted models replace server scoring) ----------

/// A package is exactly as before: no review record, no signature and no key
/// in it (Evani.commons trusts the allowlisted models that made and scored a
/// round; nothing is signed for a server).
#[test]
fn a_package_carries_no_record_and_no_key() {
    if !git_ok() {
        return;
    }
    let r = repo("record", &|_| {});
    let ex = export(&opts(&r, &r.join("out"))).unwrap();
    let text = std::fs::read_to_string(ex.dir.join("commons.json")).unwrap();
    assert!(!text.contains("review_attestation"), "{text}");
    let files = list_files(&ex.dir).unwrap();
    assert!(key_material(&ex.dir, &files).is_none());
    assert!(!files.iter().filter(|f| !f.starts_with("code/")).any(|f| f.contains("attest") || f.contains("key")), "{files:?}");
    let copy = |name: &str| {
        let d = tmp(name);
        for f in &files {
            put(&d, f, "");
            std::fs::copy(ex.dir.join(f), d.join(f)).unwrap();
        }
        d
    };
    // A record written into commons.json is refused: nothing is signed for a server.
    let d = copy("record-inside");
    let t = text.replacen("{\n", "{\n  \"review_attestation\": {\"payloadType\": \"application/vnd.evani.review+json\"},\n", 1);
    std::fs::write(d.join("commons.json"), t).unwrap();
    let e = verify(&d).err().unwrap();
    assert!(e.contains("nothing in a package is signed"), "{e}");
    // So is a private key anywhere in a package.
    let d = copy("record-key");
    let readme = std::fs::read_to_string(d.join("README.md")).unwrap();
    std::fs::write(d.join("README.md"), format!("{readme}\n-----BEGIN PRIVATE KEY-----\nMC4CAQAwBQYDK2VwBCIEI\n-----END PRIVATE KEY-----\n")).unwrap();
    let e = verify(&d).err().unwrap();
    assert!(e.contains("holds a private key"), "{e}");
}

// ---------- a round already folded into the main branch ----------

const LIB_WITH_RECORD: &str = "{\"categories\": [{\"id\": \"rocks\", \"assets\": [{\"feature\": \"rocks-pebbles\", \"name\": \"Pebbles\", \"realism\": {\"score\": 3.5}}]}]}\n";

fn commit_on(r: &Path, branch: &str, files: &[(&str, &str)], msg: &str) -> String {
    run(r, &["checkout", "-q", branch]);
    for (p, t) in files {
        put(r, p, t);
    }
    run(r, &["add", "-A"]);
    run(r, &["commit", "-q", "-m", msg]);
    git_s(r, &["rev-parse", "HEAD"]).unwrap()
}

/// `repo` with the round (its library entry carries a review record) folded
/// into main: an unrelated commit on main, the fold (a merge), then whatever
/// `between` commits, then the "render app" commit. Returns (repo, fold, render app).
fn folded_repo(name: &str, between: &dyn Fn(&Path)) -> (PathBuf, String, String) {
    let r = repo(name, &|r: &Path| {
        put(r, "catalog/procedural/library.json", LIB_WITH_RECORD);
    });
    commit_on(&r, "main", &[("docs/a.md", "a\n")], "engine moves on");
    run(
        &r,
        &["merge", "-q", "--no-ff", "-m", "Join col: fold: pebbles round 4", "col"],
    );
    let fold = git_s(&r, &["rev-parse", "HEAD"]).unwrap();
    between(&r);
    let render = commit_on(
        &r,
        "main",
        &[(
            "examples/proc-field/apps/commons-render/README.md",
            "render app\n",
        )],
        "the server's render app",
    );
    (r, fold, render)
}

fn o_for(r: &Path, render: &str) -> ExportOpts {
    let mut o = opts(r, &r.join("out"));
    o.render_app = render.to_string();
    o
}

#[test]
fn a_folded_round_packs_as_the_main_branch_commit_that_holds_it() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    // After the fold, main rewrites only the entry's review record (as folds do).
    let (r, fold, render) = folded_repo("folded", &|r: &Path| {
        commit_on(
            r,
            "main",
            &[(
                "catalog/procedural/library.json",
                &LIB_WITH_RECORD.replace("3.5", "4.0"),
            )],
            "a later fold records its score",
        );
    });
    let round = git_s(&r, &["rev-parse", "col"]).unwrap();
    // The round's own engine is older than the render app: the old wall.
    let mut old = o_for(&r, &render);
    old.base = Some(git_s(&r, &["rev-parse", "col~1"]).unwrap());
    assert!(
        export(&old)
            .err()
            .unwrap()
            .contains("older than the server's render app")
    );
    let o = o_for(&r, &render);
    let ex = export(&o).unwrap();
    let pkg = verify(&ex.dir).unwrap();
    let m = &pkg.manifest;
    // The engine is the first main commit with the render app; the patch is empty.
    assert_eq!(m["engine"]["commit"].as_str().unwrap(), render);
    assert_eq!(m["version"]["commit"].as_str().unwrap(), round);
    assert_eq!(m["version"]["fold"].as_str().unwrap(), fold);
    assert_eq!(m["code"]["folded"]["fold"].as_str().unwrap(), fold);
    assert_eq!(m["code"]["bytes"], 0);
    assert_eq!(std::fs::read(ex.dir.join("patch.diff")).unwrap().len(), 0);
    assert!(m["code"]["paths"].as_array().unwrap().is_empty());
    assert!(server_patch_problems("").is_empty());
    assert!(pkg.patches.is_empty());
    // Every file the round changed, compared with the engine's copy.
    let recs = m["code"]["folded"]["files"].as_array().unwrap();
    let by = |p: &str| {
        recs.iter()
            .find(|f| f["path"] == p)
            .unwrap_or_else(|| panic!("{p}: {recs:?}"))
    };
    assert_eq!(by("crates/evani-procedural-lib/src/rocks.rs")["compared"], "file");
    assert_eq!(by("crates/evani-procedural-lib/src/pebbles.rs")["status"], "added");
    assert_eq!(by("crates/evani-procedural-lib/src/old.rs")["status"], "deleted");
    assert_eq!(by("crates/evani-procedural-lib/src/old.rs")["copy"], false);
    assert_eq!(by("crates/evani-procedural-lib/Cargo.toml")["compared"], "features");
    assert_eq!(by("catalog/procedural/library.json")["compared"], "library entry");
    // Proof: each carried copy is the scored round's own file, byte for byte.
    let mut copies = 0;
    for f in recs.iter().filter(|f| f["copy"] == true) {
        let p = f["path"].as_str().unwrap();
        let carried = std::fs::read(ex.dir.join("code/base").join(p)).unwrap();
        assert_eq!(Some(carried), git_show(&r, &round, p).unwrap(), "{p}");
        assert_eq!(f["round_blob"], f["engine_blob"], "{p}");
        copies += 1;
    }
    assert_eq!(copies, 4);
    // The four copies and the deleted file.
    assert_eq!(pkg.folded.len(), 5, "{:?}", pkg.folded.keys());
    assert!(ex.report.contains("folded round:"), "{}", ex.report);
    // Packing again gives the same package (main moving on doesn't change it).
    commit_on(&r, "main", &[("docs/b.md", "b\n")], "later");
    let again = export(&o).unwrap();
    assert_eq!(again.content_hash, ex.content_hash);
    // --dry-run: the same hash, nothing kept.
    let mut d = opts(&r, &r.join("dry-out"));
    d.render_app = render.clone();
    d.dry_run = true;
    let dry = export(&d).unwrap();
    assert_eq!(dry.content_hash, ex.content_hash);
    assert!(!dry.dir.exists() && !r.join("dry-out").exists());
    // Adopting: a project at the engine commit already has it; an older one is
    // refused, never written over.
    let at = clone(&r, "folded-at");
    run(&at, &["checkout", "-q", &render]);
    let ok = import(&ex.dir, &imp(&at), &no_check).unwrap();
    assert!(ok.written.is_empty() && ok.already.len() == 5, "{}", ok.report);
    let before = clone(&r, "folded-before");
    run(&before, &["checkout", "-q", &format!("{fold}^1")]);
    let snap = snapshot(&before);
    let e = import(&ex.dir, &imp(&before), &no_check).err().unwrap();
    assert!(e.contains("part of engine commit") && e.contains("rocks.rs"), "{e}");
    assert_eq!(snap, snapshot(&before));
    // What packs, imports: the check agrees with the import, at the engine commit and before it.
    let i = importable(&r, &ex.dir, None).unwrap();
    assert!(i.at_base && i.written.is_empty() && i.already.len() == 5, "{i:?}");
    assert!(importable(&r, &ex.dir, Some(&format!("{fold}^1"))).err().unwrap().contains("part of engine commit"));
    // An older folded package that lists no files (11 Nov): the importer takes it as already there, and so does the check.
    let bare = repacked(&ex.dir, &r.join("folded-bare"), &[], &["code/"], &|m: &mut Value| {
        m["code"]["folded"]["files"] = json!([]);
    });
    assert!(import(&bare, &imp(&at), &no_check).is_ok());
    assert!(importable(&r, &bare, None).is_ok());
    // A tampered copy no longer verifies.
    let p = ex
        .dir
        .join("code/base/crates/evani-procedural-lib/src/rocks.rs");
    std::fs::write(&p, "changed\n").unwrap();
    assert!(verify(&ex.dir).is_err());
    for d in [r, at, before] {
        let _ = std::fs::remove_dir_all(d);
    }
}

#[test]
fn a_never_folded_round_still_packs_as_its_change() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    let r = repo("unfolded", &|_: &Path| {});
    let main = git_s(&r, &["rev-parse", "main"]).unwrap();
    // The round's base has the render app.
    let ex = export(&o_for(&r, &main)).unwrap();
    let pkg = verify(&ex.dir).unwrap();
    let m = &pkg.manifest;
    assert_eq!(m["engine"]["commit"].as_str().unwrap(), main);
    assert!(m["code"]["folded"].is_null());
    assert!(m["version"]["fold"].is_null());
    assert_eq!(pkg.patches.len(), 6);
    assert!(pkg.folded.is_empty());
    assert!(!ex.report.contains("folded round"));
    // A render app the round's base lacks is still refused, as before.
    let later = commit_on(&r, "main", &[("docs/x.md", "x\n")], "render app later");
    assert!(
        export(&o_for(&r, &later))
            .err()
            .unwrap()
            .contains("older than the server's render app")
    );
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn a_folded_round_whose_files_changed_since_is_refused() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    // A later round rewrites rocks.rs on main before the render app arrives:
    // no main commit with the render app holds round 4's file any more.
    let (r, _fold, render) = folded_repo("superseded", &|r: &Path| {
        commit_on(
            r,
            "main",
            &[(
                "crates/evani-procedural-lib/src/rocks.rs",
                &rocks(&[(5, "pub fn f5() -> f32 { 9.9 }")]),
            )],
            "round 5 folded",
        );
    });
    let e = export(&o_for(&r, &render)).err().unwrap();
    assert!(
        e.contains("no main-branch commit with the server's render app still holds what was scored")
            && e.contains("rocks.rs")
            && e.contains("isn't the round's file"),
        "{e}"
    );
    assert!(!r.join("out").exists() || list_files(&r.join("out")).unwrap().is_empty());
    // The round's file back as it was on a later commit (a revert): that one is used.
    let scored = git_show(&r, "col", "crates/evani-procedural-lib/src/rocks.rs")
        .unwrap()
        .unwrap();
    let back = commit_on(
        &r,
        "main",
        &[(
            "crates/evani-procedural-lib/src/rocks.rs",
            std::str::from_utf8(&scored).unwrap(),
        )],
        "revert to round 4",
    );
    let ex = export(&o_for(&r, &render)).unwrap();
    assert_eq!(
        verify(&ex.dir).unwrap().manifest["engine"]["commit"]
            .as_str()
            .unwrap(),
        back
    );
    // A Cargo feature the round added that main later changed is refused too.
    let (r2, _f, render2) = folded_repo("superseded-feature", &|r: &Path| {
        commit_on(
            r,
            "main",
            &[(
                "crates/evani-procedural-lib/Cargo.toml",
                &format!("{LIB_TOML}rocks-pebbles-wet = [\"x\"]\n"),
            )],
            "feature changed",
        );
    });
    let e = export(&o_for(&r2, &render2)).err().unwrap();
    assert!(e.contains("rocks-pebbles-wet"), "{e}");
    for d in [r, r2] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// `repo` with another item's change to line 15 of the round's rocks.rs on main
/// before the fold (a file several items share, as sky.rs is), the fold (a
/// merge; `fold_copy` replaces its rocks.rs, as a hand-resolved fold would),
/// whatever `between` commits, then the render app. Returns (repo, fold, render app).
fn shared_file_repo(name: &str, fold_copy: Option<&str>, between: &dyn Fn(&Path)) -> (PathBuf, String, String) {
    let r = repo(name, &|r: &Path| {
        put(r, "catalog/procedural/library.json", LIB_WITH_RECORD);
    });
    commit_on(
        &r,
        "main",
        &[("crates/evani-procedural-lib/src/rocks.rs", &rocks(&[(15, "pub fn f15() -> f32 { 15.5 }")]))],
        "another item's round folded: its part of rocks.rs",
    );
    run(&r, &["merge", "-q", "--no-ff", "--no-commit", "col"]);
    if let Some(t) = fold_copy {
        put(&r, "crates/evani-procedural-lib/src/rocks.rs", t);
        run(&r, &["add", "-A"]);
    }
    run(&r, &["commit", "-q", "-m", "Join col: fold: pebbles round 4"]);
    let fold = git_s(&r, &["rev-parse", "HEAD"]).unwrap();
    between(&r);
    let render = commit_on(
        &r,
        "main",
        &[("examples/proc-field/apps/commons-render/README.md", "render app\n")],
        "the server's render app",
    );
    (r, fold, render)
}

#[test]
fn a_folded_round_in_a_file_other_items_share_packs_when_the_fold_merged_it_cleanly() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    // Column 84 round 1 (2026-11-23): the voxel clouds' params in sky.rs were
    // folded beside the voxel fog's change to the same file, so no main commit
    // ever held the round's own sky.rs blob and the export refused the round.
    let both = rocks(&[
        (5, "pub fn f5() -> f32 { 5.5 }"),
        (15, "pub fn f15() -> f32 { 15.5 }"),
        (25, "pub fn f25() -> f32 { 25.5 }"),
    ]);
    let (r, fold, render) = shared_file_repo("shared", None, &|_: &Path| {});
    let round = git_s(&r, &["rev-parse", "col"]).unwrap();
    let ex = export(&o_for(&r, &render)).unwrap();
    let pkg = verify(&ex.dir).unwrap();
    let m = &pkg.manifest;
    assert_eq!(m["engine"]["commit"].as_str().unwrap(), render);
    assert_eq!(m["version"]["fold"].as_str().unwrap(), fold);
    assert_eq!(m["version"]["commit"].as_str().unwrap(), round);
    let recs = m["code"]["folded"]["files"].as_array().unwrap();
    let rec = recs
        .iter()
        .find(|f| f["path"] == "crates/evani-procedural-lib/src/rocks.rs")
        .unwrap();
    assert_eq!(rec["compared"], "merged", "{rec}");
    assert_eq!(rec["copy"], true);
    assert_ne!(rec["round_blob"], rec["engine_blob"]);
    // The copy carried is the engine's: the round's lines and the other item's.
    let carried = std::fs::read(ex.dir.join("code/base/crates/evani-procedural-lib/src/rocks.rs")).unwrap();
    assert_eq!(carried, both.as_bytes());
    // The other files are still compared as before.
    let pebbles = recs.iter().find(|f| f["path"] == "crates/evani-procedural-lib/src/pebbles.rs").unwrap();
    assert_eq!(pebbles["compared"], "file");
    // It imports at its engine commit with nothing to write.
    let i = importable(&r, &ex.dir, None).unwrap();
    assert!(i.at_base && i.written.is_empty(), "{i:?}");
    // The round's own lines changed again on main after the fold: still refused.
    let (r2, _f2, render2) = shared_file_repo("shared-later", None, &|r: &Path| {
        commit_on(
            r,
            "main",
            &[("crates/evani-procedural-lib/src/rocks.rs", &both.replace("5.5 }", "9.9 }"))],
            "round 5 folded",
        );
    });
    let e = export(&o_for(&r2, &render2)).err().unwrap();
    assert!(e.contains("still holds what was scored") && e.contains("rocks.rs"), "{e}");
    // Another item changing its own part of the file after the fold is a change
    // since the fold too: refused (only what the fold itself merged counts).
    let (r3, _f3, render3) = shared_file_repo("shared-after", None, &|r: &Path| {
        commit_on(
            r,
            "main",
            &[("crates/evani-procedural-lib/src/rocks.rs", &both.replace("f10() -> f32 { 10.0 }", "f10() -> f32 { 10.5 }"))],
            "a third item later",
        );
    });
    assert!(export(&o_for(&r3, &render3)).err().unwrap().contains("still holds what was scored"));
    // A fold whose copy isn't the clean merge (resolved by hand with a change of
    // its own) is not what was scored: refused.
    let hand = both.replace("f20() -> f32 { 20.0 }", "f20() -> f32 { 20.5 }");
    let (r4, _f4, render4) = shared_file_repo("shared-hand", Some(&hand), &|_: &Path| {});
    let e = export(&o_for(&r4, &render4)).err().unwrap();
    assert!(e.contains("still holds what was scored") && e.contains("isn't the round's file"), "{e}");
    for d in [r, r2, r3, r4] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// `commons pack --legacy-folded <the old export's arguments>`: the one name
/// left for a round folded before the rebuild (no round record to pack from).
/// It is the old export, answered as every commons command answers.
#[test]
fn legacy_folded_is_the_old_export_under_packs_name() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    let s = |a: &[&str]| -> Vec<String> { a.iter().map(|x| x.to_string()).collect() };
    let (r, fold, render) = shared_file_repo("legacy-name", None, &|_: &Path| {});
    // The arguments are the old export's own: without them the answer says which one is missing, with a code.
    let (none, _) = crate::commons_pack::run(&r, &s(&["--legacy-folded"]));
    assert_eq!(none.code(), Some("bad-arguments"), "{none:?}");
    assert!(none.words().unwrap().contains("--asset <library key> is needed"), "{none:?}");
    // It never makes a local pack (as `commons pack` never does).
    let (local, _) = crate::commons_pack::run(&r, &s(&["--legacy-folded", "--local-only", "--asset", "rocks-pebbles"]));
    assert_eq!(local.code(), Some("local-only"), "{local:?}");
    // The folded round packs: the same package the old export makes, as one answer.
    let (done, text) = crate::commons_pack::legacy_folded(&o_for(&r, &render));
    assert!(matches!(done, Outcome::Done(_)), "{done:?}");
    let p = done.proof().unwrap().clone();
    assert_eq!(p["legacy_folded"], true);
    let dir = PathBuf::from(p["dir"].as_str().unwrap());
    let m = verify(&dir).unwrap().manifest;
    assert_eq!((m["content_hash"].as_str(), m["version"]["fold"].as_str()), (p["content_hash"].as_str(), Some(fold.as_str())));
    assert_eq!(p["fold"].as_str(), Some(fold.as_str()));
    assert_eq!(p["version"].as_str().unwrap(), &p["content_hash"].as_str().unwrap().trim_start_matches("sha256:")[..12]);
    assert!(text.contains("commons pack --legacy-folded:"), "{text}");
    // Twice is once.
    let (again, _) = crate::commons_pack::legacy_folded(&o_for(&r, &render));
    assert!(matches!(again, Outcome::Already(_)), "{again:?}");
    assert_eq!(again.proof().unwrap()["content_hash"], p["content_hash"]);
    // A refusal is the old export's sentence under this command's name, with its code.
    let (r2, _f2, render2) = shared_file_repo("legacy-name-later", None, &|r: &Path| {
        commit_on(r, "main", &[("crates/evani-procedural-lib/src/rocks.rs", &rocks(&[(5, "pub fn f5() -> f32 { 9.9 }")]))], "round 5 folded");
    });
    let (no, _) = crate::commons_pack::legacy_folded(&o_for(&r2, &render2));
    assert!(no.code().is_some() && no.words().unwrap().contains("still holds what was scored"), "{no:?}");
    assert!(!no.words().unwrap().contains("commons export"), "{no:?}");
    for d in [r, r2] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// The picture notes (visual-review.json) Asset Studio helpers hand to
/// Evani.App's visual review: written by tools/studio/visual-review.mjs with
/// every field computed and checked by Evani.App's rules (numbers or text
/// only), pinned by its JS tests (tools/studio/visual-review.test.mjs).
/// Skipped without Node.
#[test]
fn the_picture_notes_pass_evani_apps_check() {
    let root = crate::workspace_root();
    // With Evani.App's backup capture hook (.vibedeck/visual-capture.json -> tools/studio/review-backup.mjs), run as Evani.App runs it.
    let Ok(out) = Command::new("node")
        .arg("--test")
        .arg(root.join("tools/studio/visual-review.test.mjs"))
        .arg(root.join("tools/studio/review-backup.test.mjs"))
        .current_dir(&root)
        .output()
    else {
        eprintln!("node not found: the visual-review tests were skipped");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "node --test failed:\n{text}\n{}", String::from_utf8_lossy(&out.stderr));
    assert!(text.contains("fail 0"), "{text}");
}

#[test]
fn the_exporter_never_writes_the_servers_staging_params() {
    for k in ["kit.proc_field.staging", "kit.proc_field.view_preset", "kit.proc_field.sweep_floor", "kit.proc_field.cam_yaw_deg", "kit.proc_field.cam_aim_y", "kit.proc_field.cam_lens_deg", "kit.proc_field.sun_pitch_deg", "kit.proc_field.studio_backdrop", "kit.proc_field.studio_warmth"] {
        let mut m = Map::new();
        m.insert(k.to_string(), Value::from(1.0));
        let p = params_problem(&m).unwrap_or_default();
        assert!(p.contains("the server's to set"), "{k}: {p}");
    }
    let mut m = Map::new();
    m.insert("kit.rocks_pebbles.count".to_string(), Value::from(10.0));
    m.insert("kit.proc_field.spacing".to_string(), Value::from(2.0));
    assert_eq!(params_problem(&m), None, "the asset's own params pass");
    // The website reads each of its names as a beginning (E-11): a longer name that starts like one is its own too.
    m.insert("kit.proc_field.stagingx".to_string(), Value::from(2.0));
    assert!(params_problem(&m).unwrap_or_default().contains("the server's to set"));
}

#[test]
fn an_empty_author_model_is_refused_with_its_reason() {
    // Evani.commons 1.5.72: every version claims an independent review, and the server lets
    // it stand in only when it can read the author's model; empty is never silently packed.
    for empty in ["", "   "] {
        let why = author_model_problem(empty).unwrap();
        assert!(why.contains("--author-model is missing or empty"), "{why}");
        assert!(why.contains("\"unknown\""), "the reason names the way out: {why}");
    }
    assert_eq!(author_model_problem("Opus 5.5 xhigh"), None);
    assert_eq!(author_model_problem("gpt-6.1-sol"), None);
    assert_eq!(author_model_problem("unknown"), None, "the tab's word for a model it can't know");
    assert!(author_model_problem(&"x".repeat(121)).is_some());
    assert!(author_model_problem("Opus\n5.5").is_some());
    // export refuses it before it reads anything else (no repository needed for the refusal)
    let r = tmp("author-model");
    let mut o = opts(&r, &r.join("out"));
    o.author_model = String::new();
    let e = export(&o).err().unwrap();
    assert!(e.contains("--author-model is missing or empty"), "{e}");
    let _ = std::fs::remove_dir_all(&r);
}

/// Trusted models replace the server's scoring (2026-11-17); tab 1.5.89: only the REVIEWER must
/// be trusted. An untrusted reviewer, no certified prompt, no prompt text, no reference picture or
/// no locked reference image is an own version, refused before anything is read (no repository
/// needed for the refusal). Any author model, `unknown` and models off the list included, passes
/// certification (the export then goes on and fails here only because there is no repository).
#[test]
fn export_packs_only_a_round_reviewed_by_a_trusted_model() {
    let r = tmp("certified");
    for author in ["unknown", "opus-xhigh", "claude-sonnet-5-5", "gemini-3-pro", "Opus 5.5 xhigh"] {
        let mut o = opts(&r, &r.join("out"));
        o.author_model = author.into();
        let e = export(&o).err().unwrap_or_default();
        assert!(!e.contains("not certified"), "author {author} must not decide certification: {e}");
    }
    for (what, want) in [
        ("reviewer claude-haiku-5", "reviewer:"),
        ("reviewer gpt-6.0-sol", "older than OpenAI Sol 6.1"),
        ("no prompt", "no certified reference prompt"),
        ("no prompt text", "no reference prompt text"),
        ("no reference", "no reference picture"),
        ("no lock", "no locked reference image"),
    ] {
        let mut o = opts(&r, &r.join("out"));
        o.author_model = "claude-sonnet-5-5".into();
        match what {
            "reviewer claude-haiku-5" => o.reviewer_model = "claude-haiku-5".into(),
            "reviewer gpt-6.0-sol" => o.reviewer_model = "gpt-6.0-sol".into(),
            "no prompt" => o.prompt = None,
            "no prompt text" => o.reference_prompt = String::new(),
            "no reference" => o.reference = None,
            _ => o.locked_sha256 = None,
        }
        let e = export(&o).err().unwrap();
        assert!(e.contains("own version, not certified") && e.contains(want), "{what}: {e}");
    }
    // Evani.app takes a reference prompt of at most 1500 characters: pack refuses a longer one up front
    // (Gothic Cloud layers was 1,603 and its column could never be sent), and takes exactly 1500.
    for (n, refused) in [(1500, false), (1501, true), (1603, true)] {
        let mut o = opts(&r, &r.join("out"));
        o.author_model = "claude-sonnet-5-5".into();
        o.reference_prompt = "x".repeat(n);
        let e = export(&o).err().unwrap_or_default();
        assert_eq!(e.contains("Evani.app takes plain text of 40 to 1500"), refused, "{n} characters: {e}");
        if refused {
            assert!(e.contains(&format!("is {n} characters")) && e.contains("ref_classes.json"), "{e}");
        }
    }
    let _ = std::fs::remove_dir_all(&r);
}

/// Tab 1.5.89: the package carries the certified prompt, the lock and the helper threads, and
/// `commons submission` turns it into the pending-approval record (trust v2) for Evani.App's
/// submit tool, whoever authored it; a package that isn't certified is refused with the reason.
#[test]
fn a_certified_package_becomes_a_pending_approval_submission() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    let r = repo("submission", &|_| {});
    let mut o = opts(&r, &r.join("out"));
    o.author_model = "claude-sonnet-5-5".into(); // NOT on the trusted list: it must not matter
    let ex = export(&o).unwrap();
    let m = verify(&ex.dir).unwrap().manifest;
    assert_eq!(m["reference"]["prompt_id"], "rocks-pebbles@photoreal/prompt");
    assert_eq!(m["reference"]["prompt_version"], 1);
    assert_eq!(m["reference"]["prompt_sha256"], sha_hex(b"a studio photo of pebbles"));
    assert_eq!(m["reference"]["locked"], true);
    assert_eq!(m["score"]["reviewer_thread"], "rev-thread-1");
    assert_eq!(m["score"]["author_thread"], "auth-thread-1");
    let l = crate::commons_trust::list().unwrap();
    let s = crate::commons_trust::submission_of(&ex.dir, &l).unwrap();
    assert_eq!(s["format"], "evani-commons-submission/1");
    assert_eq!(s["state"], "pending-approval");
    assert_eq!(s["approval"], "owner");
    let t = &s["trust"];
    assert_eq!(t["v"], 2);
    assert_eq!(t["certified"], true);
    assert_eq!(t["reviewer_model"], "gpt-6.1-sol");
    assert_eq!(t["reviewer_provider"], "openai");
    assert_eq!(t["reviewer_thread"], "rev-thread-1");
    assert_eq!(t["author_model"], "claude-sonnet-5-5");
    assert_eq!(t["author_trusted"], false);
    assert_eq!(t["prompt_id"], "rocks-pebbles@photoreal/prompt");
    assert_eq!(t["prompt_version"], 1);
    assert_eq!(t["reference_locked"], true);
    assert_eq!(t["reference_sha256"], m["reference"]["sha256"]);
    assert_eq!(t["approval"], "owner");
    assert!(s.get("approved").is_none() && t.get("auto_approve").is_none(), "no approval of any kind: {s}");
    // the same package with its reviewer, thread, prompt or lock changed is refused (the content hash
    // is redone, so only the trust rule can refuse it)
    for (field, value, want) in [
        ("reviewer_model", json!("claude-haiku-5"), "reviewer:"),
        ("reviewer_thread", json!(""), "no reviewer helper thread"),
        ("prompt_id", Value::Null, "no certified reference prompt"),
        ("locked", Value::Null, "locked reference image"),
    ] {
        let d = r.join(format!("pkg-{field}"));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        for f in list_files(&ex.dir).unwrap() {
            let to = d.join(&f);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::copy(ex.dir.join(&f), &to).unwrap();
        }
        let mut mm = m.clone();
        let sect = if field.starts_with("reviewer") { "score" } else { "reference" };
        if field == "prompt_id" {
            // the three go together: a package with none of them names no certified prompt
            for f in ["prompt_id", "prompt_version", "prompt_sha256"] {
                mm[sect].as_object_mut().unwrap().remove(f);
            }
        } else if value.is_null() {
            mm[sect].as_object_mut().unwrap().remove(field);
        } else {
            mm[sect][field] = value;
        }
        mm["content_hash"] = json!("");
        std::fs::write(d.join("commons.json"), serde_json::to_string_pretty(&mm).unwrap()).unwrap();
        let h = content_hash(&d).unwrap();
        mm["content_hash"] = json!(h);
        std::fs::write(d.join("commons.json"), serde_json::to_string_pretty(&mm).unwrap()).unwrap();
        let e = crate::commons_trust::submission_of(&d, &l).err().unwrap_or_else(|| panic!("{field}: not refused"));
        assert!(e.contains("commons submission refused") && e.contains(want), "{field}: {e}");
    }
    let _ = std::fs::remove_dir_all(&r);
}

/// Tab 1.5.93 (roundsend.js): a round sent again (a reload or crash mid-send, a retry, a package
/// packed again because its folder was gone) must be the SAME package, so Evani.App answers
/// "already" by its content hash and the owner never gets two pending versions of one round.
/// The same round packed twice has one content hash and one submission record; a trusted
/// re-score of it (another score, the reviewer helper that answered) is another package whose
/// trust block names that helper, still waiting for the owner's approval.
#[test]
fn the_same_round_packed_again_is_the_same_submission() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    let r = repo("submission-again", &|_| {});
    let l = crate::commons_trust::list().unwrap();
    let a = export(&opts(&r, &r.join("out1"))).unwrap();
    let b = export(&opts(&r, &r.join("out2"))).unwrap();
    let (pa, pb) = (verify(&a.dir).unwrap(), verify(&b.dir).unwrap());
    assert_eq!(pa.content_hash, pb.content_hash, "the same round packed twice must be one package");
    let sa = crate::commons_trust::submission_of(&a.dir, &l).unwrap();
    let sb = crate::commons_trust::submission_of(&b.dir, &l).unwrap();
    assert_eq!(sa["content_hash"], sb["content_hash"]);
    assert_eq!(sa["trust"], sb["trust"], "one round, one trust block");
    assert_eq!(sa["state"], "pending-approval");
    // the trusted re-score of that round: its own score, the helper that answered it
    let mut o = opts(&r, &r.join("out3"));
    o.score = Some(4.0);
    o.reviewer_thread = "rev-thread-rescore".into();
    let c = export(&o).unwrap();
    let sc = crate::commons_trust::submission_of(&c.dir, &l).unwrap();
    assert_ne!(sc["content_hash"], sa["content_hash"], "a re-score is another package");
    assert_eq!(sc["trust"]["reviewer_thread"], "rev-thread-rescore");
    assert_eq!(sc["state"], "pending-approval");
    assert_eq!(sc["approval"], "owner");
    assert_eq!(verify(&c.dir).unwrap().manifest["score"]["value"], 4.0);
    let _ = std::fs::remove_dir_all(&r);
}

// ---------- what packs, imports (2026-11-19) ----------
//
// The first Evani Library build on the test site stopped on a version (a test account's
// cube) with an empty patch.diff, empty code.paths and no code.folded: the site took it, the
// importer refused it. These tests hold the one rule: everything `commons export` makes is
// importable at its own engine commit by the importer itself, and a package that changes no
// code (settings alone) is refused by verify, `commons importable`, `commons submission`
// and `commons import` alike.

/// A copy of package `from` in `to` with its manifest changed by `edit` (and `files` written
/// over, files under `drop` left out), its content hash redone, so only the rule under test
/// can refuse it.
fn repacked(from: &Path, to: &Path, files: &[(&str, &[u8])], drop: &[&str], edit: &dyn Fn(&mut Value)) -> PathBuf {
    let _ = std::fs::remove_dir_all(to);
    for f in list_files(from).unwrap() {
        if drop.iter().any(|d| f.starts_with(d)) {
            continue;
        }
        let t = to.join(&f);
        std::fs::create_dir_all(t.parent().unwrap()).unwrap();
        std::fs::copy(from.join(&f), &t).unwrap();
    }
    for (f, b) in files {
        std::fs::write(to.join(f), b).unwrap();
    }
    let mut m: Value = serde_json::from_str(&std::fs::read_to_string(to.join("commons.json")).unwrap()).unwrap();
    edit(&mut m);
    m["content_hash"] = json!("");
    std::fs::write(to.join("commons.json"), serde_json::to_string_pretty(&m).unwrap()).unwrap();
    m["content_hash"] = json!(content_hash(to).unwrap());
    std::fs::write(to.join("commons.json"), serde_json::to_string_pretty(&m).unwrap()).unwrap();
    to.to_path_buf()
}

#[test]
fn what_packs_imports_a_normal_round_at_its_own_engine_commit() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    let r = repo("packs-imports", &|_| {});
    let ex = export(&opts(&r, &r.join("out"))).unwrap();
    let m = verify(&ex.dir).unwrap().manifest;
    let base = m["engine"]["commit"].as_str().unwrap().to_string();
    // the check: the importer's own plan at the package's engine commit, read from git
    let i = importable(&r, &ex.dir, None).unwrap();
    assert_eq!(i.at, base);
    assert!(i.at_base && i.merged.is_empty() && i.already.is_empty(), "{i:?}");
    assert_eq!(i.written.len(), 6, "{i:?}");
    // and the real import into a clean checkout of that commit writes exactly those files,
    // each equal to the round's own
    let d = clone(&r, "packs-imports-dest");
    run(&d, &["checkout", "-q", &base]);
    let res = import(&ex.dir, &imp(&d), &no_check).unwrap();
    let mut a = res.written.clone();
    let mut b = i.written.clone();
    a.sort();
    b.sort();
    assert_eq!(a, b, "the check and the import plan the same files");
    for p in m["code"]["paths"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()) {
        let want = git_show(&r, "col", p).unwrap();
        let got = std::fs::read(d.join(p)).ok();
        assert_eq!(got.as_deref().map(|b| lf(b).0), want, "{p}: the import is the round");
    }
    // the submission check runs it too, and says so in the record
    let l = crate::commons_trust::list().unwrap();
    let s = crate::commons_trust::submission_checked(&r, &ex.dir, &l).unwrap();
    assert_eq!(s["import"]["importable"], true);
    assert_eq!(s["import"]["at"], base);
    assert_eq!(s["state"], "pending-approval");
    let _ = std::fs::remove_dir_all(&r);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_settings_only_round_is_never_packed() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    // the round changes no library code (only notes): settings alone (--params) never make a version
    let r = repo("settings-only", &|r: &Path| {
        run(r, &["checkout", "-q", "main", "--", "crates", "catalog"]);
        let _ = std::fs::remove_file(r.join("crates/evani-procedural-lib/src/pebbles.rs"));
    });
    let e = export(&opts(&r, &r.join("out"))).err().expect("a round with no code change was packed");
    assert!(e.contains("nothing in the procedural library or material crates changed"), "{e}");
    assert!(!r.join("out").exists() || list_files(&r.join("out")).unwrap().is_empty(), "nothing is left in the out folder");
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn a_package_that_changes_no_code_is_refused_by_every_check() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    let r = repo("no-code", &|_| {});
    let ex = export(&opts(&r, &r.join("out"))).unwrap();
    // the test site's cube: an empty patch, empty code.paths and files, no code.folded, {} params
    let d = repacked(&ex.dir, &r.join("cube-like"), &[("patch.diff", b""), ("params.json", b"{}\n")], &["code/"], &|m: &mut Value| {
        m["code"]["paths"] = json!([]);
        m["code"]["files"] = json!([]);
        m["code"]["bytes"] = json!(0);
        m["code"]["sha256"] = json!(sha_hex(b""));
        m["engine"]["base_blobs"] = json!({});
    });
    let v = verify(&d).err().expect("verify took a package that changes nothing");
    assert!(v.contains("it changes no code") && !v.contains("don't match code.paths"), "{v}");
    let i = importable(&r, &d, None).err().unwrap();
    assert!(i.contains("it changes no code"), "{i}");
    let l = crate::commons_trust::list().unwrap();
    let s = crate::commons_trust::submission_checked(&r, &d, &l).err().unwrap();
    assert!(s.starts_with("commons submission refused:") && s.contains("it changes no code"), "{s}");
    let dest = clone(&r, "no-code-dest");
    let before = snapshot(&dest);
    assert!(import(&d, &imp(&dest), &no_check).err().unwrap().contains("it changes no code"));
    assert_eq!(snapshot(&dest), before, "nothing written");
    let _ = std::fs::remove_dir_all(&r);
    let _ = std::fs::remove_dir_all(&dest);
}

#[test]
fn importable_proves_the_package_matches_its_engine_commit() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    let r = repo("import-proof", &|_| {});
    let ex = export(&opts(&r, &r.join("out"))).unwrap();
    let col = git_s(&r, &["rev-parse", "col"]).unwrap();
    // a package naming the round's own commit as its engine: there it changes nothing
    let d = repacked(&ex.dir, &r.join("wrong-engine"), &[], &[], &|m: &mut Value| {
        m["engine"]["commit"] = json!(col);
    });
    let e = importable(&r, &d, None).err().unwrap();
    assert!(e.contains("would change no file") || e.contains("can't be adopted"), "{e}");
    // an engine commit this project doesn't have can't be proved
    let d2 = repacked(&ex.dir, &r.join("unknown-engine"), &[], &[], &|m: &mut Value| {
        m["engine"]["commit"] = json!("0123456789abcdef0123456789abcdef01234567");
    });
    assert!(importable(&r, &d2, None).err().unwrap().contains("isn't in this project's history"));
    // a later engine that changed the same lines: imports at its base, clashes at the later one
    run(&r, &["checkout", "-q", "main"]);
    put(&r, "crates/evani-procedural-lib/src/rocks.rs", &rocks(&[(5, "pub fn f5() -> f32 { 9.0 }")]));
    run(&r, &["commit", "-q", "-am", "engine moves on"]);
    let later = git_s(&r, &["rev-parse", "main"]).unwrap();
    assert!(importable(&r, &ex.dir, None).is_ok());
    let c = importable(&r, &ex.dir, Some(&later)).err().unwrap();
    assert!(c.contains("can't be adopted") && c.contains("rocks.rs"), "{c}");
    // a later engine that changed the file elsewhere: merged, still importable there
    run(&r, &["reset", "-q", "--hard", "HEAD~1"]);
    put(&r, "crates/evani-procedural-lib/src/rocks.rs", &rocks(&[(15, "pub fn f15() -> f32 { 15.5 }")]));
    run(&r, &["commit", "-q", "-am", "engine moves on elsewhere"]);
    let later2 = git_s(&r, &["rev-parse", "main"]).unwrap();
    let ok = importable(&r, &ex.dir, Some(&later2)).unwrap();
    assert!(!ok.at_base && ok.merged.iter().any(|p| p.ends_with("rocks.rs")), "{ok:?}");
    let _ = std::fs::remove_dir_all(&r);
}

/// 2026-11-21 (the owner: "we run a trust system we do not need to check anything in the server"):
/// a certified pack carries the author's own studio shot. Its JPEG travels byte for byte (no
/// re-shoot, no re-encode, even at the full 1536 px the studio shoots); a PNG becomes one JPEG of
/// the author's own pixels, and every picture records the file the author sent.
#[test]
fn a_trusted_pack_carries_the_authors_own_picture_byte_for_byte() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    let r = repo("own-picture", &|_| {});
    let mut o = opts(&r, &r.join("out"));
    // The author's own shot, as a JPEG at the studio's full size (over the 1024 px a PNG is scaled to).
    let (author, w, h) = picture_jpeg(&png(1536, 1024), 2048).unwrap();
    assert_eq!((w, h), (1536, 1024));
    let shot = r.join("pics").join("round4.jpg");
    std::fs::write(&shot, &author).unwrap();
    let close = r.join("pics").join("r4-close.png");
    o.pictures = vec![(Some(4), Some(0), shot.clone()), (Some(4), Some(1), close.clone())];
    let ex = export(&o).unwrap();
    let pkg = verify(&ex.dir).unwrap();
    // Same bytes: the package's view 0 is exactly the file the author sent.
    let packed = std::fs::read(ex.dir.join("rounds/round4.jpg")).unwrap();
    assert_eq!(packed, author, "the author's own picture must travel unchanged");
    let pics = pkg.manifest["pictures"].as_array().unwrap();
    assert_eq!(pics[0]["as_sent"], true);
    assert_eq!(pics[0]["source_sha256"], sha_hex(&author));
    assert_eq!(pics[0]["sha256"], sha_hex(&author));
    assert_eq!((pics[0]["width"].as_u64(), pics[0]["height"].as_u64()), (Some(1536), Some(1024)));
    // A PNG: one JPEG of the author's own pixels, traced to the file the author sent.
    let png_sent = std::fs::read(&close).unwrap();
    assert_eq!(pics[1]["as_sent"], false);
    assert_eq!(pics[1]["source_sha256"], sha_hex(&png_sent));
    let jpg = std::fs::read(ex.dir.join("rounds/round4-v1.jpg")).unwrap();
    assert_eq!(picture_difference(&png_sent, &jpg).unwrap().map(|d| d < SAME_PICTURE_MAX), Some(true), "the same picture, not another shot");
    // Packing again gives the same package (nothing re-shot, nothing random).
    assert_eq!(export(&o).unwrap().content_hash, ex.content_hash);
    // Still a certified submission: the trust checks are kept.
    let l = crate::commons_trust::list().unwrap();
    assert_eq!(crate::commons_trust::submission_of(&ex.dir, &l).unwrap()["trust"]["certified"], true);
    let _ = std::fs::remove_dir_all(&r);
}

/// 2026-11-21 (column 69 round 3 and column 76 round 1, refused four times each): a pack for
/// Load in Evani.dev needs no certification, through `--local-only`; it is marked, and the
/// submission check (the one before any upload) refuses it, so it can never be sent.
#[test]
fn a_local_only_pack_needs_no_certification_and_can_never_be_sent() {
    if !git_ok() {
        eprintln!("skipped: no git");
        return;
    }
    let r = repo("local-only", &|_| {});
    let mut o = opts(&r, &r.join("out"));
    o.prompt = None; // no certified reference prompt, as those rounds
    let e = export(&o).err().unwrap();
    assert!(e.contains("not certified"), "{e}");
    o.local_only = true;
    let ex = export(&o).unwrap();
    let m = verify(&ex.dir).unwrap().manifest;
    assert_eq!(m["local_only"], true);
    let l = crate::commons_trust::list().unwrap();
    let why = crate::commons_trust::submission_of(&ex.dir, &l).err().unwrap();
    assert!(why.contains("local-only") && why.contains("never sent") && why.contains("Nothing is uploaded"), "{why}");
    assert!(crate::commons_trust::submission_checked(&r, &ex.dir, &l).is_err());
    // Even a local pack of a certified round is never sent.
    let mut c = opts(&r, &r.join("out-c"));
    c.local_only = true;
    let exc = export(&c).unwrap();
    assert!(crate::commons_trust::submission_of(&exc.dir, &l).is_err());
    // Without the flag nothing changes: the manifest has no local_only.
    let plain = export(&opts(&r, &r.join("out-p"))).unwrap();
    assert!(verify(&plain.dir).unwrap().manifest.get("local_only").is_none());
    // The flag is read from the command line; a local pack goes to .evani/commons/local by default.
    let a: Vec<String> = ["--asset", "rocks-pebbles", "--local-only"].iter().map(|s| s.to_string()).collect();
    let p = ExportOpts::from_args(&r, &a).unwrap();
    assert!(p.local_only && p.out.ends_with(".evani/commons/local"));
    let _ = std::fs::remove_dir_all(&r);
}

// ---------- E-2: one answer for every command, and the local index (`commons status`) ----------

use crate::commons_outcome::{self as outcome, Cmd, Outcome};

#[test]
fn an_answer_has_one_shape_and_its_exit_code() {
    let done = Outcome::Done(json!({ "version": "abc" }));
    assert_eq!(done.json(), json!({ "ok": true, "proof": { "version": "abc" } }));
    assert_eq!(done.exit_code(), 0);
    let again = Outcome::Already(json!({ "version": "abc" }));
    assert_eq!(again.json(), json!({ "ok": true, "already": true, "proof": { "version": "abc" } }));
    assert_eq!(again.exit_code(), 0);
    let no = Outcome::no("over-triangle-budget", "106,096 triangles;\n  the limit is 100,000");
    assert_eq!(no.json(), json!({ "ok": false, "refused": { "code": "over-triangle-budget", "words": "106,096 triangles; the limit is 100,000", "final": true } }));
    assert_eq!(no.exit_code(), 2);
    let later = Outcome::wait("lock-held", "another fold is running", 30);
    assert_eq!(later.json(), json!({ "ok": false, "wait": { "reason": "lock-held", "words": "another fold is running", "retry_after_s": 30 } }));
    assert_eq!(later.exit_code(), 4);
    // A wait code is a wait however it is made; an unknown code is never a final refusal.
    assert!(matches!(Outcome::no("main-checkout-overlap", "x"), Outcome::Wait { .. }));
    assert_eq!(Outcome::no("no-such-code", "x").json()["refused"], json!({ "code": "error", "words": "x", "final": false }));
    // The table: each code once, plain words, and every code the design names is there.
    let mut seen = BTreeSet::new();
    for c in outcome::CODES {
        assert!(seen.insert(c.code), "{} is listed twice", c.code);
        assert!(c.code.bytes().all(|b| b.is_ascii_lowercase() || b == b'-') && !c.means.is_empty(), "{}", c.code);
        assert!(!(c.wait && c.is_final), "{}: a wait is never final", c.code);
    }
    for c in ["over-triangle-budget", "path-not-allowed", "unsafe-code", "no-stats", "picture-hash-mismatch", "no-change", "not-certified", "merge-conflict", "check-failed", "main-checkout-overlap", "lock-held", "conflict", "not-a-package", "changes-no-code"] {
        assert!(outcome::code(c).is_some(), "{c}");
    }
    assert!(outcome::code("main-checkout-overlap").is_some_and(|c| c.wait) && outcome::code("lock-held").is_some_and(|c| c.wait));
}

#[test]
fn every_refusal_of_export_and_import_has_a_code() {
    if !git_ok() {
        return;
    }
    // (a) Real refusals, provoked on the fixtures the older tests use.
    let pack = |name: &str, extra: &dyn Fn(&Path), tune: &dyn Fn(&Path, &mut ExportOpts)| -> &'static str {
        let r = repo(name, extra);
        let mut o = opts(&r, &r.join("out"));
        tune(&r, &mut o);
        let e = export(&o).err().unwrap_or_else(|| panic!("{name}: expected a refusal"));
        let _ = std::fs::remove_dir_all(&r);
        outcome::classify(Cmd::Pack, &e)
    };
    let same = |_: &Path| {};
    assert_eq!(pack("code-self", &same, &|_, o| o.independent = false), "not-independent");
    assert_eq!(pack("code-trust", &same, &|_, o| o.reviewer_model = "claude-sonnet-5-5".into()), "not-certified");
    assert_eq!(pack("code-author", &same, &|_, o| o.author_model = String::new()), "bad-arguments");
    assert_eq!(
        pack("code-big", &same, &|r, o| {
            std::fs::write(r.join("pics/big.json"), "{\"triangles\": 106096}").unwrap();
            o.stats = Some(r.join("pics/big.json"));
        }),
        "over-triangle-budget"
    );
    assert_eq!(
        pack("code-nostats", &same, &|r, o| {
            std::fs::write(r.join("pics/none.json"), "{}").unwrap();
            o.stats = Some(r.join("pics/none.json"));
        }),
        "no-stats"
    );
    assert_eq!(
        pack("code-count", &same, &|_, o| {
            o.stats = None;
            o.counter = Some(std::sync::Arc::new(|_: &crate::commons_stats::Count| Err("cargo could not build".to_string())));
        }),
        "count-failed"
    );
    assert_eq!(pack("code-unsafe", &|r| put(r, "crates/evani-procedural-lib/src/pebbles.rs", "pub fn p() {\n    let _ = std::process::Command::new(\"calc\");\n}\n"), &|_, _| {}), "unsafe-code");
    assert_eq!(pack("code-dep", &|r| put(r, "crates/evani-procedural-lib/Cargo.toml", &format!("{LIB_TOML}\n[dependencies]\nleftpad = \"1\"\n")), &|_, _| {}), "new-dependency");
    assert_eq!(pack("code-lock", &|r| put(r, "Cargo.lock", "# changed\n"), &|_, _| {}), "new-dependency");
    assert_eq!(pack("code-build", &|r| put(r, "crates/evani-procedural-lib/build.rs", "fn main() {}\n"), &|_, _| {}), "path-not-allowed");
    assert_eq!(pack("code-nochange", &same, &|_, o| o.base = Some("col".into())), "no-change");
    // The main branch's first commit given as the round: nothing is under it to be a change on.
    assert_eq!(pack("code-first", &same, &|_, o| o.commit = "main".into()), "no-change");
    assert_eq!(pack("code-area", &same, &|_, o| o.area = Some("private".into())), "bad-arguments");
    // Import: not a package (changed after it was made), a conflict, a check that turns unclean.
    let r = repo("code-import", &|_| {});
    let ex = export(&opts(&r, &r.join("out"))).unwrap();
    let d = clone(&r, "code-import-dest");
    std::fs::write(d.join("crates/evani-procedural-lib/src/rocks.rs"), rocks(&[(5, "pub fn f5() -> f32 { 9.0 }")])).unwrap();
    assert_eq!(outcome::classify(Cmd::Import, &import(&ex.dir, &imp(&d), &no_check).err().unwrap()), "conflict");
    let d2 = clone(&r, "code-import-undo");
    let calls = Cell::new(0);
    let check = |_: &Path| -> i32 {
        calls.set(calls.get() + 1);
        i32::from(calls.get() != 1)
    };
    let mut o = imp(&d2);
    o.check = true;
    assert_eq!(outcome::classify(Cmd::Import, &import(&ex.dir, &o, &check).err().unwrap()), "check-failed");
    put(&ex.dir, "run.sh", "echo hi\n");
    assert_eq!(outcome::classify(Cmd::Import, &import(&ex.dir, &imp(&d2), &no_check).err().unwrap()), "not-a-package");
    assert_eq!(outcome::classify(Cmd::Import, &format!("commons: x is not a usable package: {NO_CHANGE}")), "changes-no-code");
    assert_eq!(outcome::classify(Cmd::Pack, &format!("commons: x is not a usable package: {NO_CHANGE}")), "no-change");
    for dir in [r, d, d2] {
        let _ = std::fs::remove_dir_all(dir);
    }
    // (b) Every sentence the source can refuse with: each quoted text that says "refused", or opens
    // with a command's name, has a code of its own. A new refusal with no rule fails here.
    // Not refusals: what a command prints when it went through, and its usage line.
    const NOT_REFUSALS: &[&str] = &[
        "commons export: {} ({})",
        "commons import <folder> [--root <project>]",
        "commons import: {} written, {} already as the version, {} merged",
        "commons importable <folder> [--at <commit>] [--json]",
        "commons importable: yes at engine {}{}: {} file(s) written, {} already as the version, {} merged",
    ];
    // Wrappers: the reason is the sentence put inside (each of those has its own code).
    const WRAPPERS: &[&str] = &[
        "commons export refused (server preflight): {why}",
        "commons export refused: {why}",
        "commons export refused:\\n  {}",
        "commons submission refused: {why}. Nothing is uploaded; only a round reviewed by a trusted model against the item's certified prompt and locked reference goes to Evani.app, and it waits for the owner's approval there",
        "commons submission refused: the package's reference prompt: {e}",
        "commons submission refused",
        "commons submission refused: {}. Nothing is uploaded",
    ];
    // The tool's own faults: `error`, said out loud (the same call may work later; never a final refusal).
    const TOOL_FAULTS: &[&str] = &[
        "commons export: `{}`: the diff doesn't rebuild the version's file (a bug in the exporter: please report it)",
        "commons export: a folded round lost its fold",
        "commons import failed and was undone (nothing changed): {e}",
    ];
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut seen = 0;
    for file in ["commons.rs", "commons_trust.rs", "commons_setup.rs"] {
        let text = std::fs::read_to_string(src.join(file)).unwrap();
        // (up to the file's own tests: the last `#[cfg(test)]`)
        let text = text.rsplit_once("#[cfg(test)]").map_or(text.as_str(), |(a, _)| a);
        for line in text.lines().filter(|l| !l.trim_start().starts_with("//")) {
            let mut rest = line;
            while let Some(a) = rest.find('"') {
                let body = &rest[a + 1..];
                let mut end = None;
                let mut esc = false;
                for (i, ch) in body.char_indices() {
                    if esc {
                        esc = false;
                    } else if ch == '\\' {
                        esc = true;
                    } else if ch == '"' {
                        end = Some(i);
                        break;
                    }
                }
                let Some(b) = end else { break };
                let lit = &body[..b];
                rest = &body[b + 1..];
                let l = lit.to_lowercase();
                if l.contains(" refused") || l.starts_with("commons export:") || l.starts_with("commons import") || l.starts_with("this version") {
                    seen += 1;
                    if NOT_REFUSALS.contains(&lit) || WRAPPERS.contains(&lit) {
                        continue;
                    }
                    for cmd in [Cmd::Pack, Cmd::Import] {
                        let code = outcome::classify(cmd, lit);
                        assert_eq!(code == "error", TOOL_FAULTS.contains(&lit), "{file}: the refusal `{lit}` has the code `{code}` (give it a rule in commons_outcome.rs `classify`)");
                    }
                }
            }
        }
    }
    assert!(seen >= 40, "the scan found only {seen} sentences: it no longer reads the sources");
    // An unknown sentence is an error that may pass, never a final refusal.
    assert_eq!(outcome::classify(Cmd::Pack, "git rev-parse failed: fatal: bad object"), "error");
    assert!(matches!(Outcome::from_words(Cmd::Pack, "git rev-parse failed"), Outcome::Refused { is_final: false, .. }));
}

#[test]
fn status_lists_every_block_the_library_holds() {
    if !git_ok() {
        return;
    }
    let r = repo("status", &|_| {});
    // Nothing recorded yet: the library's one asset, in the library's style, with no version.
    let o = outcome::status(&r);
    let p = o.proof().expect("status answers");
    assert_eq!(p["format"], outcome::STATUS_FORMAT);
    assert_eq!(p["counts"], json!({ "blocks": 1, "with_version": 0 }));
    let b = &p["blocks"][0];
    assert_eq!((b["block"].as_str(), b["version"].is_null(), b["source"].as_str(), b["in_library"].as_bool()), (Some("rocks-pebbles@photoreal"), true, Some("library"), Some(true)));
    assert_eq!(p["engine"]["commit"].as_str().unwrap(), git_s(&r, &["rev-parse", "HEAD"]).unwrap());
    // A version imported into a copy of the engine: listed with its version, hash and score.
    let ex = export(&opts(&r, &r.join("out"))).unwrap();
    let d = clone(&r, "status-dest");
    import(&ex.dir, &imp(&d), &no_check).unwrap();
    let p2 = outcome::status(&d);
    let p2 = p2.proof().unwrap();
    assert_eq!(p2["counts"], json!({ "blocks": 1, "with_version": 1 }));
    let b = &p2["blocks"][0];
    assert_eq!(b["block"], "rocks-pebbles@photoreal");
    assert_eq!(b["version"].as_str().unwrap(), &ex.content_hash.trim_start_matches("sha256:")[..12]);
    assert_eq!(b["content_hash"].as_str().unwrap(), ex.content_hash);
    assert_eq!((b["source"].as_str(), b["score"]["stars"].as_f64(), b["name"].as_str()), (Some("import"), Some(3.5), Some("Pebbles")));
    // A block the newer record names (written by `commons fold`): its round and the main commit that holds it.
    let round = git_s(&r, &["rev-parse", "col"]).unwrap();
    run(&r, &["merge", "-q", "--no-ff", "-m", "fold: pebbles round 4", "col"]);
    let fold = git_s(&r, &["rev-parse", "HEAD"]).unwrap();
    put(&r, "catalog/procedural/commons.json", &format!("{{\"format\": \"evani-commons-adopted/1\", \"adopted\": {{}}, \"local\": {{\"rocks-pebbles@voxel\": {{\"version\": \"0123456789ab\", \"content_hash\": \"sha256:x\", \"source\": \"fold\", \"round\": \"r_01\", \"round_commit\": \"{round}\", \"score\": {{\"stars\": 4.0, \"total\": 81.5}}, \"at\": \"2026-11-23T10:00:00Z\"}}}}}}\n"));
    let p3 = outcome::status(&r);
    let p3 = p3.proof().unwrap();
    assert_eq!(p3["counts"], json!({ "blocks": 2, "with_version": 1 }));
    let v = p3["blocks"].as_array().unwrap().iter().find(|b| b["block"] == "rocks-pebbles@voxel").unwrap();
    assert_eq!((v["commit"].as_str(), v["round"].as_str(), v["source"].as_str(), v["score"]["total"].as_f64()), (Some(fold.as_str()), Some("r_01"), Some("fold"), Some(81.5)));
    // A folder with no library is refused in plain words, with its code.
    let empty = tmp("status-empty");
    assert_eq!(outcome::status(&empty).code(), Some("no-library"));
    for dir in [r, d, empty] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// The main line read once gives, for every commit, the same holder as the
/// binary search of `git merge-base --is-ancestor` calls it replaced: merged
/// branches, a branch merged twice, a fast-forward, an unmerged branch, short
/// ids and an unknown id.
#[test]
fn main_line_holders_match_git_merge_base() {
    if !git_ok() {
        return;
    }
    let r = tmp("main-line");
    run(&r, &["init", "-q", "-b", "main"]);
    run(&r, &["config", "user.email", "t@example.com"]);
    run(&r, &["config", "user.name", "Test Maker"]);
    let n = Cell::new(0);
    let commit = |msg: &str| {
        n.set(n.get() + 1);
        put(&r, "f.txt", &format!("{}\n", n.get()));
        run(&r, &["add", "-A"]);
        run(&r, &["commit", "-q", "-m", msg]);
    };
    commit("m1");
    run(&r, &["checkout", "-q", "-b", "a"]);
    commit("a1");
    commit("a2");
    run(&r, &["checkout", "-q", "main"]);
    put(&r, "g.txt", "main\n");
    run(&r, &["add", "-A"]);
    run(&r, &["commit", "-q", "-m", "m2"]);
    run(&r, &["merge", "-q", "--no-ff", "-X", "theirs", "-m", "fold a", "a"]);
    run(&r, &["checkout", "-q", "a"]);
    commit("a3");
    run(&r, &["checkout", "-q", "main"]);
    run(&r, &["merge", "-q", "--no-ff", "-X", "theirs", "-m", "fold a again", "a"]);
    run(&r, &["checkout", "-q", "-b", "ff"]);
    commit("ff1");
    run(&r, &["checkout", "-q", "main"]);
    run(&r, &["merge", "-q", "--ff-only", "ff"]);
    commit("m3");
    run(&r, &["checkout", "-q", "-b", "open"]);
    commit("never merged");
    run(&r, &["checkout", "-q", "main"]);

    let head = git_s(&r, &["rev-parse", "HEAD"]).unwrap();
    let main = MainLine::read(&r, &head);
    let old_line: Vec<String> = git_out(&r, &["rev-list", "--first-parent", "--reverse", "HEAD"]).lines().map(str::to_string).collect();
    assert_eq!(main.line, old_line, "the line is git's first-parent line");
    let old = |c: &str| {
        let test = |x: &str| is_ancestor(&r, c, x).ok_or_else(|| "git".to_string());
        first_true(&old_line, 0, &test).ok().flatten().map(|i| old_line[i].clone())
    };
    let all = git_out(&r, &["rev-list", "--all"]);
    let mut held = 0;
    for c in all.lines() {
        let want = old(c);
        held += usize::from(want.is_some());
        assert_eq!(main.holder(&r, c), want, "holder of {c}");
        assert_eq!(main.holder(&r, &c[..10]), want, "holder of the short id {}", &c[..10]);
    }
    assert!(held >= 8, "the history has held commits ({held})");
    let open = git_s(&r, &["rev-parse", "open"]).unwrap();
    assert_eq!(main.holder(&r, &open), None, "a branch never merged is held by no main commit");
    assert_eq!(main.holder(&r, &"0".repeat(40)), None, "an unknown id is held by nothing");
    let _ = std::fs::remove_dir_all(&r);
}

/// `commons status` reads the history once: its git processes don't grow with
/// the recorded blocks (it once ran ~11 per block: ~12 minutes for 54 blocks
/// on a busy Windows PC, 2026-12-03).
#[test]
fn status_git_calls_do_not_grow_with_recorded_blocks() {
    if !git_ok() {
        return;
    }
    let r = repo("status-git-calls", &|_| {});
    let mut rounds = Vec::new();
    for i in 0..6 {
        run(&r, &["checkout", "-q", "-b", &format!("round-{i}"), "main"]);
        put(&r, &format!("rounds/{i}.txt"), "round\n");
        run(&r, &["add", "-A"]);
        run(&r, &["commit", "-q", "-m", &format!("round {i}")]);
        let rc = git_s(&r, &["rev-parse", "HEAD"]).unwrap();
        run(&r, &["checkout", "-q", "main"]);
        run(&r, &["merge", "-q", "--no-ff", "-m", &format!("fold round {i}"), &format!("round-{i}")]);
        rounds.push((rc, git_s(&r, &["rev-parse", "HEAD"]).unwrap()));
    }
    let record = |n: usize| {
        let local: Vec<String> = rounds[..n]
            .iter()
            .enumerate()
            .map(|(i, (rc, _))| format!("\"rocks-pebbles@style{i}\": {{\"version\": \"v{i}\", \"source\": \"fold\", \"round\": \"r_{i}\", \"round_commit\": \"{rc}\"}}"))
            .collect();
        put(&r, "catalog/procedural/commons.json", &format!("{{\"format\": \"evani-commons-adopted/1\", \"adopted\": {{}}, \"local\": {{{}}}}}\n", local.join(", ")));
    };
    let calls = |n: usize| {
        record(n);
        let before = GIT_CALLS.with(Cell::get);
        let o = outcome::status(&r);
        let used = GIT_CALLS.with(Cell::get) - before;
        let p = o.proof().expect("status answers").clone();
        for (i, (_, fold)) in rounds[..n].iter().enumerate() {
            let row = p["blocks"].as_array().unwrap().iter().find(|b| b["block"] == format!("rocks-pebbles@style{i}")).unwrap();
            assert_eq!(row["commit"].as_str(), Some(fold.as_str()), "round {i} is held by its fold");
        }
        used
    };
    let (one, six) = (calls(1), calls(6));
    assert_eq!(one, six, "git processes for 1 recorded block ({one}) and for 6 ({six})");
    assert!(six <= 6, "status starts {six} git processes; it reads the history once");
    let _ = std::fs::remove_dir_all(&r);
}

// ---------- E-3: `commons pack --round <bundle.json>` (one round, packed from its own record) ----------

use crate::commons_pack::{PackOpts, pack};

/// The round `repo` makes on `col`, as Evani.App's bundle of it: the record
/// (DESIGN 2.3) and its files, in `.evani/commons/rounds/<round id>/`.
fn bundle_at(r: &Path, edit: &dyn Fn(&mut Value)) -> PathBuf {
    let d = r.join(".evani/commons/rounds/r_01JTESTROUND0000000000000");
    std::fs::create_dir_all(&d).unwrap();
    let (pic, view, reference) = (png(1536, 1024), png(600, 400), png(1800, 1200));
    std::fs::write(d.join("picture.png"), &pic).unwrap();
    std::fs::write(d.join("view1.png"), &view).unwrap();
    std::fs::write(d.join("reference.png"), &reference).unwrap();
    std::fs::write(d.join("prompt.txt"), "a studio photo of pebbles\n").unwrap();
    std::fs::write(d.join("params.json"), "{\"kit.proc_field.pebbles_view\": 0, \"kit.rocks_pebbles.spread\": 1.25}").unwrap();
    std::fs::write(d.join("stats.json"), "{\"triangles\": 20000, \"vertices\": 1}").unwrap();
    let mut v = json!({
        "v": 1, "round": "r_01JTESTROUND0000000000000", "block": "rocks-pebbles@photoreal", "n": 4, "column": "proj-1:7", "install": "pc-1",
        "base": { "kind": "none" },
        "build": {
            "commit": git_s(r, &["rev-parse", "col"]).unwrap(), "merge_base": git_s(r, &["rev-parse", "col~1"]).unwrap(),
            "picture_sha256": sha_hex(&pic), "views_sha256": [sha_hex(&view)],
            "stats": { "triangles": 20000, "tier": "high" },
            "author": { "seat": "seat-author-7", "model": "Opus 5.5 xhigh", "provider": "anthropic", "attested": true },
        },
        "review": {
            "total": 70.0, "cats": { "silhouette": 14, "structure": 14, "material": 14, "colour": 14, "lighting": 14 }, "stars": 3.5,
            "against": { "reference_sha256": sha_hex(&reference), "prompt_id": "rocks-pebbles@photoreal/prompt", "prompt_version": 1, "prompt_sha256": sha_hex(b"a studio photo of pebbles"), "picture_sha256": sha_hex(&pic) },
            "reviewer": { "seat": "seat-reviewer-7", "model": "gpt-6.1-sol", "provider": "openai", "attested": true },
            "at": "2026-11-06T10:00:00Z",
        },
        "verdict": { "trusted": true, "beats_base": true, "why": "closer" },
        "render": { "scene": "pebbles", "view_param": "kit.proc_field.pebbles_view", "views": [0, 1], "size": "1536x1024" },
        "reference": { "generator": "OpenAI (ChatGPT image)" },
        "paths": { "picture": "picture.png", "views": ["view1.png"], "stats": "stats.json", "reference": "reference.png", "prompt": "prompt.txt", "params": "params.json" },
    });
    edit(&mut v);
    // (the stats file is the record's own count, whatever the test made it)
    if let Some(n) = v["build"]["stats"]["triangles"].as_u64() {
        std::fs::write(d.join("stats.json"), format!("{{\"triangles\": {n}, \"vertices\": 1}}")).unwrap();
    }
    let f = d.join("bundle.json");
    std::fs::write(&f, serde_json::to_string_pretty(&v).unwrap()).unwrap();
    f
}

fn pack_to(r: &Path, bundle: &Path, out: &str, dry_run: bool) -> Outcome {
    pack(&PackOpts { root: r.to_path_buf(), bundle: bundle.to_path_buf(), out: Some(r.join(out)), dry_run, render_app: None, require_closeup: false }).0
}

#[test]
fn pack_is_the_same_before_and_after_fold() {
    if !git_ok() {
        return;
    }
    let r = repo("pack-fold", &|_| {});
    let b = bundle_at(&r, &|_| {});
    let first = pack_to(&r, &b, "out", false);
    assert!(matches!(first, Outcome::Done(_)), "{first:?}");
    let p1 = first.proof().unwrap().clone();
    let (round, base) = (git_s(&r, &["rev-parse", "col"]).unwrap(), git_s(&r, &["rev-parse", "col~1"]).unwrap());
    let dir = PathBuf::from(p1["dir"].as_str().unwrap());
    let m = verify(&dir).unwrap().manifest;
    assert_eq!(m["content_hash"], p1["content_hash"]);
    assert_eq!((m["engine"]["commit"].as_str(), m["version"]["commit"].as_str()), (Some(base.as_str()), Some(round.as_str())));
    assert_eq!((m["version"]["round"].as_u64(), m["version"]["column"].as_u64(), m["score"]["value"].as_f64()), (Some(4), Some(7), Some(3.5)));
    assert_eq!(m["score"]["categories"]["total"].as_f64(), Some(70.0));
    // What Evani.app's hand-in check reads from a packed round (its W-4): every picture names
    // the file the author sent by its hash (view 0 is the round's picture, view i its i-th
    // view), the five category scores are the review's, and both models are the record's.
    let record: Value = serde_json::from_str(&std::fs::read_to_string(&b).unwrap()).unwrap();
    let pictures = m["pictures"].as_array().unwrap();
    assert_eq!(pictures.len(), 2, "{pictures:?}");
    for p in pictures {
        let view = usize::try_from(p["view"].as_u64().unwrap()).unwrap();
        let sent = if view == 0 { &record["build"]["picture_sha256"] } else { &record["build"]["views_sha256"][view - 1] };
        assert_eq!(&p["source_sha256"], sent, "view {view}");
        // A PNG is packed as a JPEG: the package's file is not the author's bytes, and says so.
        assert!(p["as_sent"] == false && p["sha256"] != p["source_sha256"], "{p}");
    }
    assert_eq!(m["score"]["categories"]["scores"], record["review"]["cats"]);
    assert_eq!((m["score"]["reviewer_model"].as_str(), m["score"]["author_model"].as_str()), (Some("gpt-6.1-sol"), Some("Opus 5.5 xhigh")));
    assert_eq!(p1["version"].as_str().unwrap(), &p1["content_hash"].as_str().unwrap().trim_start_matches("sha256:")[..12]);
    assert_eq!((p1["round"].as_str(), p1["block"].as_str(), p1["triangles"].as_u64()), (Some("r_01JTESTROUND0000000000000"), Some("rocks-pebbles@photoreal"), Some(20000)));
    // A hand-in: the submission check takes the package as it is.
    let l = crate::commons_trust::list().unwrap();
    let sub = crate::commons_trust::submission_checked(&r, &dir, &l).unwrap();
    assert_eq!((sub["state"].as_str(), sub["trust"]["reviewer_thread"].as_str()), (Some("pending-approval"), Some("seat-reviewer-7")));
    // Twice is once: the same answer, marked `already`, and still one folder.
    let again = pack_to(&r, &b, "out", false);
    assert!(matches!(again, Outcome::Already(_)), "{again:?}");
    assert_eq!(again.proof().unwrap()["content_hash"], p1["content_hash"]);
    assert_eq!(std::fs::read_dir(r.join("out")).unwrap().flatten().filter(|e| e.path().is_dir()).count(), 1);
    // The fold: the main branch moves on, takes the round in, and moves on again.
    commit_on(&r, "main", &[("docs/a.md", "a\n")], "engine moves on");
    run(&r, &["merge", "-q", "--no-ff", "-m", "Join col: fold: pebbles round 4", "col"]);
    commit_on(&r, "main", &[("docs/b.md", "b\n")], "later");
    assert_eq!(git_s(&r, &["merge-base", "col", "main"]).unwrap(), round, "the round is folded");
    // The same bundle: the same package, byte for byte, with the round's own change in it.
    let after = pack_to(&r, &b, "out-after", false);
    assert!(matches!(after, Outcome::Done(_)), "{after:?}");
    let p2 = after.proof().unwrap();
    assert_eq!(p2["content_hash"], p1["content_hash"]);
    assert_eq!(snapshot(&PathBuf::from(p2["dir"].as_str().unwrap())), snapshot(&dir));
    let m2 = verify(Path::new(p2["dir"].as_str().unwrap())).unwrap().manifest;
    assert!(m2["code"]["folded"].is_null() && m2["version"]["fold"].is_null() && m2["code"]["bytes"].as_u64().unwrap() > 0);
    // --dry-run: the same hash, nothing kept.
    let dry = pack_to(&r, &b, "out-dry", true);
    assert_eq!(dry.proof().unwrap()["content_hash"], p1["content_hash"]);
    assert!(dry.proof().unwrap()["dir"].is_null() && !r.join("out-dry").exists());
    // What it replaces (F-39): the older command, asked the older way, now finds a folded round and
    // packs another thing, or refuses.
    let old = export(&opts(&r, &r.join("out-old")));
    assert!(old.map_or(true, |e| e.content_hash != p1["content_hash"].as_str().unwrap()));
    let _ = std::fs::remove_dir_all(&r);
}

/// An app manifest the main branch changes beyond its features (what a round may never do).
const APP_TOML: &str = "[package]\nname = \"material-view\"\nversion = \"0.1.0\"\n\n[features]\nrecipe-stone = []\n";

#[test]
fn a_round_that_merged_a_newer_main_packs_only_its_own_change() {
    if !git_ok() {
        return;
    }
    // Column 95's fault (2026-11-25): the round started on one engine, the main branch then changed
    // an app's Cargo.toml (c322228a), the round merged that main in, and its record still named the
    // engine it started on, so main's own change was refused as the round's new dependency.
    let r = repo("pack-merged-main", &|_| {});
    let started = git_s(&r, &["rev-parse", "col~1"]).unwrap();
    let own = pack_to(&r, &bundle_at(&r, &|_| {}), "out", true);
    let own = own.proof().unwrap_or_else(|| panic!("{own:?}")).clone();
    let newer = commit_on(&r, "main", &[("apps/material-view/Cargo.toml", &format!("{APP_TOML}\n[dependencies]\nleftpad = \"1\"\n"))], "main changes an app's manifest");
    run(&r, &["checkout", "-q", "col"]);
    run(&r, &["merge", "-q", "--no-ff", "-m", "Merge main into col", "main"]);
    run(&r, &["checkout", "-q", "main"]);
    let b = bundle_at(&r, &|v| v["build"]["merge_base"] = json!(started));
    // What the pack did before: the change from where the round started holds main's manifest.
    let mut old = opts(&r, &r.join("out-old"));
    old.base = Some(started.clone());
    old.commit = "col".into();
    assert_eq!(outcome::classify(Cmd::Pack, &export(&old).err().expect("main's manifest counted as the round's")), "new-dependency");
    // Now: measured on the main branch the round merged in, it is the round's own change, the same code.
    let p = pack_to(&r, &b, "out", true);
    let p = p.proof().unwrap_or_else(|| panic!("{p:?}")).clone();
    assert_eq!((p["merge_base"].as_str(), p["engine_base"].as_str()), (Some(started.as_str()), Some(newer.as_str())));
    assert_eq!((&p["code_sha256"], &p["files"]), (&own["code_sha256"], &own["files"]));
    // The same before and after its fold (the fold merges it --no-ff; main moves on after).
    let full = pack_to(&r, &b, "out-before", false);
    let before = full.proof().unwrap_or_else(|| panic!("{full:?}")).clone();
    run(&r, &["merge", "-q", "--no-ff", "-m", "fold: pebbles round 4", "col"]);
    commit_on(&r, "main", &[("docs/b.md", "b\n")], "later");
    let after = pack_to(&r, &b, "out-after", false);
    let after = after.proof().unwrap_or_else(|| panic!("{after:?}")).clone();
    assert_eq!((&after["content_hash"], &after["engine_base"]), (&before["content_hash"], &before["engine_base"]));
    let m = verify(Path::new(after["dir"].as_str().unwrap())).unwrap().manifest;
    assert_eq!(m["engine"]["commit"].as_str(), Some(newer.as_str()));
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn a_round_that_merged_a_newer_main_is_still_refused_for_its_own_new_dependency() {
    if !git_ok() {
        return;
    }
    // The round's own commit after the merge adds a dependency: refused as before.
    let r = repo("pack-merged-main-dep", &|_| {});
    let started = git_s(&r, &["rev-parse", "col~1"]).unwrap();
    commit_on(&r, "main", &[("docs/a.md", "a\n")], "main moves on");
    run(&r, &["checkout", "-q", "col"]);
    run(&r, &["merge", "-q", "--no-ff", "-m", "Merge main into col", "main"]);
    commit_on(&r, "col", &[("crates/evani-procedural-lib/Cargo.toml", &format!("{LIB_TOML}rocks-pebbles-wet = []\n\n[dependencies]\nleftpad = \"1\"\n"))], "the round adds a dependency");
    run(&r, &["checkout", "-q", "main"]);
    let o = pack_to(&r, &bundle_at(&r, &|v| v["build"]["merge_base"] = json!(started)), "out", true);
    assert_eq!(o.code(), Some("new-dependency"), "{o:?}");
    // And one that edits an app's manifest itself, after merging main: refused too.
    run(&r, &["checkout", "-q", "col"]);
    run(&r, &["reset", "-q", "--hard", "HEAD~1"]);
    commit_on(&r, "col", &[("apps/material-view/Cargo.toml", APP_TOML)], "the round edits an app's manifest");
    run(&r, &["checkout", "-q", "main"]);
    let o = pack_to(&r, &bundle_at(&r, &|v| v["build"]["merge_base"] = json!(started)), "out", true);
    assert_eq!(o.code(), Some("new-dependency"), "{o:?}");
    let _ = std::fs::remove_dir_all(&r);
    // A side branch the round merged is not the main branch: its change is the round's, and is read.
    let r = repo("pack-side-branch", &|_| {});
    let started = git_s(&r, &["rev-parse", "col~1"]).unwrap();
    run(&r, &["branch", "side", &started]);
    commit_on(&r, "side", &[("apps/material-view/Cargo.toml", &format!("{APP_TOML}\n[dependencies]\nleftpad = \"1\"\n"))], "a side branch adds a dependency");
    run(&r, &["checkout", "-q", "col"]);
    run(&r, &["merge", "-q", "--no-ff", "-m", "Merge side into col", "side"]);
    run(&r, &["checkout", "-q", "main"]);
    let o = pack_to(&r, &bundle_at(&r, &|v| v["build"]["merge_base"] = json!(started)), "out", true);
    assert_eq!(o.code(), Some("new-dependency"), "{o:?}");
    assert_eq!(crate::commons_pack::engine_base(&r, &started, "col"), started);
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn build_proof_includes_stats_and_preflight() {
    if !git_ok() {
        return;
    }
    let r = repo("pack-proof", &|_| {});
    // The build's own proof, before any review: the preflight. It names no version.
    let b = bundle_at(&r, &|v| v["review"] = Value::Null);
    let pre = pack_to(&r, &b, "out", true);
    let p = pre.proof().unwrap_or_else(|| panic!("{pre:?}")).clone();
    assert_eq!((p["preflight"].as_bool(), p["triangles"].as_u64(), p["dry_run"].as_bool()), (Some(true), Some(20000), Some(true)));
    assert_eq!(p["code_sha256"].as_str().map(str::len), Some(64));
    assert!(p["version"].is_null() && p["content_hash"].is_null() && p["dir"].is_null() && !r.join("out").exists());
    // Without --dry-run, a round with no review is not packed.
    let no = pack_to(&r, &b, "out", false);
    assert_eq!(no.code(), Some("not-certified"), "{no:?}");
    assert!(!r.join("out").exists());
    // The reviewed round packs the same code the preflight passed.
    let full = pack_to(&r, &bundle_at(&r, &|_| {}), "out", true);
    assert_eq!(full.proof().unwrap()["code_sha256"], p["code_sha256"]);
    assert!(full.proof().unwrap()["content_hash"].is_string() && full.proof().unwrap()["preflight"].is_null());
    // No stats: `no-stats`, final, reviewed or not. Nothing is counted in its place.
    for review in [true, false] {
        let b = bundle_at(&r, &|v| {
            v["build"]["stats"] = json!({ "tier": "high" });
            if !review {
                v["review"] = Value::Null;
            }
        });
        let o = pack_to(&r, &b, "out", true);
        assert!(matches!(&o, Outcome::Refused { code: "no-stats", is_final: true, .. }), "{o:?}");
    }
    // Over the limit for its kind.
    let big = pack_to(&r, &bundle_at(&r, &|v| v["build"]["stats"]["triangles"] = json!(106_096)), "out", true);
    assert!(matches!(&big, Outcome::Refused { code: "over-triangle-budget", is_final: true, .. }), "{big:?}");
    assert!(big.words().unwrap().contains("commons pack refused") && !big.words().unwrap().contains('\n'), "{big:?}");
    // Another count in the stats file than the record's.
    let b = bundle_at(&r, &|_| {});
    std::fs::write(b.with_file_name("stats.json"), "{\"triangles\": 19999}").unwrap();
    assert_eq!(pack_to(&r, &b, "out", true).code(), Some("picture-hash-mismatch"));
    // Another picture than the one recorded; a picture the review didn't score; a file that is gone.
    let b = bundle_at(&r, &|_| {});
    std::fs::write(b.with_file_name("picture.png"), png(64, 64)).unwrap();
    let o = pack_to(&r, &b, "out", true);
    assert!(matches!(&o, Outcome::Refused { code: "picture-hash-mismatch", is_final: true, .. }), "{o:?}");
    let o = pack_to(&r, &bundle_at(&r, &|v| v["review"]["against"]["picture_sha256"] = json!("0".repeat(64))), "out", true);
    assert_eq!(o.code(), Some("picture-hash-mismatch"), "{o:?}");
    let b = bundle_at(&r, &|_| {});
    std::fs::remove_file(b.with_file_name("view1.png")).unwrap();
    let o = pack_to(&r, &b, "out", true);
    assert!(matches!(&o, Outcome::Refused { code: "error", is_final: false, .. }), "{o:?}");
    // The receipt: an unconfirmed reviewer, an untrusted one, the author's own seat.
    let o = pack_to(&r, &bundle_at(&r, &|v| v["review"]["reviewer"]["attested"] = json!(false)), "out", true);
    assert_eq!(o.code(), Some("not-certified"), "{o:?}");
    let o = pack_to(&r, &bundle_at(&r, &|v| v["review"]["reviewer"]["model"] = json!("claude-sonnet-5-5")), "out", true);
    assert_eq!(o.code(), Some("not-certified"), "{o:?}");
    let o = pack_to(&r, &bundle_at(&r, &|v| v["review"]["reviewer"]["seat"] = json!("seat-author-7")), "out", true);
    assert_eq!(o.code(), Some("not-independent"), "{o:?}");
    // A bundle that can't be read, or lacks a field, says which.
    let o = pack_to(&r, &bundle_at(&r, &|v| v["build"]["merge_base"] = Value::Null), "out", true);
    assert!(o.code() == Some("bad-bundle") && o.words().unwrap().contains("build.merge_base"), "{o:?}");
    let o = pack_to(&r, &bundle_at(&r, &|v| v["paths"]["picture"] = json!("../picture.png")), "out", true);
    assert_eq!(o.code(), Some("bad-bundle"), "{o:?}");
    let o = pack_to(&r, &r.join("no-such-bundle.json"), "out", true);
    assert_eq!(o.code(), Some("bad-bundle"), "{o:?}");
    assert!(!r.join("out").exists(), "a dry run and a refusal keep nothing");
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn local_pack_is_never_a_handin() {
    if !git_ok() {
        return;
    }
    let r = repo("pack-local", &|_| {});
    let b = bundle_at(&r, &|_| {});
    let args = |extra: &[&str]| -> Vec<String> { ["--round", b.to_str().unwrap(), "--out", r.join("out").to_str().unwrap()].iter().chain(extra).map(|s| s.to_string()).collect() };
    // `commons pack` has no local mode: asked for one, it refuses and makes nothing.
    let (o, _) = crate::commons_pack::run(&r, &args(&["--local-only"]));
    assert!(matches!(&o, Outcome::Refused { code: "local-only", is_final: true, .. }), "{o:?}");
    assert!(!r.join("out").exists());
    // What it does make is a hand-in and says so nowhere else: no local mark in the package.
    let (o, text) = crate::commons_pack::run(&r, &args(&[]));
    let dir = PathBuf::from(o.proof().unwrap_or_else(|| panic!("{o:?}"))["dir"].as_str().unwrap());
    assert!(verify(&dir).unwrap().manifest.get("local_only").is_none() && text.contains("commons pack:"), "{text}");
    // A local pack is the other command's output; the check before any send refuses it, with its code.
    let mut lo = opts(&r, &r.join("local"));
    lo.local_only = true;
    let local = export(&lo).unwrap();
    let l = crate::commons_trust::list().unwrap();
    let why = crate::commons_trust::submission_checked(&r, &local.dir, &l).err().unwrap();
    assert_eq!(outcome::classify(Cmd::Pack, &why), "local-only", "{why}");
    assert!(crate::commons_trust::submission_checked(&r, &dir, &l).is_ok());
    // No bundle named: the usage, as a refusal with a code.
    assert_eq!(crate::commons_pack::run(&r, &[]).0.code(), Some("bad-arguments"));
    let _ = std::fs::remove_dir_all(&r);
}

/// The round record's other fields, which Evani.App's `bundle.json` also
/// carries (its A-2 artefacts step): none of them is the engine's to read.
fn app_fields(v: &mut Value) {
    v["built_from"] = json!([{ "block": "material:ground.soil.loam@photoreal", "version": "0123456789ab" }]);
    v["build"]["files"] = json!(["crates/evani-procedural-lib/src/rocks.rs"]);
    v["build"]["preflight"] = json!({ "code_sha256": "0".repeat(64), "at": "2026-11-06T09:00:00Z" });
    v["base"]["commit"] = json!("f".repeat(40));
    v["fold"] = json!({ "commit": "e".repeat(40), "at": "2026-11-06T11:00:00Z" });
    v["pack"] = json!({ "content_hash": format!("sha256:{}", "d".repeat(64)), "dir": "C:/nowhere" });
    v["send"] = json!({ "state": "sent", "receipt": { "id": "x" } });
    v["a_field_of_a_later_app"] = json!({ "any": [1, 2, 3] });
}

/// A bundle with those fields packs to the very package the plain one does:
/// the pack reads what "Pack a round" names and nothing else.
#[test]
fn a_bundle_with_the_records_other_fields_packs_the_same() {
    if !git_ok() {
        return;
    }
    let r = repo("pack-app-fields", &|_| {});
    let plain = pack_to(&r, &bundle_at(&r, &|_| {}), "out", true);
    let full = pack_to(&r, &bundle_at(&r, &app_fields), "out", true);
    assert!(matches!(plain, Outcome::Done(_)) && matches!(full, Outcome::Done(_)), "{plain:?} {full:?}");
    assert_eq!(plain.proof().unwrap()["content_hash"], full.proof().unwrap()["content_hash"]);
    assert_eq!(plain.proof(), full.proof());
    let _ = std::fs::remove_dir_all(&r);
}

// ---------- E-4: `commons fold --round <bundle.json>` (one lock, one command, safe to run twice) ----------

use crate::commons_fold::{FoldOpts, fold};

fn fold_opts(r: &Path, bundle: &Path) -> FoldOpts {
    FoldOpts { root: r.to_path_buf(), bundle: bundle.to_path_buf(), main: None, check: true, when: Some("2026-11-23T12:00:00Z".into()), render_app: None }
}

/// `repo`, with `.evani/` ignored as it is in a real project (the round's
/// bundle, the fold's lock and its worktree all lie under it, and none of them
/// is ever committed or counts as the owner's uncommitted work).
fn fold_repo(name: &str, round_extra: &dyn Fn(&Path)) -> PathBuf {
    let r = repo(name, round_extra);
    put(&r, ".git/info/exclude", ".evani/\n");
    r
}

/// What a fold may never leave behind: its lock, its worktree.
fn nothing_left(r: &Path) {
    assert!(!r.join(crate::commons_fold::LOCK).exists(), "the fold's lock is still there");
    assert!(!r.join(crate::commons_fold::FOLD_WORKTREE).exists(), "the fold's worktree is still there");
    assert!(!git_s(r, &["worktree", "list"]).unwrap().contains("commons-fold"));
}

#[test]
fn fold_twice_is_one_fold() {
    if !git_ok() {
        return;
    }
    let r = fold_repo("fold-twice", &|_| {});
    // (The bundle as Evani.App writes it: the record's other fields are in it and change nothing.)
    let b = bundle_at(&r, &app_fields);
    // The main branch has moved on since the round was built, as it does (the log too: both sides added to it).
    commit_on(&r, "main", &[("docs/a.md", "a\n"), ("DECISIONS.md", "# Decisions\n\n## Another column's note\n")], "engine moves on");
    let (round, old) = (git_s(&r, &["rev-parse", "col"]).unwrap(), git_s(&r, &["rev-parse", "main"]).unwrap());
    // The owner's own uncommitted work in the main checkout, in a file the round doesn't touch.
    put(&r, "docs/a.md", "a\nthe owner's unsaved line\n");
    let status = git_s(&r, &["status", "--porcelain"]).unwrap();
    let checks = Cell::new(0);
    let check = |_: &Path| -> i32 {
        checks.set(checks.get() + 1);
        0
    };
    let (first, text) = fold(&fold_opts(&r, &b), &check);
    assert!(matches!(first, Outcome::Done(_)), "{first:?}");
    let p = first.proof().unwrap().clone();
    let new = git_s(&r, &["rev-parse", "main"]).unwrap();
    assert!(text.contains("folded into main") && checks.get() == 1, "{text}");
    assert_eq!(git_s(&r, &["status", "--porcelain"]).unwrap(), status, "the same uncommitted files as before, nothing new");
    // The proof: the round is in the main branch, by a merge on top of where it was, and the catalogue names it.
    assert_eq!((p["commit"].as_str(), p["recorded"].as_str(), p["merged"].as_bool(), p["main"].as_str()), (Some(new.as_str()), Some(new.as_str()), Some(true), Some("main")));
    assert_eq!(git_s(&r, &["rev-parse", "main^1"]).unwrap(), old);
    assert_eq!(git_s(&r, &["rev-parse", "main^2"]).unwrap(), round);
    let cat: Value = serde_json::from_slice(&git_show(&r, "main", "catalog/procedural/commons.json").unwrap().unwrap()).unwrap();
    let e = &cat["local"]["rocks-pebbles@photoreal"];
    assert_eq!((e["round"].as_str(), e["round_commit"].as_str(), e["source"].as_str(), e["score"]["stars"].as_f64(), e["score"]["total"].as_f64()), (Some("r_01JTESTROUND0000000000000"), Some(round.as_str()), Some("fold"), Some(3.5), Some(70.0)));
    // Its version is the one the same bundle packs to.
    let packed = pack_to(&r, &b, "out", false);
    assert_eq!((e["version"].clone(), e["content_hash"].clone()), (packed.proof().unwrap()["version"].clone(), packed.proof().unwrap()["content_hash"].clone()));
    assert_eq!(p["version"], e["version"]);
    // The decisions log: both sides' lines kept, and the fold's own generated line, once.
    let dec = String::from_utf8(git_show(&r, "main", "DECISIONS.md").unwrap().unwrap()).unwrap();
    assert!(dec.contains("## Another column's note") && dec.contains("## Fold: pebbles round 4"), "{dec}");
    assert_eq!(dec.matches("Written by `cargo xtask commons fold`").count(), 1, "{dec}");
    assert!(dec.contains("## Fold: rocks-pebbles@photoreal round 4, 3.5 stars (2026-11-23)") && dec.contains("reviewed by gpt-6.1-sol"), "{dec}");
    // The main checkout: the round's files are there, and the owner's uncommitted work is as it was.
    assert!(std::fs::read_to_string(r.join("crates/evani-procedural-lib/src/rocks.rs")).unwrap().contains("5.5"));
    assert!(r.join("crates/evani-procedural-lib/src/pebbles.rs").is_file() && !r.join("crates/evani-procedural-lib/src/old.rs").exists());
    assert_eq!(std::fs::read_to_string(r.join("docs/a.md")).unwrap(), "a\nthe owner's unsaved line\n");
    nothing_left(&r);
    // `commons status` now lists the block with the commit that holds it.
    let st = outcome::status(&r);
    let row = st.proof().unwrap()["blocks"].as_array().unwrap().iter().find(|x| x["block"] == "rocks-pebbles@photoreal").unwrap().clone();
    assert_eq!((row["commit"].as_str(), row["source"].as_str(), row["round"].as_str()), (Some(new.as_str()), Some("fold"), Some("r_01JTESTROUND0000000000000")));
    // Twice is once: `already`, the same commit, nothing moved, nothing checked again.
    let (again, _) = fold(&fold_opts(&r, &b), &check);
    assert!(matches!(again, Outcome::Already(_)), "{again:?}");
    assert_eq!((again.proof().unwrap()["commit"].as_str(), again.proof().unwrap()["version"].clone()), (Some(new.as_str()), e["version"].clone()));
    assert_eq!((git_s(&r, &["rev-parse", "main"]).unwrap(), checks.get()), (new, 1));
    nothing_left(&r);
    let _ = std::fs::remove_dir_all(&r);
}

/// A repo whose library manifest is union-merged (`.gitattributes`, as the
/// real project's three round manifests are), the round's branch having
/// merged that in, and the round's manifest written by `round_toml`.
fn union_repo(name: &str, round_toml: &str) -> PathBuf {
    let r = fold_repo(name, &|_| {});
    commit_on(&r, "main", &[(".gitattributes", "crates/evani-procedural-lib/Cargo.toml merge=union\n")], "union-merge the manifest");
    run(&r, &["checkout", "-q", "col"]);
    run(&r, &["merge", "-q", "--no-edit", "main"]);
    commit_on(&r, "col", &[("crates/evani-procedural-lib/Cargo.toml", round_toml)], "round 4's feature block");
    run(&r, &["checkout", "-q", "main"]);
    r
}

/// The fences' fold (3d4f5304f): two rounds each added a multi-line feature
/// list at the same place, both ending in `]`; git's union merge wrote the
/// shared `]` once and the first list lost it. The fold merges in `diff3`
/// style, so each block comes through whole and the manifest parses.
#[test]
fn fold_keeps_both_union_merged_blocks_whole() {
    if !git_ok() {
        return;
    }
    let ours = "gfence = [\n    \"pebbles\",\n    \"evani-fx/outline\",\n    \"evani-fx/vignette\",\n    \"recipe-glow\",\n]\n";
    let theirs = "gstones = [\n    \"pebbles\",\n    \"evani-fx/outline\",\n    \"evani-fx/vignette\",\n]\n";
    let r = union_repo("fold-union-whole", &format!("{LIB_TOML}{theirs}"));
    let b = bundle_at(&r, &app_fields);
    commit_on(&r, "main", &[("crates/evani-procedural-lib/Cargo.toml", &format!("{LIB_TOML}{ours}"))], "another fold's feature block");
    let (out, text) = fold(&fold_opts(&r, &b), &|_: &Path| 0);
    assert!(matches!(out, Outcome::Done(_)), "{out:?} {text}");
    let toml = String::from_utf8(git_show(&r, "main", "crates/evani-procedural-lib/Cargo.toml").unwrap().unwrap()).unwrap();
    assert!(toml.contains(ours) && toml.contains(theirs), "a block lost a line:\n{toml}");
    assert_eq!(evani_guide::union_merge::toml_problem("Cargo.toml", &toml), None, "{toml}");
    nothing_left(&r);
    let _ = std::fs::remove_dir_all(&r);
}

/// Both sides changed the same feature line: union keeps both, a duplicate key
/// cargo refuses. The fold refuses it (back to the author), `--no-check` or not.
#[test]
fn fold_refuses_a_union_merged_manifest_that_does_not_parse() {
    if !git_ok() {
        return;
    }
    let r = union_repo("fold-union-broken", &LIB_TOML.replace("rocks-pebbles = []", "rocks-pebbles = [\"wet\"]"));
    let b = bundle_at(&r, &app_fields);
    let old = commit_on(&r, "main", &[("crates/evani-procedural-lib/Cargo.toml", &LIB_TOML.replace("rocks-pebbles = []", "rocks-pebbles = [\"dry\"]"))], "main edits the same line");
    let mut o = fold_opts(&r, &b);
    o.check = false;
    let (out, text) = fold(&o, &|_: &Path| 0);
    match &out {
        Outcome::Refused { code, words, extra, .. } => {
            assert_eq!(*code, "merge-conflict", "{words}");
            assert!(words.contains("does not parse") && words.contains("Fix:"), "{words}");
            assert_eq!(extra["files"], json!(["crates/evani-procedural-lib/Cargo.toml"]));
        }
        other => panic!("{other:?} {text}"),
    }
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), old, "nothing was folded");
    nothing_left(&r);
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn fold_crash_leaves_no_lock() {
    if !git_ok() {
        return;
    }
    let r = fold_repo("fold-lock", &|_| {});
    let b = bundle_at(&r, &|_| {});
    let old = git_s(&r, &["rev-parse", "main"]).unwrap();
    let lock = r.join(crate::commons_fold::LOCK);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let held = |beat: u64| std::fs::write(&lock, format!("{{\"token\": \"someone-else\", \"pid\": 1, \"round\": \"r_other\", \"heartbeat\": {beat}}}\n")).unwrap();
    // A living fold holds the lock (renewed a moment ago): a wait, not a failure, and nothing is touched.
    held(now);
    let (o, _) = fold(&fold_opts(&r, &b), &no_check);
    assert!(matches!(&o, Outcome::Wait { reason: "lock-held", retry_after_s, .. } if *retry_after_s >= 5), "{o:?}");
    assert!(o.words().unwrap().contains("r_other"), "{o:?}");
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), old);
    assert!(std::fs::read_to_string(&lock).unwrap().contains("someone-else"), "another fold's lock is never removed while it lives");
    // A fold that died: it stopped renewing its lock, and left its worktree. The next fold takes the lock over and folds.
    held(now - crate::commons_fold::LEASE_S - 5);
    run(&r, &["worktree", "add", "-q", "--detach", crate::commons_fold::FOLD_WORKTREE, "main"]);
    put(&r.join(crate::commons_fold::FOLD_WORKTREE), "half-done.txt", "x\n");
    let (o, _) = fold(&fold_opts(&r, &b), &no_check);
    assert!(matches!(o, Outcome::Done(_)), "{o:?}");
    assert_ne!(git_s(&r, &["rev-parse", "main"]).unwrap(), old);
    nothing_left(&r);
    // A fold that stops half way by itself (a refusal, or the tool's own panic) gives its lock back.
    let r2 = fold_repo("fold-lock-2", &|_| {});
    let b2 = bundle_at(&r2, &|_| {});
    let (o, _) = fold(&fold_opts(&r2, &b2), &|_: &Path| 1);
    assert!(!o.ok(), "{o:?}");
    nothing_left(&r2);
    let died = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fold(&fold_opts(&r2, &b2), &|_: &Path| -> i32 { panic!("the check blew up") })));
    assert!(died.is_err());
    assert!(!r2.join(crate::commons_fold::LOCK).exists(), "a fold that panics gives its lock back");
    // (its worktree is cleared by the next fold, which then goes through)
    let (o, _) = fold(&fold_opts(&r2, &b2), &no_check);
    assert!(matches!(o, Outcome::Done(_)), "{o:?}");
    nothing_left(&r2);
    // A fold that died between its last two steps: the main checkout's files were brought to its
    // commit, and the branch never moved. Its lock is stale, its note of the move is still there.
    // The next fold puts the files back to where the branch is, then folds; nothing is stuck.
    let r3 = fold_repo("fold-lock-3", &|_| {});
    let b3 = bundle_at(&r3, &|_| {});
    let old = git_s(&r3, &["rev-parse", "main"]).unwrap();
    let status = git_s(&r3, &["status", "--porcelain"]).unwrap();
    run(&r3, &["read-tree", "-m", "-u", "main", "col"]);
    let dead = git_s(&r3, &["rev-parse", "col"]).unwrap();
    assert!(r3.join("crates/evani-procedural-lib/src/pebbles.rs").is_file());
    std::fs::write(r3.join(crate::commons_fold::PENDING), format!("{{\"main\": \"main\", \"old\": \"{old}\", \"new\": \"{dead}\"}}\n")).unwrap();
    std::fs::write(r3.join(crate::commons_fold::LOCK), format!("{{\"token\": \"the-dead-fold\", \"pid\": 1, \"round\": \"r_dead\", \"heartbeat\": {}}}\n", now - crate::commons_fold::LEASE_S - 5)).unwrap();
    let (o, _) = fold(&fold_opts(&r3, &b3), &no_check);
    assert!(matches!(o, Outcome::Done(_)), "{o:?}");
    let new = git_s(&r3, &["rev-parse", "main"]).unwrap();
    assert_eq!(git_s(&r3, &["rev-parse", "main^1"]).unwrap(), old);
    assert_eq!(git_s(&r3, &["rev-parse", "HEAD"]).unwrap(), new);
    assert_eq!(git_s(&r3, &["status", "--porcelain"]).unwrap(), status, "the main checkout is at the fold, with nothing staged or changed");
    assert!(!r3.join(crate::commons_fold::PENDING).exists(), "the dead fold's note is gone");
    nothing_left(&r3);
    for d in [r, r2, r3] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// A fold killed inside `git worktree add` (28 Nov: Evani.App restarted at that
/// moment) left its worktree registered as locked ("initializing") with no folder.
/// git's `remove --force` and `prune` skip a locked worktree, so every later
/// fold's `add` failed ("missing but locked"). The next fold clears it and goes
/// through; a column's worktree, locked or missing, is never touched.
#[test]
fn a_fold_killed_while_adding_its_worktree_does_not_block_the_next() {
    if !git_ok() {
        return;
    }
    let r = fold_repo("fold-locked-leftover", &|_| {});
    let b = bundle_at(&r, &|_| {});
    let old = git_s(&r, &["rev-parse", "main"]).unwrap();
    let fold_wt = crate::commons_fold::FOLD_WORKTREE;
    run(&r, &["worktree", "add", "-q", "--detach", fold_wt, "main"]);
    run(&r, &["worktree", "lock", "--reason", "initializing", fold_wt]);
    std::fs::remove_dir_all(r.join(fold_wt)).unwrap();
    // Two columns: one at work (locked, its folder there), one whose folder is gone (locked).
    let (live, gone) = (".evani/worktrees/commons-col7", ".evani/worktrees/commons-col8");
    for c in [live, gone] {
        run(&r, &["worktree", "add", "-q", "--detach", c, "main"]);
        run(&r, &["worktree", "lock", "--reason", "initializing", c]);
    }
    std::fs::remove_dir_all(r.join(gone)).unwrap();
    assert!(git_s(&r, &["worktree", "add", "--detach", "--force", fold_wt, "main"]).is_err(), "the leftover blocks a plain add, as on the owner's PC");
    let (o, _) = fold(&fold_opts(&r, &b), &no_check);
    assert!(matches!(o, Outcome::Done(_)), "{o:?}");
    assert_ne!(git_s(&r, &["rev-parse", "main"]).unwrap(), old);
    nothing_left(&r);
    let list = git_s(&r, &["worktree", "list", "--porcelain"]).unwrap();
    for c in [live, gone] {
        let at = list.find(c).unwrap_or_else(|| panic!("{c} is still registered: {list}"));
        let entry = list[at..].split("\n\n").next().unwrap_or_default();
        assert!(entry.contains("locked"), "{c} is still locked: {entry}");
    }
    assert!(r.join(live).join(".git").exists(), "the working column's folder is untouched");
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn a_fold_that_cannot_go_through_says_why_and_changes_nothing() {
    if !git_ok() {
        return;
    }
    // (a) merge-conflict: the main branch changed the same lines. Final: the round goes back to its author.
    let r = fold_repo("fold-conflict", &|_| {});
    let b = bundle_at(&r, &|_| {});
    let old = commit_on(&r, "main", &[("crates/evani-procedural-lib/src/rocks.rs", &rocks(&[(5, "pub fn f5() -> f32 { 9.0 }")]))], "main changes the same line");
    let (o, _) = fold(&fold_opts(&r, &b), &no_check);
    assert!(matches!(&o, Outcome::Refused { code: "merge-conflict", is_final: true, .. }), "{o:?}");
    assert!(o.words().unwrap().contains("rocks.rs") && o.words().unwrap().contains("back to its author"), "{o:?}");
    // The answer routes it: back to its author (never the end of the round), with the files, not the one-time merge.
    let j = o.json();
    assert_eq!((j["refused"]["next"].as_str(), j["refused"]["one_time_merge"].as_bool()), (Some("author"), Some(false)), "{j}");
    assert_eq!(j["refused"]["files"], json!(["crates/evani-procedural-lib/src/rocks.rs"]), "{j}");
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), old);
    assert!(git_s(&r, &["status", "--porcelain"]).unwrap().lines().all(|l| l.starts_with("??")), "the main checkout is as it was");
    nothing_left(&r);
    // Folding it again gives the same answer and still changes nothing (a retry is never a second fold).
    let (again, _) = fold(&fold_opts(&r, &b), &no_check);
    assert_eq!(again.json(), j);
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), old);
    nothing_left(&r);
    // (b) main-checkout-overlap: the owner has an uncommitted change in a file the fold would change
    // (another place in it, so git could merge it; the fold still never touches it). A wait.
    let r = fold_repo("fold-overlap", &|_| {});
    let b = bundle_at(&r, &|_| {});
    let old = git_s(&r, &["rev-parse", "main"]).unwrap();
    let mine = rocks(&[(15, "pub fn f15() -> f32 { 15.5 } // the owner's unsaved edit")]);
    put(&r, "crates/evani-procedural-lib/src/rocks.rs", &mine);
    let (o, _) = fold(&fold_opts(&r, &b), &no_check);
    assert!(matches!(&o, Outcome::Wait { reason: "main-checkout-overlap", .. }), "{o:?}");
    assert!(o.words().unwrap().contains("crates/evani-procedural-lib/src/rocks.rs"), "{o:?}");
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), old);
    assert_eq!(std::fs::read_to_string(r.join("crates/evani-procedural-lib/src/rocks.rs")).unwrap(), mine);
    assert!(!r.join("crates/evani-procedural-lib/src/pebbles.rs").exists());
    nothing_left(&r);
    // ... and once the owner's change is out of the way, the same call folds.
    put(&r, "crates/evani-procedural-lib/src/rocks.rs", &rocks(&[]));
    let (o, _) = fold(&fold_opts(&r, &b), &no_check);
    assert!(matches!(o, Outcome::Done(_)), "{o:?}");
    // (c) check-failed: clean on the main branch, not clean with the round. Final.
    let r3 = fold_repo("fold-check", &|_| {});
    let b3 = bundle_at(&r3, &|_| {});
    let old = git_s(&r3, &["rev-parse", "main"]).unwrap();
    let with_round = |wt: &Path| -> i32 { i32::from(wt.join("crates/evani-procedural-lib/src/pebbles.rs").exists()) };
    let (o, _) = fold(&fold_opts(&r3, &b3), &with_round);
    assert!(matches!(&o, Outcome::Refused { code: "check-failed", is_final: true, .. }), "{o:?}");
    assert_eq!(git_s(&r3, &["rev-parse", "main"]).unwrap(), old);
    nothing_left(&r3);
    // A main branch whose own check is not clean: not the round's fault, so not a final refusal.
    let (o, _) = fold(&fold_opts(&r3, &b3), &|_: &Path| 1);
    assert!(matches!(&o, Outcome::Refused { code: "error", is_final: false, .. }), "{o:?}");
    // (d) main-moved: another commit lands on the main branch while the fold runs. A wait; that commit stays.
    let other = commit_on(&r3, "main", &[("docs/z.md", "z\n")], "lands meanwhile");
    run(&r3, &["update-ref", "refs/heads/main", &old]);
    run(&r3, &["reset", "-q", "--hard"]);
    let lands = |_: &Path| -> i32 {
        run(&r3, &["update-ref", "refs/heads/main", &other]);
        0
    };
    let (o, _) = fold(&fold_opts(&r3, &b3), &lands);
    assert!(matches!(&o, Outcome::Wait { reason: "main-moved", .. }), "{o:?}");
    assert_eq!(git_s(&r3, &["rev-parse", "main"]).unwrap(), other);
    nothing_left(&r3);
    // (e) a round with no review, or one that could not be packed, is not folded.
    let (o, _) = fold(&fold_opts(&r3, &bundle_at(&r3, &|v| v["review"] = Value::Null)), &no_check);
    assert_eq!(o.code(), Some("not-certified"), "{o:?}");
    let (o, _) = fold(&fold_opts(&r3, &bundle_at(&r3, &|v| v["build"]["stats"]["triangles"] = json!(106_096))), &no_check);
    assert_eq!(o.code(), Some("over-triangle-budget"), "{o:?}");
    assert_eq!(git_s(&r3, &["rev-parse", "main"]).unwrap(), other);
    for d in [r, r3] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// The owner, 2026-12-04: "anything that's finished ... needs to get submitted".
/// Columns 165, 198 and 219 stopped at "Done: round 1 of 1 was the last of this
/// run, and it could not be folded" because the fold's merge-conflict answer was
/// final and the contract said a final answer stops. A round made before blocks
/// registered in their own files clashes only in the shared registration lines:
/// the answer says so (`one_time_merge`), names the files and sends the round
/// back to its author (`next: author`) with the guide's steps.
#[test]
fn a_registration_only_clash_goes_back_to_its_author_as_the_one_time_merge() {
    if !git_ok() {
        return;
    }
    let r = fold_repo("fold-registration", &|_| {});
    let b = bundle_at(&r, &|_| {});
    // Another block's fold added its own feature on the same line the round added its feature to.
    let old = commit_on(&r, "main", &[("crates/evani-procedural-lib/Cargo.toml", &format!("{LIB_TOML}another-block = []\n"))], "another block registers");
    let (o, _) = fold(&fold_opts(&r, &b), &no_check);
    assert!(o.to_author(), "{o:?}");
    let j = o.json();
    assert_eq!((j["ok"].as_bool(), j["refused"]["code"].as_str(), j["refused"]["final"].as_bool()), (Some(false), Some("merge-conflict"), Some(true)), "{j}");
    assert_eq!((j["refused"]["next"].as_str(), j["refused"]["one_time_merge"].as_bool()), (Some("author"), Some(true)), "{j}");
    assert_eq!(j["refused"]["files"], json!(["crates/evani-procedural-lib/Cargo.toml"]), "{j}");
    assert!(o.words().unwrap().contains("Where a new block is registered"), "{o:?}");
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), old);
    nothing_left(&r);
    let _ = std::fs::remove_dir_all(&r);
}

/// 2026-12-04: the Gothic scree slopes' fold (a86e6f754) landed a `mod scree_gothic;`
/// line in the library's lib.rs, which the crate's own `block_layout` test refuses,
/// because the fold's check never ran that test. The fold now applies the same rule
/// to what the merge brings: a module declared in a shared lib.rs sends the round
/// back to its author (the one-time merge: move the registration into its own file).
#[test]
fn a_fold_refuses_a_module_declared_in_a_shared_lib_rs() {
    if !git_ok() {
        return;
    }
    let lib = "crates/evani-procedural-lib/src/lib.rs";
    let r = fold_repo("fold-lib-rs-mod", &|r: &Path| {
        put(r, lib, "pub mod rocks;\n#[cfg(feature = \"rocks-pebbles\")]\nmod pebbles;\n");
    });
    let b = bundle_at(&r, &|_| {});
    let old = git_s(&r, &["rev-parse", "main"]).unwrap();
    let (o, _) = fold(&fold_opts(&r, &b), &no_check);
    assert!(o.to_author(), "{o:?}");
    let j = o.json();
    assert_eq!((j["refused"]["code"].as_str(), j["refused"]["final"].as_bool(), j["refused"]["next"].as_str()), (Some("merge-conflict"), Some(true), Some("author")), "{j}");
    assert_eq!(j["refused"]["one_time_merge"].as_bool(), Some(true), "{j}");
    assert_eq!(j["refused"]["files"], json!([lib]), "{j}");
    let words = o.words().unwrap();
    assert!(words.contains("module `pebbles`") && words.contains("evani-block mod") && words.contains("Where a new block is registered"), "{words}");
    // Nothing folded, nothing left behind.
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), old);
    nothing_left(&r);
    // Folding it again gives the same answer (a retry is never a second fold).
    let (again, _) = fold(&fold_opts(&r, &b), &no_check);
    assert_eq!(again.json(), j);
    let _ = std::fs::remove_dir_all(&r);
    // The rule: only what the merge adds counts (the modules, and the kit's features, lib.rs already has stay).
    use crate::commons_fold::lib_rs_registrations as added;
    let before = "pub mod rocks;\nmod old_one;\n#[cfg(feature = \"cube\")]\npub mod cube;\n";
    assert!(added(before, before, true).is_empty());
    assert_eq!(added(before, &format!("{before}#[cfg(feature = \"rocks-scree-slopes\")]\nmod scree_gothic;\n"), false), ["declares module `scree_gothic`"]);
    assert_eq!(added(before, &format!("{before}#[cfg(feature = \"gnew\")]\nfn x() {{}}\n"), true), ["names feature `gnew`"]);
    assert!(added(before, &format!("{before}#[cfg(feature = \"gnew\")]\nfn x() {{}}\n"), false).is_empty(), "the library's lib.rs may name features; only the kit's is guarded");
    assert_eq!(added(before, &format!("{before}pub const MATERIAL_ITEMS: &[&str] = &[\"a\"];\n"), false), ["lists `MATERIAL_ITEMS`"]);
    let styled_before = "#[cfg(feature = \"material-bark-oak\")]\nif key == \"material-bark-oak\" && style == \"WK16\" {}\n";
    assert!(added(styled_before, styled_before, false).is_empty());
    assert_eq!(added(styled_before, &format!("{styled_before}if key == \"material-bark-pine\" && style == \"WK16\" {{}}\n"), false), ["adds a styled heap arm for `material-bark-pine`"]);
    assert!(added(before, "pub mod rocks;\n#[cfg(test)]\nmod tests {\n}\n", false).is_empty(), "an inline module is not a registration");
}

/// 2026-12-07, the owner: blocks "are built to a seed, but they have the ability to
/// be reseeded". A round whose block ignores the caller's seed (a material heap
/// with no default seed line or a fixed number in its heap line, a generator that
/// names its seed `_seed`, the clock) or that puts its block on the seed-free list
/// goes back to its author; a block that takes its seed folds as before.
#[test]
fn a_fold_refuses_a_block_that_ignores_its_seed() {
    if !git_ok() {
        return;
    }
    let gravel = "crates/evani-procedural-lib/src/gravel.rs";
    let fixed = "// evani-block mod: feature = \"material-gravel\"\n// evani-block material: material-gravel 25000\n// evani-block heap: gravel::piece(7, 1.0)\npub fn piece(seed: u32, d: f32) -> Vec<u8> { vec![seed as u8, d as u8] }\n";
    let cases: [(&str, &str, &str, &str); 2] = [
        ("fold-seed-heap", gravel, fixed, "names no default seed"),
        ("fold-seed-thrown", gravel, "pub fn make(_v: &Values, _seed: u32) -> u32 { 1 }\n", "throws its seed away"),
    ];
    for (name, file, text, says) in cases {
        let r = fold_repo(name, &|r: &Path| put(r, file, text));
        let b = bundle_at(&r, &|_| {});
        let old = git_s(&r, &["rev-parse", "main"]).unwrap();
        let (o, _) = fold(&fold_opts(&r, &b), &no_check);
        assert!(o.to_author(), "{name}: {o:?}");
        let j = o.json();
        assert_eq!((j["refused"]["code"].as_str(), j["refused"]["next"].as_str()), (Some("check-failed"), Some("author")), "{name}: {j}");
        assert_eq!(j["refused"]["files"], json!([file]), "{name}: {j}");
        let words = o.words().unwrap();
        assert!(words.contains(says) && words.contains("block_seeds") && words.contains("Nothing was folded"), "{name}: {words}");
        assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), old, "{name}: nothing folded");
        nothing_left(&r);
        let _ = std::fs::remove_dir_all(&r);
    }
    // A round never puts a block on the seed-free list: the pack refuses to carry the
    // list at all, and the fold's guard would refuse a new entry too.
    let r = fold_repo("fold-seed-free", &|r: &Path| put(r, crate::commons_fold::SEED_FREE, "# key | reason\nmaterial-gravel | it is gravel\n"));
    let b = bundle_at(&r, &|_| {});
    let old = git_s(&r, &["rev-parse", "main"]).unwrap();
    let (o, _) = fold(&fold_opts(&r, &b), &no_check);
    assert!(matches!(o, Outcome::Refused { .. }), "{o:?}");
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), old, "nothing folded");
    let _ = std::fs::remove_dir_all(&r);
    use crate::commons_fold::seed_free_keys;
    assert_eq!(seed_free_keys("# note\n\ngeometry-torus | a primitive\nsky-rain@WK16 | a pass\n"), ["geometry-torus", "sky-rain@WK16"]);
    // The same block built to a default seed and passing the caller's on folds.
    let seeded = "// evani-block mod: feature = \"material-gravel\"\n// evani-block material: material-gravel 25000\n// evani-block seed: gravel::SEED\n// evani-block heap: gravel::piece(seed, 1.0)\npub const SEED: u32 = 7;\n";
    let r = fold_repo("fold-seed-ok", &|r: &Path| put(r, gravel, seeded));
    let b = bundle_at(&r, &|_| {});
    let (o, _) = fold(&fold_opts(&r, &b), &no_check);
    assert!(matches!(o, Outcome::Done(_)), "{o:?}");
    let _ = std::fs::remove_dir_all(&r);
    // The rule itself: only what the merge brings counts.
    use crate::commons_fold::seed_problems as problems;
    assert!(problems("", seeded).is_empty());
    assert_eq!(problems("", &seeded.replace("piece(seed,", "piece(7,")), ["`material-gravel`'s heap `gravel::piece(7, 1.0)` ignores the caller's `seed`"]);
    assert!(problems("", &format!("{seeded}// evani-block styled: \"WK16\" => gravel::gothic(gravel::SEED)\n"))[0].contains("gravel::gothic(gravel::SEED)"), "a styled heap takes the seed too");
    let old_stub = "fn stub(_t: u32, _seed: u32) {}\n";
    assert!(problems(old_stub, old_stub).is_empty(), "lines the main branch already has are not the round's");
    assert!(problems("", old_stub).is_empty(), "a private stub is no generator entry");
    assert_eq!(problems("", "    fn generate(&self, v: &Values, _seed: u64, style: &str) -> Output {\n").len(), 1);
    assert_eq!(problems("", "let t = std::time::SystemTime::now();\n").len(), 1);
    assert!(problems("", "let t0 = std::time::Instant::now();\n").is_empty(), "tests time themselves");
    assert!(problems("", "// the old _seed and SystemTime::now\n").is_empty(), "a comment is not code");
}

/// Which refusals go back to the round's author: exactly the ones it can clear
/// (a merge, a close-up match, a check, a free-fly load, a voxel cube size). Every other refusal, wait and done has
/// no `next`, and no extra field can replace an answer's code, words or `final`.
#[test]
fn only_refusals_the_author_can_clear_say_next_author() {
    let back: Vec<&str> = outcome::CODES.iter().filter(|k| k.to_author).map(|k| k.code).collect();
    assert_eq!(back, ["no-closeup", "no-free-fly", "voxel-size", "merge-conflict", "check-failed"]);
    for k in outcome::CODES {
        assert!(!(k.to_author && (k.wait || !k.is_final)), "{}: back to the author is a final refusal", k.code);
        let o = Outcome::no(k.code, "x");
        assert_eq!(o.json()["refused"]["next"].as_str() == Some("author"), k.to_author, "{}", k.code);
    }
    assert!(Outcome::no("error", "x").json()["refused"].get("next").is_none());
    assert!(Outcome::Done(json!({})).json().get("refused").is_none());
    let o = Outcome::no("merge-conflict", "x").with("code", json!("other")).with("final", json!(false)).with("next", json!("owner")).with("files", json!(["a"]));
    let j = o.json();
    assert_eq!((j["refused"]["code"].as_str(), j["refused"]["final"].as_bool(), j["refused"]["next"].as_str()), (Some("merge-conflict"), Some(true), Some("author")), "{j}");
    assert_eq!(j["refused"]["files"], json!(["a"]));
    // A wait is not a refusal: `with` leaves it as it is.
    let w = Outcome::wait("lock-held", "x", 30).with("files", json!(["a"]));
    assert_eq!(w.json(), Outcome::wait("lock-held", "x", 30).json());
}

/// 2026-12-07 (auto repair of blocked rounds): Evani.App's repair agent reads
/// docs/ASSET_STUDIO_GUIDE.md Part 5. Every code the engine answers with has
/// exactly one row there (what it means, a confirm command, a fix, what never to
/// do), the table names no code the engine doesn't have, and Evani.App's own
/// codes a round ends on have rows that say when the cause is not this
/// repository's ("report and stop"). A new code without a row fails here.
#[test]
fn the_repair_guide_covers_every_code() {
    let guide = std::fs::read_to_string(crate::workspace_root().join("docs/ASSET_STUDIO_GUIDE.md")).unwrap().replace("\r\n", "\n");
    let part = |a: &str, b: &str| -> String {
        let i = guide.find(a).unwrap_or_else(|| panic!("the guide has no {a}"));
        let j = guide[i..].find(b).map(|j| i + j).unwrap_or_else(|| panic!("the guide has no {b} after {a}"));
        guide[i + a.len()..j].to_string()
    };
    // Each table row: its code (the first cell's first `quoted` word, else the cell) and its five cells.
    let rows = |table: &str| -> Vec<(String, Vec<String>)> {
        table
            .lines()
            .filter(|l| l.starts_with("| ") && !l.starts_with("| Code |"))
            .map(|l| {
                let cells: Vec<String> = l.trim().trim_start_matches('|').trim_end_matches('|').split(" | ").map(|c| c.trim().to_string()).collect();
                let code = cells[0].split('`').nth(1).unwrap_or(&cells[0]).to_string();
                assert_eq!(cells.len(), 5, "repair row `{code}` has {} cells, not code, means, confirm, fix, never: {l}", cells.len());
                for (name, c) in ["code", "means", "confirm", "fix", "never"].iter().zip(&cells) {
                    assert!(!c.is_empty(), "repair row `{code}`: its {name} cell is empty");
                }
                (code, cells)
            })
            .collect()
    };
    let stop = |c: &str| c.to_ascii_lowercase().contains("report and stop");

    // The engine's codes: one row each, a confirm command (in backticks) unless it is a wait, and nothing else.
    let engine = rows(&part("<!-- repair:codes -->", "<!-- /repair:codes -->"));
    let mut seen = BTreeSet::new();
    for (code, cells) in &engine {
        let k = outcome::code(code).unwrap_or_else(|| panic!("the repair guide has a row for `{code}`, which commons_outcome.rs doesn't answer with"));
        assert!(seen.insert(code.as_str()), "the repair guide lists `{code}` twice");
        assert!(k.wait || cells[2].contains('`'), "repair row `{code}`: its confirm cell names no command: {}", cells[2]);
        if k.wait {
            assert!(cells[1].starts_with("Wait"), "repair row `{code}` is a wait and says so first: {}", cells[1]);
        }
    }
    let missing: Vec<&str> = outcome::CODES.iter().map(|k| k.code).filter(|c| !seen.contains(c)).collect();
    assert!(missing.is_empty(), "docs/ASSET_STUDIO_GUIDE.md Part 5 (\"repair:codes\") has no row for {missing:?}: add each with its meaning, a confirm command, the fix and what never to do");

    // Evani.App's own codes: the two blocks-mismatch cases, no-proof, start-failed; a cause outside this repository says "report and stop".
    let app = rows(&part("<!-- repair:app-codes -->", "<!-- /repair:app-codes -->"));
    let row = |code: &str, also: &str| -> &Vec<String> {
        &app.iter().find(|(c, cells)| c == code && cells[0].contains(also)).unwrap_or_else(|| panic!("the repair guide has no app row `{code}` ({also})")).1
    };
    let same = row("blocks-mismatch", "same round");
    assert!(same[2].contains("fold --package <pkg> --explain") && same[3].contains("fold --package <pkg>") && same[3].contains("stats --asset"), "blocks-mismatch (same round): confirm with --explain, record with fold --package, count again: {same:?}");
    let real = row("blocks-mismatch", "real version difference");
    assert!(stop(&real[3]), "blocks-mismatch (a real difference) is Evani.App's review decision: report and stop");
    assert!(stop(&row("start-failed", "")[3]), "start-failed (a brief over its length, a helper start) is not this repository's: report and stop");
    row("no-proof", "");
    for (code, cells) in &app {
        assert!(cells[2].contains('`') || stop(&cells[3]), "app repair row `{code}`: a confirm command or report and stop");
    }

    // The rules the summary (what Evani.App quotes into the repair brief) must carry.
    let summary = part("<!-- launch-summary:repair -->", "<!-- /launch-summary:repair -->");
    for want in ["Re-run only after the merge", "merged into <main>", "Report and stop", "catalog/procedural/commons.json", ".evani/commons/", ".evani/worktrees", "--over-local --shared", "weaken a check", "tidy worktree"] {
        assert!(summary.contains(want), "the repair summary lacks `{want}`");
    }
    // The rules a row leans on are named with their real values.
    assert_eq!(crate::commons_trust::REFERENCE_PROMPT_MAX, 1500, "the repair guide's server-rules row says 1,500: change both");
    assert!(engine.iter().any(|(c, cells)| c == "server-rules" && cells[1].contains("1,500") && cells[1].contains("feature-line rule")), "server-rules names the feature-line rule and the reference prompt's limit");
    assert!(engine.iter().any(|(c, cells)| c == "merge-conflict" && cells[1].contains("layout guard") && cells[1].contains("union-merged TOML")), "merge-conflict covers the layout guard and the union-merged TOML");
    assert!(engine.iter().any(|(c, cells)| c == "check-failed" && cells[1].contains("seed rule") && cells[2].contains("block_seeds")), "check-failed covers the seed rule");
    assert!(engine.iter().any(|(c, cells)| c == "no-closeup" && cells[2].contains("closeup-crops.mjs check")), "no-closeup confirms with the close-up checker");
}

// ---------- E-5: `commons import --json` (a code for every answer, twice is once) and `commons fold --package` ----------

use crate::commons_fold::{PackageOpts, fold_package};

fn v12(content_hash: &str) -> String {
    content_hash.trim_start_matches("sha256:")[..12].to_string()
}

#[test]
fn import_answers_with_its_code_and_twice_is_already() {
    if !git_ok() {
        return;
    }
    let r = repo("import-answer", &|_| {});
    let ex = export(&opts(&r, &r.join("out"))).unwrap();
    let version = v12(&ex.content_hash);
    // conflict: this project changed the same line. Final, the file named, one line, nothing written.
    let d = clone(&r, "import-answer-conflict");
    std::fs::write(d.join("crates/evani-procedural-lib/src/rocks.rs"), rocks(&[(5, "pub fn f5() -> f32 { 9.0 }")])).unwrap();
    let before = snapshot(&d);
    let (o, _) = import_outcome(&ex.dir, &imp(&d), &no_check);
    assert!(matches!(&o, Outcome::Refused { code: "conflict", is_final: true, .. }), "{o:?}");
    assert!(o.words().unwrap().contains("rocks.rs") && !o.words().unwrap().contains('\n'), "{o:?}");
    assert_eq!(snapshot(&d), before, "a refused import writes nothing");
    // changes-no-code: a package with an empty patch.
    let cube = repacked(&ex.dir, &r.join("cube-like"), &[("patch.diff", b""), ("params.json", b"{}\n")], &["code/"], &|m: &mut Value| {
        m["code"]["paths"] = json!([]);
        m["code"]["files"] = json!([]);
        m["code"]["bytes"] = json!(0);
        m["code"]["sha256"] = json!(sha_hex(b""));
        m["engine"]["base_blobs"] = json!({});
    });
    let (o, _) = import_outcome(&cube, &imp(&d), &no_check);
    assert!(matches!(&o, Outcome::Refused { code: "changes-no-code", is_final: true, .. }), "{o:?}");
    // not-a-package: a folder that is no package, and a package with a file it may not hold.
    let (o, _) = import_outcome(&r.join("no-such-folder"), &imp(&d), &no_check);
    assert!(matches!(&o, Outcome::Refused { code: "not-a-package", is_final: true, .. }), "{o:?}");
    let stray = repacked(&ex.dir, &r.join("stray"), &[], &[], &|_: &mut Value| {});
    put(&stray, "run.sh", "echo hi\n");
    assert_eq!(import_outcome(&stray, &imp(&d), &no_check).0.code(), Some("not-a-package"));
    assert_eq!(snapshot(&d), before);
    // --dry-run: the plan as the answer, nothing written.
    let d2 = clone(&r, "import-answer-dest");
    let clean = snapshot(&d2);
    let mut dry = imp(&d2);
    dry.dry_run = true;
    let (o, _) = import_outcome(&ex.dir, &dry, &no_check);
    let p = o.proof().unwrap_or_else(|| panic!("{o:?}"));
    assert_eq!((p["dry_run"].as_bool(), p["recorded"].as_bool(), p["written"].as_array().map(Vec::len)), (Some(true), Some(false), Some(6)));
    assert!(matches!(o, Outcome::Done(_)) && snapshot(&d2) == clean);
    // The import: done, with the block, its version and what was written.
    let (o, text) = import_outcome(&ex.dir, &imp(&d2), &no_check);
    assert!(matches!(o, Outcome::Done(_)), "{o:?}");
    let p = o.proof().unwrap();
    assert_eq!((p["block"].as_str(), p["version"].as_str(), p["content_hash"].as_str(), p["source"].as_str()), (Some("rocks-pebbles@photoreal"), Some(version.as_str()), Some(ex.content_hash.as_str()), Some("import")));
    assert_eq!((p["written"].as_array().map(Vec::len), p["already"].as_u64(), p["recorded"].as_bool(), p["dry_run"].as_bool()), (Some(6), Some(0), Some(true), Some(false)));
    assert!(text.contains("commons import: adopted rocks-pebbles@photoreal"), "{text}");
    // The block's current local version is recorded, as a fold records its own (what `commons status` reads).
    let read = |d: &Path| -> Value { serde_json::from_str(&std::fs::read_to_string(d.join("catalog/procedural/commons.json")).unwrap()).unwrap() };
    let e = read(&d2)["local"]["rocks-pebbles@photoreal"].clone();
    assert_eq!((e["version"].as_str(), e["content_hash"].as_str(), e["source"].as_str(), e["score"]["stars"].as_f64(), e["at"].as_str()), (Some(version.as_str()), Some(ex.content_hash.as_str()), Some("import"), Some(3.5), Some("2026-11-06T12:00:00Z")));
    assert_eq!(e["round_commit"].as_str(), Some(git_s(&r, &["rev-parse", "col"]).unwrap().as_str()));
    let st = outcome::status(&d2);
    let row = st.proof().unwrap()["blocks"].as_array().unwrap().iter().find(|x| x["block"] == "rocks-pebbles@photoreal").unwrap().clone();
    assert_eq!((row["version"].as_str(), row["source"].as_str()), (Some(version.as_str()), Some("import")));
    // Twice is once: `already`, and not one byte of the project changes.
    let after = snapshot(&d2);
    let (again, _) = import_outcome(&ex.dir, &imp(&d2), &no_check);
    assert!(matches!(again, Outcome::Already(_)), "{again:?}");
    let p2 = again.proof().unwrap();
    assert_eq!((p2["version"].as_str(), p2["written"].as_array().map(Vec::len), p2["already"].as_u64(), p2["recorded"].as_bool()), (Some(version.as_str()), Some(0), Some(6), Some(false)));
    assert_eq!(snapshot(&d2), after, "importing the same version again writes nothing");
    // The same version with another server score is a new record, not `already`.
    let mut scored = imp(&d2);
    scored.server_score = Some(4.0);
    let (o, _) = import_outcome(&ex.dir, &scored, &no_check);
    assert!(matches!(o, Outcome::Done(_)), "{o:?}");
    assert_eq!(read(&d2)["local"]["rocks-pebbles@photoreal"]["score"]["stars"].as_f64(), Some(4.0));
    // A project that adopted it before `local` existed gets its entry on the next import.
    let mut older = read(&d2);
    older.as_object_mut().unwrap().remove("local");
    put(&d2, "catalog/procedural/commons.json", &format!("{}\n", serde_json::to_string_pretty(&older).unwrap()));
    let (o, _) = import_outcome(&ex.dir, &scored, &no_check);
    assert!(matches!(o, Outcome::Done(_)), "{o:?}");
    assert_eq!(read(&d2)["local"]["rocks-pebbles@photoreal"]["version"].as_str(), Some(version.as_str()));
    // The command's arguments: `--worktree <dir>` is where it imports (the heartbeat's own worktree), and
    // a flag before the folder is not taken for it.
    let args = |a: &[&str]| -> Vec<String> { a.iter().map(|s| s.to_string()).collect() };
    let (dir, o) = import_args(&r, &args(&["--json", "--no-check", "pkg-folder", "--worktree", d2.to_str().unwrap(), "--server-score", "4"])).unwrap();
    assert_eq!((dir, o.root.clone(), o.server_score, o.check, o.dry_run), (PathBuf::from("pkg-folder"), d2.clone(), Some(4.0), false, false));
    assert_eq!(import_args(&r, &args(&["pkg-folder"])).unwrap().1.root, r);
    let no = import_args(&r, &args(&["pkg", "--check", "--no-check"])).err().unwrap();
    assert_eq!(outcome::classify(Cmd::Import, &no), "bad-arguments");
    assert_eq!(outcome::classify(Cmd::Import, &import_args(&r, &args(&["--json"])).err().unwrap()), "bad-arguments");
    for dir in [r, d, d2] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

fn package_opts(r: &Path, package: &Path) -> PackageOpts {
    PackageOpts { when: Some("2026-11-23T12:00:00Z".into()), server_score: Some(4.0), ..PackageOpts::new(r.to_path_buf(), package.to_path_buf()) }
}

// ---------- E-12: why a live version doesn't adopt, and taking it over the local copy ----------

#[test]
fn a_live_version_is_explained_then_taken_over_the_local_copy() {
    if !git_ok() {
        return;
    }
    // The live version, made on another PC (column 80's case: it adds a file this project
    // already has, as its own newer work).
    let maker = repo("over-local-maker", &|_| {});
    let ex = export(&opts(&maker, &maker.join("out"))).unwrap();
    let version = v12(&ex.content_hash);
    let peb = "crates/evani-procedural-lib/src/pebbles.rs";
    let r = fold_repo("over-local", &|_| {});
    run(&r, &["branch", "-q", "-D", "col"]);
    let old = commit_on(&r, "main", &[(peb, "pub fn pebbles() -> u32 {\n    9\n}\n")], "local pebbles work");
    let status = git_s(&r, &["status", "--porcelain"]).unwrap();
    // The plain adopt: refused, and it says where to look.
    let (o, _) = fold_package(&package_opts(&r, &ex.dir), &no_check);
    assert!(matches!(&o, Outcome::Refused { code: "conflict", is_final: true, .. }), "{o:?}");
    assert!(o.words().unwrap().contains("pebbles.rs") && o.words().unwrap().contains("--explain") && o.words().unwrap().contains("--over-local"), "{o:?}");
    // --explain: file by file, read only.
    let explain = PackageOpts { explain: true, ..package_opts(&r, &ex.dir) };
    let (e, text) = fold_package(&explain, &|_: &Path| panic!("--explain runs no check"));
    assert!(matches!(e, Outcome::Done(_)), "{e:?}");
    let p = e.proof().unwrap();
    assert_eq!((p["explain"].as_bool(), p["adoptable"].as_bool(), p["already_adopted"].as_bool(), p["at"].as_str()), (Some(true), Some(false), Some(false), Some(old.as_str())), "{p}");
    assert_eq!(p["conflicts"], json!([peb]));
    let f = p["files"].as_array().unwrap().iter().find(|f| f["path"] == peb).unwrap();
    assert_eq!((f["state"].as_str(), f["why"].as_str(), f["committed"].as_bool(), f["uncommitted"].as_bool(), f["owned"].as_bool()), (Some("conflict"), Some("this project already has a different file there"), Some(true), Some(false), Some(true)), "{f}");
    assert_eq!((f["last_commit"]["commit"].as_str(), f["last_commit"]["subject"].as_str()), (Some(old.as_str()), Some("local pebbles work")));
    let rk = p["files"].as_array().unwrap().iter().find(|f| f["path"] == "crates/evani-procedural-lib/src/rocks.rs").unwrap();
    assert_eq!(rk["state"].as_str(), Some("as-base"));
    // Files outside a block's own folders are shared by their nature (the shader's crate, the crate's manifest).
    let owned = |path: &str| p["files"].as_array().unwrap().iter().find(|f| f["path"] == path).unwrap()["owned"].as_bool();
    assert_eq!((owned("crates/evani-material-recipes/shaders/rc_stone.wgsl"), owned("crates/evani-procedural-lib/Cargo.toml")), (Some(false), Some(false)));
    assert_eq!(p["engine"]["package_commit"].as_str(), ex_engine(&ex.dir).as_deref());
    assert!(p["engine"]["known_here"].is_boolean() && p["engine"]["on_main_line"].is_boolean(), "{p}");
    assert_eq!((p["engine"]["package_commit"].is_string(), p["over_local"]["possible"].as_bool(), p["over_local"]["needs_shared"].as_bool(), p["over_local"]["replaced_commit"].as_str()), (true, Some(true), Some(false), Some(old.as_str())), "{p}");
    assert!(text.contains("does not adopt") && text.contains("--over-local"), "{text}");
    assert_eq!((git_s(&r, &["rev-parse", "main"]).unwrap(), git_s(&r, &["status", "--porcelain"]).unwrap()), (old.clone(), status.clone()), "--explain changes nothing");
    nothing_left(&r);
    // Its arguments.
    let over = PackageOpts { over_local: true, ..package_opts(&r, &ex.dir) };
    let (o, _) = fold_package(&PackageOpts { explain: true, ..PackageOpts { over_local: true, ..package_opts(&r, &ex.dir) } }, &no_check);
    assert_eq!(o.code(), Some("bad-arguments"), "{o:?}");
    let (o, _) = fold_package(&PackageOpts { check: false, ..PackageOpts { over_local: true, ..package_opts(&r, &ex.dir) } }, &no_check);
    assert_eq!(o.code(), Some("bad-arguments"), "--over-local never skips the check: {o:?}");
    let args = |a: &[&str]| -> Vec<String> { a.iter().map(|s| s.to_string()).collect() };
    assert_eq!(crate::commons_fold::run(&r, &args(&["--package", "p", "--shared"])).0.code(), Some("bad-arguments"));
    assert_eq!(crate::commons_fold::run(&r, &args(&["--round", "b.json", "--over-local"])).0.code(), Some("bad-arguments"));
    assert!(import_args(&r, &args(&["p", "--over-local"])).is_err());
    // An uncommitted change in any of the version's files: refused, so the copy it replaces can always come back from git.
    put(&r, "crates/evani-procedural-lib/src/rocks.rs", &rocks(&[(9, "pub fn f9() -> f32 { 0.0 }")]));
    let (o, _) = fold_package(&over, &no_check);
    assert!(matches!(&o, Outcome::Refused { code: "local-uncommitted", is_final: false, .. }), "{o:?}");
    assert!(o.words().unwrap().contains("rocks.rs"), "{o:?}");
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), old);
    nothing_left(&r);
    run(&r, &["checkout", "-q", "--", "crates/evani-procedural-lib/src/rocks.rs"]);
    // A version that can't pass the check on this engine is refused, never forced.
    let (o, _) = fold_package(&over, &|wt: &Path| i32::from(std::fs::read_to_string(wt.join(peb)).is_ok_and(|t| t.contains('7'))));
    assert!(matches!(&o, Outcome::Refused { code: "check-failed", is_final: true, .. }), "{o:?}");
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), old);
    nothing_left(&r);
    // --over-local: one commit on the main branch, the version's own files, the replaced copy named.
    let checks = Cell::new(0);
    let check = |_: &Path| -> i32 {
        checks.set(checks.get() + 1);
        0
    };
    let (done, text) = fold_package(&over, &check);
    assert!(matches!(done, Outcome::Done(_)), "{done:?}");
    let new = git_s(&r, &["rev-parse", "main"]).unwrap();
    assert_eq!((git_s(&r, &["rev-parse", "main^"]).unwrap(), checks.get()), (old.clone(), 1));
    let p = done.proof().unwrap();
    assert_eq!((p["over_local"].as_bool(), p["replaced"].as_str(), p["commit"].as_str(), p["version"].as_str()), (Some(true), Some(old.as_str()), Some(new.as_str()), Some(version.as_str())), "{p}");
    assert_eq!(p["taken"].as_array().map(|t| t.iter().map(|x| x["path"].as_str().unwrap_or("")).collect::<Vec<_>>()), Some(vec![peb]));
    assert_eq!(p["taken"][0]["last_commit"]["commit"].as_str(), Some(old.as_str()));
    assert!(text.contains("over the local copy"), "{text}");
    assert_eq!(String::from_utf8(git_show(&r, "main", peb).unwrap().unwrap()).unwrap(), "pub fn pebbles() -> u32 {\n    7\n}\n");
    assert_eq!(String::from_utf8(git_show(&r, &old, peb).unwrap().unwrap()).unwrap(), "pub fn pebbles() -> u32 {\n    9\n}\n", "the replaced copy is in git");
    assert!(std::fs::read_to_string(r.join("crates/evani-procedural-lib/src/rocks.rs")).unwrap().contains("5.5"));
    assert!(git_s(&r, &["log", "-1", "--format=%s", "main"]).unwrap().starts_with("Import over the local copy: rocks-pebbles@photoreal"));
    let dec = String::from_utf8(git_show(&r, "main", "DECISIONS.md").unwrap().unwrap()).unwrap();
    assert!(dec.contains(&format!("## Import over the local copy: rocks-pebbles@photoreal version {version}")) && dec.contains(&format!("git checkout {}", &old[..12])), "{dec}");
    // Only the version's files and the record changed.
    let changed = git_s(&r, &["diff", "--name-only", &old, &new]).unwrap();
    assert!(changed.lines().all(|l| l.starts_with("crates/") || l.starts_with("catalog/procedural/") || l == "DECISIONS.md"), "{changed}");
    assert_eq!(git_s(&r, &["status", "--porcelain"]).unwrap(), status);
    nothing_left(&r);
    // Twice is once: already, with its commit.
    let (again, _) = fold_package(&over, &check);
    assert!(matches!(again, Outcome::Already(_)), "{again:?}");
    assert_eq!((again.proof().unwrap()["commit"].as_str(), checks.get()), (Some(new.as_str()), 1));
    // A shared file: the shader other things use is never replaced without --shared.
    let r2 = fold_repo("over-local-shared", &|_| {});
    let stone = "crates/evani-material-recipes/shaders/rc_stone.wgsl";
    let old2 = commit_on(&r2, "main", &[(stone, "fn stone() -> f32 {\n  return 0.7;\n}\n")], "local stone");
    let (e, _) = fold_package(&PackageOpts { explain: true, ..package_opts(&r2, &ex.dir) }, &no_check);
    let p = e.proof().unwrap();
    assert_eq!((p["shared"].clone(), p["over_local"]["needs_shared"].as_bool()), (json!([stone]), Some(true)), "{p}");
    let f = p["files"].as_array().unwrap().iter().find(|f| f["path"] == stone).unwrap();
    assert!(f["shared_with"].as_array().is_some_and(|u| !u.is_empty()) && f["owned"] == json!(false), "{f}");
    let over2 = PackageOpts { over_local: true, ..package_opts(&r2, &ex.dir) };
    let (o, _) = fold_package(&over2, &no_check);
    assert!(matches!(&o, Outcome::Refused { code: "shared-file", is_final: true, .. }), "{o:?}");
    assert!(o.words().unwrap().contains("rc_stone.wgsl") && o.words().unwrap().contains("--shared"), "{o:?}");
    assert_eq!(git_s(&r2, &["rev-parse", "main"]).unwrap(), old2);
    nothing_left(&r2);
    let (o, _) = fold_package(&PackageOpts { shared: true, ..over2 }, &no_check);
    assert!(matches!(o, Outcome::Done(_)), "{o:?}");
    assert!(String::from_utf8(git_show(&r2, "main", stone).unwrap().unwrap()).unwrap().contains("0.62"));
    nothing_left(&r2);
    for d in [maker, r, r2] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// A package's engine commit, from its manifest.
fn ex_engine(dir: &Path) -> Option<String> {
    let m: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("commons.json")).ok()?).ok()?;
    m["engine"]["commit"].as_str().map(str::to_string)
}

#[test]
fn a_downloaded_version_is_folded_in_by_one_command() {
    if !git_ok() {
        return;
    }
    // The version as Evani.app would hand it back: made on another PC from the same engine.
    let maker = repo("fold-package-maker", &|_| {});
    let ex = export(&opts(&maker, &maker.join("out"))).unwrap();
    let version = v12(&ex.content_hash);
    let r = fold_repo("fold-package", &|_| {});
    run(&r, &["branch", "-q", "-D", "col"]);
    // The main branch has moved on, and the owner has unsaved work in a file the version doesn't touch.
    let old = commit_on(&r, "main", &[("docs/a.md", "a\n")], "engine moves on");
    put(&r, "docs/a.md", "a\nthe owner's unsaved line\n");
    let status = git_s(&r, &["status", "--porcelain"]).unwrap();
    let checks = Cell::new(0);
    let check = |_: &Path| -> i32 {
        checks.set(checks.get() + 1);
        0
    };
    let (first, text) = fold_package(&package_opts(&r, &ex.dir), &check);
    assert!(matches!(first, Outcome::Done(_)), "{first:?}");
    let p = first.proof().unwrap().clone();
    let new = git_s(&r, &["rev-parse", "main"]).unwrap();
    assert!(text.contains("imported into main") && checks.get() == 1, "{text}");
    // One commit on top of where the main branch was (an import is no merge).
    assert_eq!(git_s(&r, &["rev-parse", "main^"]).unwrap(), old);
    assert_eq!(git_s(&r, &["rev-list", "--count", &format!("{old}..main")]).unwrap(), "1");
    assert_eq!((p["block"].as_str(), p["version"].as_str(), p["content_hash"].as_str(), p["source"].as_str()), (Some("rocks-pebbles@photoreal"), Some(version.as_str()), Some(ex.content_hash.as_str()), Some("import")));
    assert_eq!((p["commit"].as_str(), p["main"].as_str(), p["written"].as_u64(), p["checked"].as_bool()), (Some(new.as_str()), Some("main"), Some(6), Some(true)));
    // The record at the main branch: the block's local version, the importer's own record, the score, the log.
    let cat: Value = serde_json::from_slice(&git_show(&r, "main", "catalog/procedural/commons.json").unwrap().unwrap()).unwrap();
    let e = &cat["local"]["rocks-pebbles@photoreal"];
    assert_eq!((e["version"].as_str(), e["source"].as_str(), e["score"]["stars"].as_f64(), e["at"].as_str()), (Some(version.as_str()), Some("import"), Some(4.0), Some("2026-11-23T12:00:00Z")));
    assert_eq!(cat["adopted"]["rocks-pebbles@photoreal"]["version_id"].as_str(), Some(version.as_str()));
    assert!(String::from_utf8(git_show(&r, "main", "catalog/procedural/references.json").unwrap().unwrap()).unwrap().contains("\"score\": 4.0,"));
    let dec = String::from_utf8(git_show(&r, "main", "DECISIONS.md").unwrap().unwrap()).unwrap();
    assert!(dec.contains(&format!("## Import: rocks-pebbles@photoreal version {version}, 4 stars (2026-11-23)")) && dec.matches("Written by `cargo xtask commons fold --package`").count() == 1, "{dec}");
    // The main checkout: the version's files are there, the owner's unsaved work is as it was, nothing new shows.
    assert!(std::fs::read_to_string(r.join("crates/evani-procedural-lib/src/rocks.rs")).unwrap().contains("5.5"));
    assert!(r.join("crates/evani-procedural-lib/src/pebbles.rs").is_file() && !r.join("crates/evani-procedural-lib/src/old.rs").exists());
    assert_eq!(std::fs::read_to_string(r.join("docs/a.md")).unwrap(), "a\nthe owner's unsaved line\n");
    assert_eq!(git_s(&r, &["status", "--porcelain"]).unwrap(), status);
    // Each changed file's earlier copy is kept in the project (for `registry version rollback --restore`).
    assert!(r.join(".evani/commons/registry/rocks-pebbles@photoreal").join(&version).join("before/crates/evani-procedural-lib/src/rocks.rs").is_file());
    nothing_left(&r);
    let st = outcome::status(&r);
    let row = st.proof().unwrap()["blocks"].as_array().unwrap().iter().find(|x| x["block"] == "rocks-pebbles@photoreal").unwrap().clone();
    assert_eq!((row["version"].as_str(), row["source"].as_str(), row["score"]["stars"].as_f64()), (Some(version.as_str()), Some("import"), Some(4.0)));
    // Twice is once: `already`, nothing moved, nothing checked again.
    let (again, _) = fold_package(&package_opts(&r, &ex.dir), &check);
    assert!(matches!(again, Outcome::Already(_)), "{again:?}");
    assert_eq!((again.proof().unwrap()["version"].as_str(), git_s(&r, &["rev-parse", "main"]).unwrap(), checks.get()), (Some(version.as_str()), new.clone(), 1));
    // E-12 fault A: the answer still names the main-branch commit that holds it. The
    // version's round commit is the maker's (another repository), never in this history.
    let ap = again.proof().unwrap();
    assert_eq!((ap["commit"].as_str(), ap["recorded"].as_str(), ap["already_adopted"].as_bool()), (Some(new.as_str()), Some(new.as_str()), Some(true)), "{ap}");
    assert!(git_s(&r, &["cat-file", "-t", cat["local"]["rocks-pebbles@photoreal"]["round_commit"].as_str().unwrap()]).is_err(), "the maker's commit is not in this project");
    // Later commits on the main branch, one of them touching the catalogue for another
    // block, leave the answer on the commit that wrote this block's record.
    commit_on(&r, "main", &[("docs/b.md", "b\n")], "engine moves on again");
    let mut c2 = cat.clone();
    c2["local"]["other@photoreal"] = json!({ "version": "aaaaaaaaaaaa", "content_hash": "sha256:00" });
    commit_on(&r, "main", &[("catalog/procedural/commons.json", &format!("{}\n", serde_json::to_string_pretty(&c2).unwrap()))], "another block recorded");
    let (third, text) = fold_package(&package_opts(&r, &ex.dir), &check);
    assert!(matches!(third, Outcome::Already(_)), "{third:?}");
    assert_eq!(third.proof().unwrap()["commit"].as_str(), Some(new.as_str()), "{text}");
    assert_eq!(third.json()["already"].as_bool(), Some(true));
    nothing_left(&r);
    // conflict: this project's main branch changed the same line. Final, the file named, nothing moved.
    let r2 = fold_repo("fold-package-conflict", &|_| {});
    let old = commit_on(&r2, "main", &[("crates/evani-procedural-lib/src/rocks.rs", &rocks(&[(5, "pub fn f5() -> f32 { 9.0 }")]))], "main changes the same line");
    let (o, _) = fold_package(&package_opts(&r2, &ex.dir), &no_check);
    assert!(matches!(&o, Outcome::Refused { code: "conflict", is_final: true, .. }), "{o:?}");
    assert!(o.words().unwrap().contains("rocks.rs"), "{o:?}");
    assert_eq!(git_s(&r2, &["rev-parse", "main"]).unwrap(), old);
    assert_eq!(git_s(&r2, &["status", "--porcelain"]).unwrap(), "", "the main checkout is as it was");
    nothing_left(&r2);
    // check-failed: clean on the main branch, not clean with the version in. Final.
    let r3 = fold_repo("fold-package-check", &|_| {});
    let old = git_s(&r3, &["rev-parse", "main"]).unwrap();
    let with_version = |wt: &Path| -> i32 { i32::from(wt.join("crates/evani-procedural-lib/src/pebbles.rs").exists()) };
    let (o, _) = fold_package(&package_opts(&r3, &ex.dir), &with_version);
    assert!(matches!(&o, Outcome::Refused { code: "check-failed", is_final: true, .. }), "{o:?}");
    assert_eq!(git_s(&r3, &["rev-parse", "main"]).unwrap(), old);
    nothing_left(&r3);
    // The lock is the folds' one lock: a living fold holds it, so the import waits.
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    put(&r3, crate::commons_fold::LOCK, &format!("{{\"token\": \"someone-else\", \"pid\": 1, \"round\": \"r_other\", \"heartbeat\": {now}}}\n"));
    let (o, _) = fold_package(&package_opts(&r3, &ex.dir), &no_check);
    assert!(matches!(&o, Outcome::Wait { reason: "lock-held", .. }), "{o:?}");
    std::fs::remove_file(r3.join(crate::commons_fold::LOCK)).unwrap();
    // not-a-package, and the command's arguments: a round or a package, not both, not neither.
    let (o, _) = fold_package(&package_opts(&r3, &r3.join("no-such-folder")), &no_check);
    assert_eq!(o.code(), Some("not-a-package"), "{o:?}");
    let args = |a: &[&str]| -> Vec<String> { a.iter().map(|s| s.to_string()).collect() };
    assert_eq!(crate::commons_fold::run(&r3, &args(&["--package", "p", "--round", "b.json"])).0.code(), Some("bad-arguments"));
    assert_eq!(crate::commons_fold::run(&r3, &args(&["--json"])).0.code(), Some("bad-arguments"));
    assert_eq!(crate::commons_fold::run(&r3, &args(&["--package", "p", "--server-score", "9"])).0.code(), Some("bad-arguments"));
    for d in [maker, r, r2, r3] {
        let _ = std::fs::remove_dir_all(d);
    }
}

// ---------- E-11: the build's preflight keeps the website's static rules (BUGS F-46) ----------

/// The static rules Evani.app keeps, as data: `tools/studio/commons-static-rules.json`, every number and
/// verdict written by Evani.App's own code and held to it by `commons-static-rules.test.mjs`. Read when
/// the test runs (not include_str!: the engine pack carries tools/xtask, not tools/studio).
fn static_rules() -> Value {
    let f = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/studio/commons-static-rules.json");
    serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap()
}

/// F-46: rounds were sent that the website refuses for good, because its static rules were known only
/// at the send. The packer's copy of each rule gives the website's verdict on every case of the shared
/// file, and the build's own preflight (`commons pack --dry-run` on a round not reviewed yet) applies
/// that copy: what it passes, the website does not refuse on a static rule.
#[test]
fn preflight_equals_server_static_rules() {
    let f = static_rules();
    let text = |v: &Value| v.as_str().unwrap().to_string();
    // The triangle budgets: the table, the tier it is read at, the kind's words, and which kind an asset gets.
    let b = &f["budgets"];
    let tiers: Vec<String> = b["tiers"].as_array().unwrap().iter().map(text).collect();
    assert_eq!(tiers, ["low", "medium", "high", "ultra"]);
    assert_eq!(b["render_tier"], RENDER_TIER);
    assert_eq!(b["flat"].as_u64(), Some(MAX_TRIANGLES));
    let table = b["table"].as_object().unwrap();
    assert_eq!(table.len(), TRIANGLE_BUDGETS.len(), "the same kinds");
    let at_tier = tiers.iter().position(|t| t == RENDER_TIER).unwrap();
    for (kind, row) in TRIANGLE_BUDGETS {
        let want: Vec<u64> = table[*kind].as_array().unwrap().iter().filter_map(Value::as_u64).collect();
        assert_eq!(row.to_vec(), want, "{kind}");
        // (the packer's own switch: the budgets by kind are live on the website)
        assert_eq!(triangle_budget(kind, KIND_BUDGETS_LIVE), want[at_tier], "{kind} at the render tier");
        assert_eq!(b["labels"][*kind], kind_words(kind), "{kind}");
    }
    let kinds = b["kinds"].as_array().unwrap();
    assert!(kinds.len() >= 400, "{} kind cases", kinds.len());
    for c in kinds {
        assert_eq!(budget_kind(c[0].as_str(), c[1].as_str().unwrap(), c[2].as_str().unwrap()), c[3].as_str().unwrap(), "{c}");
    }
    // The params a version may carry: the website's verdict on every case.
    let p = &f["params"];
    let cases = p["cases"].as_array().unwrap();
    assert!(cases.len() >= 35, "{} params cases", cases.len());
    for c in cases {
        let got = params_problem(c["params"].as_object().unwrap());
        assert_eq!(got.is_none(), c["ok"].as_bool().unwrap(), "{}: {got:?}", c["name"]);
    }
    let many = |n: u64| -> Map<String, Value> { (0..n).map(|i| (format!("kit.rocks_pebbles.p{i}"), Value::from(i))).collect() };
    for c in p["counts"].as_array().unwrap() {
        assert_eq!(params_problem(&many(c["count"].as_u64().unwrap())).is_none(), c["ok"].as_bool().unwrap(), "{}", c["name"]);
    }
    assert_eq!(p["max"].as_u64(), Some(MAX_PARAMS as u64));
    // The scene set-up: its version, every range, the backdrops, the views and the shot sizes.
    let s = &f["setup"];
    let ranges = s["ranges"].as_object().unwrap();
    assert_eq!(ranges.len(), 18);
    for (name, r) in ranges {
        assert_eq!(crate::commons_setup::range(name), (r[0].as_f64().unwrap(), r[1].as_f64().unwrap()), "{name}");
    }
    assert_eq!(s["backdrops"], json!(crate::commons_setup::BACKDROPS));
    assert_eq!(s["views"], json!(crate::commons_setup::VIEWS));
    let base = &s["base"];
    assert_eq!(crate::commons_setup::read_scene_setup(base), Ok(()), "the base set-up is a good one");
    let with = |k: &str, v: Value| {
        let mut x = base.clone();
        x[k] = v;
        crate::commons_setup::read_scene_setup(&x).err().map(|e| e.field)
    };
    assert_eq!(s["version"], base["v"]);
    assert_eq!(with("v", json!(2)).as_deref(), Some("v"), "another version is refused");
    for c in s["sizes"].as_array().unwrap() {
        let want = if c["ok"].as_bool().unwrap() { None } else { Some("size") };
        assert_eq!(with("size", c["size"].clone()).as_deref(), want, "size {}", c["size"]);
    }
    // Painted light is a measure of rendered pairs, not of a package's files: the floor the pair check
    // refuses under is the website's.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let pair = std::fs::read_to_string(root.join("tools/studio/asset-pair-check.mjs")).unwrap();
    assert!(pair.contains(&format!("export const MIN_LIGHT_SWAP = {};", f["light"]["min_light_swap"])), "the pair check's light-swap floor");
    // The JS side (the pair check and the shoot tool) on the same file, and Evani.App's own code on it
    // when its checkout is at hand. Skipped without Node.
    match Command::new("node").arg("--test").arg(root.join("tools/studio/commons-static-rules.test.mjs")).current_dir(&root).output() {
        Ok(out) => assert!(out.status.success(), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)),
        Err(_) => eprintln!("node not found: the commons-static-rules tests were skipped"),
    }
    // The build's own preflight applies each of them: a round not reviewed yet, asked with --dry-run.
    if !git_ok() {
        return;
    }
    let r = repo("static-rules", &|_| {});
    let preflight = |edit: &dyn Fn(&mut Value), files: &dyn Fn(&Path)| -> Outcome {
        let bundle = bundle_at(&r, &|v| {
            v["review"] = Value::Null;
            edit(v);
        });
        files(bundle.parent().unwrap());
        pack_to(&r, &bundle, "out", true)
    };
    let passes = |o: &Outcome| o.proof().is_some_and(|p| p["preflight"] == true);
    let same = |_: &Path| {};
    // One triangle over a kind's limit at the render tier is refused for good; a landscape at its own
    // limit is taken (the kind's number, not the flat one).
    let sized = |kind: &str, n: u64| {
        preflight(
            &|v| {
                v["budget"] = json!({ "kind": kind });
                v["build"]["stats"]["triangles"] = json!(n);
            },
            &same,
        )
    };
    for (kind, row) in TRIANGLE_BUDGETS {
        let over = sized(kind, row[at_tier] + 1);
        assert!(matches!(&over, Outcome::Refused { code: "over-triangle-budget", is_final: true, .. }), "{kind} one over: {over:?}");
    }
    let at = sized("landscape", triangle_budget("landscape", true));
    assert!(passes(&at), "a landscape at its limit: {at:?}");
    // The params beside the bundle, one case of each rule (every case's verdict is held above; a pack
    // of each would only cost time): what the website refuses is refused here, for good.
    let with_params = |text: String| preflight(&|_| {}, &|d| std::fs::write(d.join("params.json"), &text).unwrap());
    let refused_params = |o: &Outcome| matches!(o, Outcome::Refused { is_final: true, .. }) && o.words().unwrap().contains("params.json");
    let wired = [
        "the dev scene's view param",
        "the server's sun (the light must stay real)",
        "the server's clock",
        "a name that only starts like the staging",
        "a library param (procedural.<category>.<asset>.<name>)",
        "a string value",
    ];
    for name in wired {
        let c = cases.iter().find(|c| c["name"] == name).unwrap_or_else(|| panic!("the shared file lost its case `{name}`"));
        let o = with_params(c["params"].to_string());
        assert_eq!(passes(&o), c["ok"].as_bool().unwrap(), "{name}: {o:?}");
        assert_eq!(refused_params(&o), !c["ok"].as_bool().unwrap(), "{name}: {o:?}");
    }
    let over = with_params(Value::Object(many(p["max"].as_u64().unwrap() + 1)).to_string());
    assert!(refused_params(&over), "{over:?}");
    // The set-up record beside the bundle: outside a range or an unknown field is refused naming the
    // field. A good one gets past every rule of the read (this small repository has no render app,
    // which is the one thing left to refuse it).
    let with_setup = |set: &dyn Fn(&mut Value)| -> Outcome {
        preflight(&|v| v["paths"]["setup"] = json!("setup.json"), &|d| {
            let mut setup = base.clone();
            set(&mut setup);
            let picture = sha_hex(&std::fs::read(d.join("picture.png")).unwrap());
            let record = json!({ "format": crate::commons_setup::RECORD_FORMAT, "app": crate::commons_setup::RENDER_APP, "asset": "rocks-pebbles", "picture": "picture.png", "picture_sha256": picture, "setup": setup });
            std::fs::write(d.join("setup.json"), record.to_string()).unwrap();
        })
    };
    let refused_at = |o: &Outcome, field: &str| matches!(o, Outcome::Refused { code: "bad-setup", is_final: true, .. }) && o.words().unwrap().contains(&format!("staging.setup {field}"));
    let o = with_setup(&|x| x["camera"]["pitch_deg"] = json!(120));
    assert!(refused_at(&o, "camera.pitch_deg"), "{o:?}");
    let o = with_setup(&|x| x["light"]["sun_pitch_deg"] = json!(0));
    assert!(refused_at(&o, "light.sun_pitch_deg"), "{o:?}");
    let o = with_setup(&|x| x["camera"]["script"] = json!("run.sh"));
    assert!(refused_at(&o, "camera.script"), "{o:?}");
    let good = with_setup(&|_| {});
    assert!(good.code() == Some("bad-setup") && good.words().unwrap().contains("render app") && !good.words().unwrap().contains("readSceneSetup"), "{good:?}");
    let _ = std::fs::remove_dir_all(&r);
}

// ---------- one name per block (2026-11-25): a material's short library id is an alias of its long catalogue id ----------

const ID_MATS: &str = r#"{"rows":[
    {"id":"ground.soil.loam","name":"Soil, dark loam","category":"land","subcategory":"soil"},
    {"id":"ground.snow.fresh","name":"Snow, fresh powder","category":"land","subcategory":"snow_ice_ground"}]}"#;
const SNOW_LONG: &str = "material-land-snow-ice-ground-snow-fresh-powder";
const SNOW_SHORT: &str = "material-snow-fresh-powder";

/// `fold_repo` whose round and main branch both carry the material catalogue.
fn ids_repo(name: &str) -> PathBuf {
    let r = fold_repo(name, &|r: &Path| put(r, "catalog/materials/materials.json", ID_MATS));
    commit_on(&r, "main", &[("catalog/materials/materials.json", ID_MATS)], "the material catalogue");
    r
}

fn main_record(r: &Path) -> Value {
    serde_json::from_slice(&git_show(r, "main", "catalog/procedural/commons.json").unwrap().unwrap()).unwrap()
}

fn snow_rows(p: &Value) -> Vec<Value> {
    p["blocks"].as_array().unwrap().iter().filter(|b| b["block"].as_str().is_some_and(|k| k.contains("snow"))).cloned().collect()
}

#[test]
fn a_material_packs_under_its_long_id_with_the_real_library_feature() {
    if !git_ok() {
        return;
    }
    let r = ids_repo("ids-pack");
    let short = pack_to(&r, &bundle_at(&r, &|v| v["block"] = json!(format!("{SNOW_SHORT}@photoreal"))), "out", false);
    let long = pack_to(&r, &bundle_at(&r, &|v| v["block"] = json!(format!("{SNOW_LONG}@photoreal"))), "out", false);
    let (ps, pl) = (short.proof().unwrap_or_else(|| panic!("{short:?}")).clone(), long.proof().unwrap_or_else(|| panic!("{long:?}")).clone());
    // Both names are the one block, and pack to the one package (the second answer is `already`).
    let canonical = format!("{SNOW_LONG}@photoreal");
    assert_eq!((ps["block"].as_str(), pl["block"].as_str()), (Some(canonical.as_str()), Some(canonical.as_str())));
    assert_eq!(ps["content_hash"], pl["content_hash"]);
    assert!(matches!(long, Outcome::Already(_)), "{long:?}");
    assert_eq!(ps["block_id"], json!({ "given": format!("{SNOW_SHORT}@photoreal"), "canonical": canonical, "feature": SNOW_SHORT, "aliased": true }));
    assert_eq!(pl["block_id"]["aliased"], false);
    // The package: keyed by the long id, its feature the library's real one (the short key).
    let m = verify(Path::new(ps["dir"].as_str().unwrap())).unwrap().manifest;
    assert_eq!(m["asset"]["key"], SNOW_LONG);
    assert_eq!(
        (m["asset"]["feature"].as_str(), m["render"]["asset_feature"].as_str()),
        (Some("evani-procedural-lib/material-snow-fresh-powder"), Some("evani-procedural-lib/material-snow-fresh-powder"))
    );
    assert!(ps["dir"].as_str().unwrap().contains(&format!("{SNOW_LONG}@photoreal-")));
    // Any other block is as before: its own key, its own feature, no alias.
    let rocks = pack_to(&r, &bundle_at(&r, &|_| {}), "out-rocks", false);
    let p = rocks.proof().unwrap_or_else(|| panic!("{rocks:?}"));
    assert_eq!((p["block"].as_str(), p["block_id"]["aliased"].as_bool(), p["block_id"]["feature"].as_str()), (Some("rocks-pebbles@photoreal"), Some(false), Some("rocks-pebbles")));
    let m = verify(Path::new(p["dir"].as_str().unwrap())).unwrap().manifest;
    assert_eq!((m["asset"]["key"].as_str(), m["asset"]["feature"].as_str()), (Some("rocks-pebbles"), Some("evani-procedural-lib/rocks-pebbles")));
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn a_fold_under_either_id_leaves_one_record_and_status_shows_one_block() {
    if !git_ok() {
        return;
    }
    let r = ids_repo("ids-fold");
    let (canonical, short) = (format!("{SNOW_LONG}@photoreal"), format!("{SNOW_SHORT}@photoreal"));
    // The main branch already holds the block under its short id (an older fold).
    let older = json!({ "version": "5f0870ac97c3", "content_hash": "sha256:5f08", "source": "fold", "round": "r_short", "score": { "stars": 2.5, "total": 52.8 }, "at": "2026-11-20T00:00:00Z" });
    let rec = json!({ "format": "evani-commons-adopted/1", "adopted": {}, "local": { short.clone(): older } });
    commit_on(&r, "main", &[("catalog/procedural/commons.json", &format!("{}\n", serde_json::to_string_pretty(&rec).unwrap()))], "an older fold under the short id");
    let st = outcome::status(&r);
    let rows = snow_rows(st.proof().unwrap());
    assert_eq!(rows.len(), 1, "one block before the fold too: {rows:#?}");
    assert_eq!((rows[0]["block"].as_str(), rows[0]["version"].as_str()), (Some(canonical.as_str()), Some("5f0870ac97c3")));
    // The fold, of a round under the long id.
    let b = bundle_at(&r, &|v| v["block"] = json!(format!("{SNOW_LONG}@photoreal")));
    let (o, _) = fold(&fold_opts(&r, &b), &|_: &Path| 0);
    let p = o.proof().unwrap_or_else(|| panic!("{o:?}")).clone();
    assert_eq!((p["block"].as_str(), p["block_id"]["aliased"].as_bool()), (Some(canonical.as_str()), Some(false)));
    let cat = main_record(&r);
    let local = cat["local"].as_object().unwrap();
    assert_eq!(local.keys().collect::<Vec<_>>(), [&canonical], "{cat:#}");
    assert_eq!(local[&canonical]["round"], "r_01JTESTROUND0000000000000");
    // The short-id record is kept, whole, in `merged`.
    let m = &cat["merged"][0];
    assert_eq!((m["block"].as_str(), m["record"]["version"].as_str(), m["into"].as_str()), (Some(short.as_str()), Some("5f0870ac97c3"), Some(canonical.as_str())));
    let dec = String::from_utf8(git_show(&r, "main", "DECISIONS.md").unwrap().unwrap()).unwrap();
    assert!(dec.contains(&format!("## Fold: {canonical} round 4")), "{dec}");
    // Status: one block, its alias named, the merged record listed.
    let st = outcome::status(&r);
    let rows = snow_rows(st.proof().unwrap());
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!((rows[0]["round"].as_str(), rows[0]["aliases"][0].as_str()), (Some("r_01JTESTROUND0000000000000"), Some(short.as_str())));
    assert_eq!((rows[0]["merged"][0]["version"].as_str(), rows[0]["merged"][0]["migrated"].as_bool()), (Some("5f0870ac97c3"), Some(true)));
    // The same round given under its short id is the same fold: `already`, nothing moved.
    let tip = git_s(&r, &["rev-parse", "main"]).unwrap();
    let b2 = bundle_at(&r, &|v| v["block"] = json!(format!("{SNOW_SHORT}@photoreal")));
    let (again, _) = fold(&fold_opts(&r, &b2), &|_: &Path| 0);
    assert!(matches!(again, Outcome::Already(_)), "{again:?}");
    let ap = again.proof().unwrap();
    assert_eq!((ap["block"].as_str(), ap["block_id"]["aliased"].as_bool()), (Some(canonical.as_str()), Some(true)));
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), tip);
    nothing_left(&r);
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn a_live_long_id_version_imports_over_a_short_id_record_and_old_short_packages_still_read() {
    if !git_ok() {
        return;
    }
    let r = ids_repo("ids-import");
    let mut o = opts(&r, &r.join("out"));
    o.asset = SNOW_LONG.to_string();
    let ex = export(&o).unwrap();
    let d = clone(&r, "ids-import-dest");
    let (canonical, short) = (format!("{SNOW_LONG}@photoreal"), format!("{SNOW_SHORT}@photoreal"));
    // This project recorded the block under its short id before.
    let rec = json!({ "format": "evani-commons-adopted/1",
        "adopted": { short.clone(): { "version_id": "5f0870ac97c3", "content_hash": "sha256:5f08", "score": 2.5 } },
        "local": { short.clone(): { "version": "5f0870ac97c3", "content_hash": "sha256:5f08", "source": "fold", "round": "r_short", "score": { "stars": 2.5, "total": 52.8 } } } });
    put(&d, "catalog/procedural/commons.json", &format!("{}\n", serde_json::to_string_pretty(&rec).unwrap()));
    let (out, _) = import_outcome(&ex.dir, &imp(&d), &no_check);
    let p = out.proof().unwrap_or_else(|| panic!("{out:?}")).clone();
    assert!(matches!(out, Outcome::Done(_)), "{out:?}");
    assert_eq!((p["block"].as_str(), p["block_id"]["aliased"].as_bool()), (Some(canonical.as_str()), Some(false)));
    let read = || -> Value { serde_json::from_str(&std::fs::read_to_string(d.join("catalog/procedural/commons.json")).unwrap()).unwrap() };
    let cat = read();
    for t in ["local", "adopted", "versions"] {
        let keys: Vec<&String> = cat[t].as_object().unwrap().keys().collect();
        assert_eq!(keys, [&canonical], "{t}: {cat:#}");
    }
    assert_eq!(cat["local"][&canonical]["version"].as_str(), Some(v12(&ex.content_hash).as_str()));
    let merged: Vec<(&str, &str)> = cat["merged"].as_array().unwrap().iter().map(|m| (m["table"].as_str().unwrap(), m["block"].as_str().unwrap())).collect();
    assert_eq!(merged, [("local", short.as_str()), ("adopted", short.as_str())]);
    let st = outcome::status(&d);
    assert_eq!(snow_rows(st.proof().unwrap()).len(), 1);
    // Twice is once.
    let (again, _) = import_outcome(&ex.dir, &imp(&d), &no_check);
    assert!(matches!(again, Outcome::Already(_)), "{again:?}");
    // An older package keyed by the short id still verifies and imports as the same block.
    let old = repacked(&ex.dir, &r.join("short-pkg"), &[], &[], &|m: &mut Value| m["asset"]["key"] = json!(SNOW_SHORT));
    assert_eq!(verify(&old).unwrap().key(), short);
    let (o2, _) = import_outcome(&old, &imp(&d), &no_check);
    let p2 = o2.proof().unwrap_or_else(|| panic!("{o2:?}"));
    assert_eq!((p2["block"].as_str(), p2["block_id"]["given"].as_str(), p2["block_id"]["aliased"].as_bool()), (Some(canonical.as_str()), Some(short.as_str()), Some(true)));
    assert_eq!(read()["local"].as_object().unwrap().len(), 1);
    for dir in [r, d] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[test]
fn the_records_migration_merges_a_double_record_once() {
    if !git_ok() {
        return;
    }
    let r = ids_repo("ids-migrate");
    let (canonical, short_key) = (format!("{SNOW_LONG}@photoreal"), format!("{SNOW_SHORT}@photoreal"));
    let long = json!({ "version": "ff5941277e89", "content_hash": "sha256:ff59", "source": "fold", "round": "r76", "score": { "stars": 3, "total": 57.8 }, "at": "2026-11-24T20:42:30Z" });
    let short = json!({ "version": "5f0870ac97c3", "content_hash": "sha256:5f08", "source": "fold", "round": "r112", "score": { "stars": 2.5, "total": 52.8 }, "at": "2026-11-25T00:26:01Z" });
    let rocks = json!({ "version": "479c7e1bfeaf", "content_hash": "sha256:479c", "source": "fold", "round": "r_rocks", "score": { "stars": 4 } });
    let rec = json!({ "format": "evani-commons-adopted/1", "adopted": {}, "local": { canonical.clone(): long.clone(), short_key.clone(): short.clone(), "rocks-pebbles@photoreal": rocks.clone() } });
    commit_on(&r, "main", &[("catalog/procedural/commons.json", &format!("{}\n", serde_json::to_string_pretty(&rec).unwrap()))], "a double record");
    let before = git_s(&r, &["rev-parse", "main"]).unwrap();
    // Before it: status already shows one snow block, the higher score current, the other not yet migrated.
    let st = outcome::status(&r);
    let rows = snow_rows(st.proof().unwrap());
    assert_eq!((rows.len(), rows[0]["version"].as_str(), rows[0]["merged"][0]["migrated"].as_bool()), (1, Some("ff5941277e89"), Some(false)));
    let mo = |dry: bool| crate::commons_fold::MigrateOpts { root: r.clone(), main: None, dry_run: dry, check: true, when: Some("2026-11-25T12:00:00Z".into()) };
    // --dry-run: what it would do, nothing written, nothing locked.
    let (dry, text) = crate::commons_fold::migrate(&mo(true), &|_: &Path| 0);
    let p = dry.proof().unwrap_or_else(|| panic!("{dry:?}")).clone();
    assert!(matches!(dry, Outcome::Done(_)) && p["dry_run"] == true && text.contains("--dry-run"), "{dry:?}");
    assert_eq!((p["changes"].as_array().unwrap().len(), p["changes"][0]["action"].as_str(), p["changes"][0]["current"].as_str()), (1, Some("merged"), Some("ff5941277e89")));
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), before);
    nothing_left(&r);
    // The real run: one commit on main, one snow record, the other kept whole.
    let checks = Cell::new(0);
    let count = |_: &Path| -> i32 {
        checks.set(checks.get() + 1);
        0
    };
    let (real, _) = crate::commons_fold::migrate(&mo(false), &count);
    assert!(matches!(real, Outcome::Done(_)), "{real:?}");
    let new = git_s(&r, &["rev-parse", "main"]).unwrap();
    assert!(new != before && git_s(&r, &["rev-parse", "main^"]).unwrap() == before && checks.get() == 1);
    let cat = main_record(&r);
    assert_eq!(cat["local"].as_object().unwrap().len(), 2, "{cat:#}");
    assert_eq!(cat["local"][&canonical], long);
    assert_eq!(cat["local"]["rocks-pebbles@photoreal"], rocks, "other blocks untouched");
    assert_eq!((cat["merged"][0]["record"].clone(), cat["merged"][0]["block"].as_str()), (short, Some(short_key.as_str())));
    let dec = String::from_utf8(git_show(&r, "main", "DECISIONS.md").unwrap().unwrap()).unwrap();
    assert!(dec.contains("## Records: one name per block (2026-11-25)"), "{dec}");
    assert!(git_s(&r, &["log", "-1", "--format=%s", "main"]).unwrap().starts_with("Records: one name per block"));
    nothing_left(&r);
    let st = outcome::status(&r);
    assert_eq!(snow_rows(st.proof().unwrap())[0]["merged"][0]["migrated"].as_bool(), Some(true));
    // Twice is once: `already`, main where it was.
    let (again, _) = crate::commons_fold::migrate(&mo(false), &|_: &Path| 0);
    assert!(matches!(again, Outcome::Already(_)), "{again:?}");
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), new);
    // The command's answers: resolve either way, and the usage as a refusal.
    let (res, _) = crate::commons_fold::run_ids(&r, &[String::from("--resolve"), short_key.clone()]);
    assert_eq!((res.proof().unwrap()["canonical"].as_str(), res.proof().unwrap()["aliased"].as_bool()), (Some(canonical.as_str()), Some(true)));
    let (res, _) = crate::commons_fold::run_ids(&r, &[String::from("--resolve"), String::from("rocks-pebbles")]);
    assert_eq!((res.proof().unwrap()["canonical"].as_str(), res.proof().unwrap()["aliases"].as_array().map(Vec::len)), (Some("rocks-pebbles"), Some(0)));
    assert_eq!(crate::commons_fold::run_ids(&r, &[]).0.code(), Some("bad-arguments"));
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn a_composites_linked_material_gets_its_one_current_version() {
    let (canonical, short) = (format!("{SNOW_LONG}@photoreal"), format!("{SNOW_SHORT}@photoreal"));
    let store = json!({ "local": {
        canonical.clone(): { "version": "ff5941277e89", "score": { "total": 57.8 } },
        short: { "version": "5f0870ac97c3", "score": { "total": 52.8 } },
        "rocks-pebbles@photoreal": { "version": "479c7e1bfeaf" } } });
    let mut v = json!({ "triangles": 1, "linked": ["material:ground.snow.fresh", "rocks-pebbles"], "left_out": [] });
    crate::commons_stats::with_versions(&mut v, &store, Some(ID_MATS.as_bytes()), "photoreal");
    assert_eq!(v["linked"][0], json!({ "block": "material:ground.snow.fresh", "key": canonical, "version": "ff5941277e89" }));
    assert_eq!(v["linked"][1], json!({ "block": "rocks-pebbles", "key": "rocks-pebbles@photoreal", "version": "479c7e1bfeaf" }));
}

/// Column 119, 2026-11-26: Evani.App folded a round, then packed it again before it
/// sent it (another area, an added original reference), so Evani.app's live id was
/// not the one the fold recorded, and every composite that linked the block was
/// labelled with the fold's id. The live package is the very round this branch holds:
/// a plain `fold --package` of it records its id and writes no file, even where later
/// commits changed the round's files so the plain import would conflict. A package
/// of any other round is still refused as before.
#[test]
fn the_same_round_packed_again_adopts_the_live_id_and_writes_no_file() {
    if !git_ok() {
        return;
    }
    let r = fold_repo("same-round", &|_| {});
    let b = bundle_at(&r, &|_| {});
    let (folded, _) = fold(&fold_opts(&r, &b), &no_check);
    assert!(matches!(folded, Outcome::Done(_)), "{folded:?}");
    let round = git_s(&r, &["rev-parse", "col"]).unwrap();
    let fold_version = folded.proof().unwrap()["version"].as_str().unwrap().to_string();
    // Another block's fold changes the line beside the round's own change, as later folds do to a crate root.
    let rk = "crates/evani-procedural-lib/src/rocks.rs";
    let old = commit_on(&r, "main", &[(rk, &rocks(&[(5, "pub fn f5() -> f32 { 5.5 }"), (6, "pub fn f6() -> f32 { 6.6 }"), (25, "pub fn f25() -> f32 { 25.5 }")]))], "Fold: other-block@photoreal round 2");
    // The round packed again as the send needs it: another area, so another id.
    let again = bundle_at(&r, &|v| v["area"] = json!("community"));
    let live = pack_to(&r, &again, "live", false);
    let live_dir = PathBuf::from(live.proof().unwrap_or_else(|| panic!("{live:?}"))["dir"].as_str().unwrap());
    let live_version = live.proof().unwrap()["version"].as_str().unwrap().to_string();
    let live_hash = live.proof().unwrap()["content_hash"].as_str().unwrap().to_string();
    assert_ne!(live_version, fold_version, "the re-pack is another version id");
    // Without the record of that round the plain import would refuse it (the bug's shape).
    assert!(!crate::commons::file_states_at(&r, &old, &verify(&live_dir).unwrap()).unwrap().iter().all(|s| s.state == "as-version"));
    // Still refused, nothing written: (a) a package that names the round's commit but whose code is not the
    // round's (made from another round, its manifest pointed at this one and sealed again).
    let odd = repo("same-round-odd", &|d| put(d, "crates/evani-procedural-lib/src/pebbles.rs", "pub fn pebbles() -> u32 {\n    9\n}\n"));
    let forged = forge_round_commit(&export(&opts(&odd, &odd.join("out"))).unwrap().dir, &round);
    assert_eq!(verify(&forged).unwrap().manifest["version"]["commit"].as_str(), Some(round.as_str()));
    let (o, _) = fold_package(&package_opts(&r, &forged), &no_check);
    assert!(matches!(&o, Outcome::Refused { code: "conflict", is_final: true, .. }), "{o:?}");
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), old);
    nothing_left(&r);
    // (b) a block whose record is a kept copy, even one naming that round commit.
    let cat_path = "catalog/procedural/commons.json";
    let folded_cat = String::from_utf8(git_show(&r, "main", cat_path).unwrap().unwrap()).unwrap();
    let mut kept: Value = serde_json::from_str(&folded_cat).unwrap();
    kept["local"]["rocks-pebbles@photoreal"]["source"] = json!("kept-local");
    kept["local"]["rocks-pebbles@photoreal"]["kept_local"] = json!(true);
    let kept_at = commit_on(&r, "main", &[(cat_path, &format!("{}\n", serde_json::to_string_pretty(&kept).unwrap()))], "Keep local: rocks-pebbles@photoreal");
    let (e, _) = fold_package(&PackageOpts { explain: true, ..package_opts(&r, &live_dir) }, &no_check);
    assert!(e.proof().unwrap()["same_round"].is_null(), "{e:?}");
    let (o, _) = fold_package(&package_opts(&r, &live_dir), &no_check);
    assert!(matches!(&o, Outcome::Refused { code: "conflict", is_final: true, .. }), "{o:?}");
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), kept_at);
    nothing_left(&r);
    let old = commit_on(&r, "main", &[(cat_path, &folded_cat)], "the record as the fold left it");
    let status = git_s(&r, &["status", "--porcelain"]).unwrap();
    // --explain says so, read only.
    let (e, _) = fold_package(&PackageOpts { explain: true, ..package_opts(&r, &live_dir) }, &|_: &Path| panic!("--explain runs no check"));
    let p = e.proof().unwrap();
    assert_eq!((p["adoptable"].as_bool(), p["same_round"]["round_commit"].as_str(), p["same_round"]["was"]["version"].as_str()), (Some(true), Some(round.as_str()), Some(fold_version.as_str())), "{p}");
    assert!(p["words"].as_str().unwrap().contains("same round"), "{p}");
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), old);
    // The plain adopt: one commit, the record only.
    let checks = Cell::new(0);
    let check = |_: &Path| -> i32 {
        checks.set(checks.get() + 1);
        0
    };
    let (done, text) = fold_package(&package_opts(&r, &live_dir), &check);
    assert!(matches!(done, Outcome::Done(_)), "{done:?}");
    let new = git_s(&r, &["rev-parse", "main"]).unwrap();
    let p = done.proof().unwrap();
    assert_eq!((p["same_round"].as_bool(), p["version"].as_str(), p["written"].as_u64(), p["commit"].as_str(), checks.get()), (Some(true), Some(live_version.as_str()), Some(0), Some(new.as_str()), 1), "{p}");
    assert!(text.contains("same round") && text.contains("no code file written"), "{text}");
    // The code proof: the fold's own package is not on disk, so its id is read at the round commit, and it is the live package's code.
    assert_eq!((p["code"]["match"].as_bool(), p["code"]["new"].as_str().map(|h| h.starts_with("sha256:"))), (Some(true), Some(true)), "{p}");
    assert_eq!(git_s(&r, &["rev-parse", "main^"]).unwrap(), old);
    let changed = git_s(&r, &["diff", "--name-only", &old, &new]).unwrap();
    assert_eq!(changed, "DECISIONS.md\ncatalog/procedural/commons.json", "no code file changes");
    assert!(git_s(&r, &["log", "-1", "--format=%s", "main"]).unwrap().starts_with(&format!("Record: rocks-pebbles@photoreal round r_01JTESTROUND0000000000000 is version {live_version}")));
    // The record: the live id, the round still named, the fold's id kept as where it came from.
    let cat: Value = serde_json::from_slice(&git_show(&r, "main", "catalog/procedural/commons.json").unwrap().unwrap()).unwrap();
    let e = &cat["local"]["rocks-pebbles@photoreal"];
    assert_eq!((e["version"].as_str(), e["content_hash"].as_str(), e["source"].as_str(), e["round"].as_str(), e["round_commit"].as_str()), (Some(live_version.as_str()), Some(live_hash.as_str()), Some("fold"), Some("r_01JTESTROUND0000000000000"), Some(round.as_str())));
    assert_eq!((e["repacked"]["from"]["version"].as_str(), e["repacked"]["last"]["version"].as_str(), e["score"]["stars"].as_f64()), (Some(fold_version.as_str()), Some(fold_version.as_str()), Some(4.0)), "Evani.app's score, as an import records it");
    assert!(cat["adopted"].get("rocks-pebbles@photoreal").is_none(), "no importer record: nothing was imported");
    assert_eq!(git_s(&r, &["status", "--porcelain"]).unwrap(), status);
    nothing_left(&r);
    // What the composites' count and the heartbeat read: the live id.
    let st = outcome::status(&r);
    let row = st.proof().unwrap()["blocks"].as_array().unwrap().iter().find(|x| x["block"] == "rocks-pebbles@photoreal").unwrap().clone();
    assert_eq!(row["version"].as_str(), Some(live_version.as_str()));
    // Twice is once, and the round's own fold is still `already`.
    let (twice, _) = fold_package(&package_opts(&r, &live_dir), &check);
    assert!(matches!(twice, Outcome::Already(_)), "{twice:?}");
    assert_eq!((git_s(&r, &["rev-parse", "main"]).unwrap(), checks.get()), (new.clone(), 1));
    let (refold, _) = fold(&fold_opts(&r, &b), &check);
    assert!(matches!(refold, Outcome::Already(_)), "{refold:?}");
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), new);
    // Packed a third time: recorded again, and the first id (the fold's) is still the one it came from.
    let third = pack_to(
        &r,
        &bundle_at(&r, &|v| {
            v["area"] = json!("community");
            v["reference"]["generator"] = json!("Google AI Mode");
        }),
        "third",
        false,
    );
    let third_dir = PathBuf::from(third.proof().unwrap_or_else(|| panic!("{third:?}"))["dir"].as_str().unwrap());
    let third_version = third.proof().unwrap()["version"].as_str().unwrap().to_string();
    assert!(third_version != live_version && third_version != fold_version);
    let (t, _) = fold_package(&package_opts(&r, &third_dir), &check);
    assert!(matches!(t, Outcome::Done(_)), "{t:?}");
    let cat: Value = serde_json::from_slice(&git_show(&r, "main", "catalog/procedural/commons.json").unwrap().unwrap()).unwrap();
    let e = &cat["local"]["rocks-pebbles@photoreal"];
    assert_eq!((e["version"].as_str(), e["repacked"]["from"]["version"].as_str(), e["repacked"]["last"]["version"].as_str()), (Some(third_version.as_str()), Some(fold_version.as_str()), Some(live_version.as_str())));
    let new = git_s(&r, &["rev-parse", "main"]).unwrap();
    // Another round's package (made on another PC) is weighed as before: refused, nothing written.
    let maker = repo("same-round-maker", &|_| {});
    let other = export(&opts(&maker, &maker.join("out"))).unwrap();
    let (o, _) = fold_package(&package_opts(&r, &other.dir), &check);
    assert!(matches!(&o, Outcome::Refused { code: "conflict", is_final: true, .. }), "{o:?}");
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), new);
    nothing_left(&r);
    for d in [maker, odd, r] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// A shared scene file the round and another block both change (a scene-precedence list).
const SCENES: &str = "examples/proc-field/kits/evani-kit-proc-field/src/scenes.rs";

fn scenes(features: &[&str], comment: &str, wet: bool) -> String {
    let list = features.iter().map(|f| format!("feature = \"{f}\"")).collect::<Vec<_>>().join(", ");
    let wet = if wet { "\npub fn wet() -> u32 {\n    1\n}\n" } else { "" };
    format!("pub fn build() {{\n    // {comment}\n    #[cfg(not(any({list})))]\n    floor();\n}}\n\npub fn floor() {{}}\n{wet}")
}

/// The round of 2026-12-02 (Gothic flower beds, leaf litter): packed and sent at
/// its commit C1, then its fold clashed, so the author merged the main branch into
/// the round again (C2, resolving the scene list another block changed beside its
/// own), and the fold took the round at C2. `after_pack` runs on the round's branch
/// between C1 and the merge; `resolved` is the merge's copy of the scene file.
/// Returns (repo, the live package at C1, the fold's version id, C1, C2).
fn merged_again_repo(name: &str, after_pack: &dyn Fn(&Path), resolved: &str) -> (PathBuf, PathBuf, String, String, String) {
    let r = fold_repo(name, &|_| {});
    // (the live package is written inside the repo; later commits must not take it in)
    put(&r, ".git/info/exclude", ".evani/\nlive/\n");
    let base = git_s(&r, &["rev-parse", "main"]).unwrap();
    commit_on(&r, "main", &[(SCENES, &scenes(&["x"], "the floor's scene, unless another wins", false))], "engine: the scene list");
    run(&r, &["checkout", "-q", "col"]);
    run(&r, &["merge", "-q", "--no-ff", "-m", "Merge main into the round", "main"]);
    // The round's own scene edit: its feature joins the list, with its own code.
    let c1 = commit_on(&r, "col", &[(SCENES, &scenes(&["x", "pebbles"], "the other one wins over it", true))], "round 4: the pebbles' scene");
    let at = |c: String| {
        let b = base.clone();
        move |v: &mut Value| {
            v["build"]["commit"] = json!(c);
            v["build"]["merge_base"] = json!(b);
        }
    };
    let live_at = at(c1.clone());
    // Packed from the project's main checkout, as Evani.App packs (the pack reads the main branch's line there).
    run(&r, &["checkout", "-q", "main"]);
    let live = pack_to(&r, &bundle_at(&r, &|v| {
        live_at(v);
        v["area"] = json!("community");
    }), "live", false);
    let live_dir = PathBuf::from(live.proof().unwrap_or_else(|| panic!("{live:?}"))["dir"].as_str().unwrap());
    after_pack(&r);
    // Another block's fold: the same scene list gains its feature, and the comment beside it changes.
    commit_on(
        &r,
        "main",
        &[(SCENES, &scenes(&["x", "other"], "the other two win over it", false)), ("crates/evani-procedural-lib/src/rocks.rs", &rocks(&[(15, "pub fn f15() -> f32 { 15.5 }")]))],
        "Fold: other-block@gothic round 1",
    );
    run(&r, &["checkout", "-q", "col"]);
    let _ = Command::new("git").arg("-C").arg(&r).args(["merge", "-q", "--no-ff", "-m", "Merge main into the round again", "main"]).output().unwrap();
    put(&r, SCENES, resolved);
    run(&r, &["add", "-A"]);
    run(&r, &["commit", "-q", "--no-edit"]);
    let c2 = git_s(&r, &["rev-parse", "HEAD"]).unwrap();
    run(&r, &["checkout", "-q", "main"]);
    let (folded, _) = fold(&fold_opts(&r, &bundle_at(&r, &at(c2.clone()))), &no_check);
    assert!(matches!(folded, Outcome::Done(_)), "{folded:?}");
    let fold_version = folded.proof().unwrap()["version"].as_str().unwrap().to_string();
    (r, live_dir, fold_version, c1, c2)
}

/// 2026-12-07 (column 153's hand-in, `blocks-mismatch`): one round, two ids, because
/// the live package was packed at the round's commit before the author merged the
/// main branch into it again, and the fold recorded the later merge commit. `fold
/// --package` records the live id as the same round, writing no file, when only
/// merges follow the packed commit and the block's own change is the same once the
/// merges' noise (scene-precedence lists, comments) is set aside. An edit after the
/// pack, or a merge whose resolution changed the block's code, is still refused.
#[test]
fn a_round_packed_before_it_was_merged_again_records_the_live_id() {
    if !git_ok() {
        return;
    }
    let same = scenes(&["x", "other", "pebbles"], "the others win over it", true);
    let (r, live_dir, fold_version, c1, c2) = merged_again_repo("merged-again", &|_| {}, &same);
    let live = verify(&live_dir).unwrap();
    let live_version = live.hash12();
    assert_ne!(live_version, fold_version, "one round, two ids (the bug's shape)");
    assert_eq!(live.manifest["version"]["commit"].as_str(), Some(c1.as_str()));
    let cat: Value = serde_json::from_slice(&git_show(&r, "main", "catalog/procedural/commons.json").unwrap().unwrap()).unwrap();
    assert_eq!(cat["local"]["rocks-pebbles@photoreal"]["round_commit"].as_str(), Some(c2.as_str()));
    // --explain says so, read only.
    let old = git_s(&r, &["rev-parse", "main"]).unwrap();
    let (e, _) = fold_package(&PackageOpts { explain: true, ..package_opts(&r, &live_dir) }, &|_: &Path| panic!("--explain runs no check"));
    let p = e.proof().unwrap();
    assert_eq!(
        (p["adoptable"].as_bool(), p["same_round"]["round_commit"].as_str(), p["same_round"]["packed_at"].as_str(), p["same_round"]["merges"].as_u64(), p["same_round"]["was"]["version"].as_str()),
        (Some(true), Some(c2.as_str()), Some(c1.as_str()), Some(1), Some(fold_version.as_str())),
        "{p}"
    );
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), old);
    // The plain adopt: the record only, one commit.
    let (done, text) = fold_package(&package_opts(&r, &live_dir), &no_check);
    assert!(matches!(done, Outcome::Done(_)), "{done:?}");
    let p = done.proof().unwrap();
    assert_eq!((p["same_round"].as_bool(), p["version"].as_str(), p["written"].as_u64(), p["packed_at"].as_str()), (Some(true), Some(live_version.as_str()), Some(0), Some(c1.as_str())), "{p}");
    assert!(text.contains("same round"), "{text}");
    let new = git_s(&r, &["rev-parse", "main"]).unwrap();
    assert_eq!(git_s(&r, &["diff", "--name-only", &old, &new]).unwrap(), "DECISIONS.md\ncatalog/procedural/commons.json", "no code file changes");
    let cat: Value = serde_json::from_slice(&git_show(&r, "main", "catalog/procedural/commons.json").unwrap().unwrap()).unwrap();
    let e = &cat["local"]["rocks-pebbles@photoreal"];
    assert_eq!((e["version"].as_str(), e["round_commit"].as_str(), e["repacked"]["from"]["version"].as_str()), (Some(live_version.as_str()), Some(c2.as_str()), Some(fold_version.as_str())));
    let log = String::from_utf8(git_show(&r, "main", "DECISIONS.md").unwrap().unwrap()).unwrap();
    assert!(log.contains(&format!("packed at the round's earlier commit {}", &c1[..12])), "{log}");
    nothing_left(&r);
    let (twice, _) = fold_package(&package_opts(&r, &live_dir), &no_check);
    assert!(matches!(twice, Outcome::Already(_)), "{twice:?}");
    // Still refused: (a) the author edited the block's code after the pack (not only merges).
    let edited = |r: &Path| {
        commit_on(r, "col", &[("crates/evani-procedural-lib/src/pebbles.rs", "pub fn pebbles() -> u32 {\n    8\n}\n")], "round 4: more pebbles");
    };
    // (b) only merges, but the merge's resolution changed the block's own code.
    let changed = scenes(&["x", "other", "pebbles"], "the others win over it", false).replace("pub fn floor() {}", "pub fn floor() {}\n\npub fn wet() -> u32 {\n    2\n}");
    for (name, after, resolved) in [("merged-again-edited", &edited as &dyn Fn(&Path), same.as_str()), ("merged-again-changed", &|_: &Path| {}, changed.as_str())] {
        let (r2, live2, _, _, _) = merged_again_repo(name, after, resolved);
        let (e, _) = fold_package(&PackageOpts { explain: true, ..package_opts(&r2, &live2) }, &no_check);
        assert!(e.proof().unwrap()["same_round"].is_null(), "{name}: {e:?}");
        let before = git_s(&r2, &["rev-parse", "main"]).unwrap();
        let (o, _) = fold_package(&package_opts(&r2, &live2), &no_check);
        assert!(matches!(&o, Outcome::Refused { code: "conflict", .. }), "{name}: {o:?}");
        assert_eq!(git_s(&r2, &["rev-parse", "main"]).unwrap(), before, "{name}");
        nothing_left(&r2);
        let _ = std::fs::remove_dir_all(r2);
    }
    let _ = std::fs::remove_dir_all(r);
}

/// 2026-12-07 (eight Gothic items flagged "built from an older version"): Evani.App may
/// read a re-recorded block's old id and new id as one block only on the engine's proof
/// that the code is the same. `fold --package` stores both code hashes in the record it
/// writes, and `commons recorded-from` re-computes them from the packages (the old id's
/// from the round commit when its package is gone), says whether they match, and checks
/// the stored ones. Code that differs never matches.
#[test]
fn recorded_from_proves_the_same_code_and_refuses_different_code() {
    use crate::commons_recorded::{recorded_from, CODE_NORM, FORMAT};
    if !git_ok() {
        return;
    }
    let same = scenes(&["x", "other", "pebbles"], "the others win over it", true);
    let (r, live_dir, fold_version, _c1, c2) = merged_again_repo("recorded-from", &|_| {}, &same);
    let live_version = verify(&live_dir).unwrap().hash12();
    let (done, _) = fold_package(&package_opts(&r, &live_dir), &no_check);
    let p = done.proof().unwrap_or_else(|| panic!("{done:?}")).clone();
    let new_hash = p["code"]["new"].as_str().unwrap().to_string();
    assert_eq!((p["code"]["match"].as_bool(), p["code"]["last"].as_str(), p["code"]["norm"].as_str()), (Some(true), Some(new_hash.as_str()), Some(CODE_NORM)), "{p}");
    // The record stores both hashes and the normalisation.
    let cat_path = "catalog/procedural/commons.json";
    let cat: Value = serde_json::from_slice(&git_show(&r, "main", cat_path).unwrap().unwrap()).unwrap();
    let rp = &cat["local"]["rocks-pebbles@photoreal"]["repacked"];
    assert_eq!(
        (rp["code_hash"].as_str(), rp["from"]["code_hash"].as_str(), rp["last"]["code_hash"].as_str(), rp["code_norm"].as_str(), rp["from"]["version"].as_str()),
        (Some(new_hash.as_str()), Some(new_hash.as_str()), Some(new_hash.as_str()), Some(CODE_NORM), Some(fold_version.as_str())),
        "{rp}"
    );
    // The command, read only: re-computed from the live package and the round commit; the JSON contract.
    let dirs = vec![live_dir.parent().unwrap().to_path_buf()];
    let head = git_s(&r, &["rev-parse", "main"]).unwrap();
    std::fs::write(r.join(cat_path), format!("{}\n", serde_json::to_string_pretty(&cat).unwrap())).unwrap();
    let o = recorded_from(&r, &dirs, None);
    let a = o.proof().unwrap_or_else(|| panic!("{o:?}")).clone();
    let keys = |v: &Value| v.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    assert_eq!(keys(&a), ["all_match", "blocks", "code_norm", "format"]);
    assert_eq!((a["format"].as_str(), a["code_norm"].as_str(), a["all_match"].as_bool(), a["blocks"].as_array().unwrap().len()), (Some(FORMAT), Some(CODE_NORM), Some(true), 1), "{a}");
    let row = &a["blocks"][0];
    assert_eq!(keys(row), ["at", "block", "last", "match", "new", "old", "problems", "round", "round_commit", "stored", "stored_agrees"]);
    assert_eq!(keys(&row["old"]), ["code_hash", "content_hash", "from", "package", "version"]);
    assert_eq!(keys(&row["new"]), ["code_hash", "content_hash", "package", "version"]);
    assert_eq!(keys(&row["stored"]), ["last", "new", "old"]);
    assert_eq!(
        (row["block"].as_str(), row["old"]["version"].as_str(), row["new"]["version"].as_str(), row["round_commit"].as_str()),
        (Some("rocks-pebbles@photoreal"), Some(fold_version.as_str()), Some(live_version.as_str()), Some(c2.as_str()))
    );
    assert_eq!(
        (row["old"]["from"].as_str(), row["old"]["code_hash"].as_str(), row["new"]["code_hash"].as_str(), row["match"].as_bool(), row["stored_agrees"].as_bool(), row["last"].is_null()),
        (Some("round_commit"), Some(new_hash.as_str()), Some(new_hash.as_str()), Some(true), Some(true), true),
        "{row}"
    );
    assert_eq!(row["problems"], json!([]));
    // --block names one block (its own key), and a block never recorded again is refused.
    assert_eq!(recorded_from(&r, &dirs, Some("rocks-pebbles@photoreal")).proof().unwrap()["blocks"].as_array().unwrap().len(), 1);
    assert!(matches!(recorded_from(&r, &dirs, Some("rocks-boulders@photoreal")), Outcome::Refused { code: "bad-arguments", .. }));
    // Without the new id's package there is no proof: no match, and it says why.
    let gone = recorded_from(&r, &[r.join("nowhere")], None);
    let row = &gone.proof().unwrap()["blocks"][0];
    assert_eq!((row["match"].as_bool(), row["new"]["code_hash"].is_null()), (Some(false), true), "{row}");
    assert!(row["problems"][0].as_str().unwrap().contains("is not in"), "{row}");
    // A stored hash is checked against the re-computed one, never trusted.
    let mut forged = cat.clone();
    forged["local"]["rocks-pebbles@photoreal"]["repacked"]["code_hash"] = json!(format!("sha256:{}", "0".repeat(64)));
    std::fs::write(r.join(cat_path), format!("{}\n", serde_json::to_string_pretty(&forged).unwrap())).unwrap();
    let row = recorded_from(&r, &dirs, None).proof().unwrap()["blocks"][0].clone();
    assert_eq!((row["match"].as_bool(), row["stored_agrees"].as_bool()), (Some(true), Some(false)), "{row}");
    // Different code never matches: the old id's own package, made from other code.
    let odd = repo("recorded-from-odd", &|d| put(d, "crates/evani-procedural-lib/src/pebbles.rs", "pub fn pebbles() -> u32 {\n    9\n}\n"));
    let other = verify(&export(&opts(&odd, &odd.join("out"))).unwrap().dir).unwrap();
    let mut differs = cat.clone();
    differs["local"]["rocks-pebbles@photoreal"]["repacked"]["from"] = json!({ "version": other.hash12(), "content_hash": other.content_hash });
    std::fs::write(r.join(cat_path), format!("{}\n", serde_json::to_string_pretty(&differs).unwrap())).unwrap();
    let a = recorded_from(&r, &[odd.join("out"), dirs[0].clone()], None).proof().unwrap().clone();
    let row = &a["blocks"][0];
    assert_eq!((row["old"]["from"].as_str(), row["match"].as_bool(), a["all_match"].as_bool()), (Some("package"), Some(false), Some(false)), "{row}");
    assert_ne!(row["old"]["code_hash"], row["new"]["code_hash"]);
    // Read only: no commit, and the record file back as it was.
    assert_eq!(git_s(&r, &["rev-parse", "main"]).unwrap(), head);
    run(&r, &["checkout", "-q", "--", cat_path]);
    for d in [odd, r] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// The code hash weighs code the way the fold does: the merges' noise is the same
/// hash, a changed line is another.
#[test]
fn code_hash_follows_the_folds_normalisation() {
    use crate::commons_recorded::code_hash;
    let ch = |p: &str, a: &str, b: &str| (p.to_string(), Some(a.as_bytes().to_vec()), Some(b.as_bytes().to_vec()));
    let a = code_hash(&[ch("lib.rs", "pub mod a;\n", "pub mod a;\n// the bed\npub mod bed;\n"), ("bed.rs".into(), None, Some(b"pub fn bed() -> u32 { 1 }\n".to_vec()))]);
    let b = code_hash(&[ch("lib.rs", "pub mod a;\n", "pub mod bed;\n  pub mod a;\n"), ("bed.rs".into(), None, Some(b"// evani-block: bed\npub fn bed() -> u32 {   1 }\n".to_vec()))]);
    let c = code_hash(&[ch("lib.rs", "pub mod a;\n", "pub mod a;\npub mod bed;\n"), ("bed.rs".into(), None, Some(b"pub fn bed() -> u32 { 2 }\n".to_vec()))]);
    assert_eq!(a, b);
    assert_ne!(a, c);
    assert!(a.starts_with("sha256:") && a.len() == 71, "{a}");
}

/// What the merges' noise is, and what it is not.
#[test]
fn same_code_lines_sets_aside_only_the_merges_noise() {
    use crate::commons_fold::same_code_lines as lines;
    let ch = |p: &'static str, a: &str, b: &str| (p, Some(a.as_bytes().to_vec()), Some(b.as_bytes().to_vec()));
    let list = |fs: &str| format!("#[cfg(all(feature = \"pebbles\", not(any({fs}))))]\npebbles::build(kit)?;\n");
    // A scene-precedence list that names other blocks too, and a reworded comment: the same change.
    let pack = [ch("k/src/lib.rs", &format!("// the other two win\n{}", list("feature = \"a\"")), &format!("// the other two win\n{}", list("feature = \"a\", feature = \"bed\"")))];
    let round = [ch("k/src/lib.rs", &format!("// the others win\n{}", list("feature = \"a\", feature = \"b\"")), &format!("// the others win now\n{}", list("feature = \"a\", feature = \"b\", feature = \"bed\"")))];
    assert_eq!(lines(&pack), lines(&round));
    // A registration line in another place (and `#![cfg]` in the block's own file header): the same change.
    let a = [ch("lib.rs", "pub mod a;\n", "pub mod a;\n#[cfg(feature = \"bed\")]\npub mod bed;\n"), ("bed.rs", None, Some(b"pub fn bed() {}\n".to_vec()))];
    let b = [ch("lib.rs", "pub mod a;\n", "pub mod bed;\npub mod a;\n"), ("bed.rs", None, Some(b"#![cfg(feature = \"bed\")]\n// evani-block: bed\npub fn bed() {}\n".to_vec()))];
    assert_eq!(lines(&a), lines(&b));
    // Real code is never noise: a number, a feature list that is not only features, an extra line.
    let c = [ch("bed.rs", "", "pub fn bed() -> u32 { 1 }\n")];
    let d = [ch("bed.rs", "", "pub fn bed() -> u32 { 2 }\n")];
    assert_ne!(lines(&c), lines(&d));
    let e = [ch("lib.rs", "", "#[cfg(any(feature = \"a\", test))]\n")];
    let f = [ch("lib.rs", "", "#[cfg(any(feature = \"a\"))]\n")];
    assert_ne!(lines(&e), lines(&f));
    assert_ne!(lines(&c), lines(&[ch("bed.rs", "", "pub fn bed() -> u32 { 1 }\npub fn more() {}\n")]));
}

/// A copy of a package whose manifest names `commit` as its round commit, sealed
/// again with its new content hash (verify passes it): a package claiming a round
/// it was not made from.
fn forge_round_commit(dir: &Path, commit: &str) -> PathBuf {
    let to = dir.with_file_name(format!("{}-forged", dir.file_name().unwrap().to_string_lossy()));
    let _ = std::fs::remove_dir_all(&to);
    for f in list_files(dir).unwrap() {
        let target = to.join(&f);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::copy(dir.join(&f), &target).unwrap();
    }
    let mut m: Value = serde_json::from_str(&std::fs::read_to_string(to.join("commons.json")).unwrap()).unwrap();
    m["version"]["commit"] = json!(commit);
    m["content_hash"] = json!("");
    std::fs::write(to.join("commons.json"), serde_json::to_string_pretty(&m).unwrap()).unwrap();
    let h = content_hash(&to).unwrap();
    m["content_hash"] = json!(h);
    std::fs::write(to.join("commons.json"), serde_json::to_string_pretty(&m).unwrap()).unwrap();
    to
}

// ---------- Close-up match before hand-in (2026-12-03; commons_closeup.rs) ----------

/// Writes a round's close-up evidence and its three crop pictures beside the
/// bundle, as Evani.App keeps them, and names it in the bundle.
fn closeup_beside(bundle: &Path, edit: &dyn Fn(&mut Value)) {
    let d = bundle.parent().unwrap();
    let mut b: Value = serde_json::from_str(&std::fs::read_to_string(bundle).unwrap()).unwrap();
    let mut crops = Vec::new();
    for (i, covers) in ["material", "material", "detail"].iter().enumerate() {
        let pic = png(200 + i as u32, 96);
        let name = format!("round4-crop{}.png", i + 1);
        std::fs::write(d.join(&name), &pic).unwrap();
        crops.push(json!({ "region": format!("region {}", i + 1), "covers": covers, "reference_box": [10, 10, 60, 40], "render_box": [20, 20, 90, 60], "file": name, "sha256": sha_hex(&pic), "verdict": "match" }));
    }
    let mut ev = json!({
        "format": "evani-closeup/1", "round": 4, "picture": "round4.png", "picture_sha256": b["build"]["picture_sha256"], "reference_sha256": "c".repeat(64),
        "crops": crops, "changes": ["Raised the pebbles' wet rims and matched their grain to crop 3"], "reused": ["Kept rc_stone variant 9: its grain matches crop 1"], "outcome": "matched",
    });
    edit(&mut ev);
    std::fs::write(d.join("closeup.json"), serde_json::to_string_pretty(&ev).unwrap()).unwrap();
    b["paths"]["closeup"] = json!("closeup.json");
    std::fs::write(bundle, serde_json::to_string_pretty(&b).unwrap()).unwrap();
}

#[test]
fn a_new_round_without_closeup_evidence_goes_back_and_old_rounds_pack_as_before() {
    if !git_ok() {
        return;
    }
    let r = repo("pack-closeup", &|_| {});
    // A round handed in before the rule (no flag, no evidence: the queued Gothic hand-ins): packs as it always did.
    let old = pack_to(&r, &bundle_at(&r, &|_| {}), "out", true);
    let old_hash = old.proof().unwrap_or_else(|| panic!("{old:?}"))["content_hash"].clone();
    assert!(old.proof().unwrap()["closeup"].is_null());
    // A new round (Evani.App marks it) handed in without evidence: refused, final, back to its author. Preflight too.
    for review in [true, false] {
        let b = bundle_at(&r, &|v| {
            v["closeup_required"] = json!(true);
            if !review {
                v["review"] = Value::Null;
            }
        });
        let o = pack_to(&r, &b, "out", true);
        assert!(matches!(&o, Outcome::Refused { code: "no-closeup", is_final: true, .. }), "{o:?}");
        assert!(o.words().unwrap().contains("goes back to its author"), "{o:?}");
    }
    // `--require-closeup` asks the same of a bundle that doesn't say so.
    let b = bundle_at(&r, &|_| {});
    let o = crate::commons_pack::run(&r, &["--round".into(), b.to_string_lossy().into_owned(), "--dry-run".into(), "--require-closeup".into(), "--out".into(), r.join("out").to_string_lossy().into_owned()]).0;
    assert_eq!(o.code(), Some("no-closeup"), "{o:?}");
    // With its evidence: packs, the proof names it, and the package is byte for byte the one without it.
    let b = bundle_at(&r, &|v| v["closeup_required"] = json!(true));
    closeup_beside(&b, &|_| {});
    let ok = pack_to(&r, &b, "out", true);
    let p = ok.proof().unwrap_or_else(|| panic!("{ok:?}")).clone();
    assert_eq!((p["closeup"]["outcome"].as_str(), p["closeup"]["crops"].as_u64()), (Some("matched"), Some(3)));
    assert_eq!(p["content_hash"], old_hash, "the evidence never changes the package");
    // A best-effort hand-in that names what still differs and why it stopped: accepted.
    let b = bundle_at(&r, &|v| v["closeup_required"] = json!(true));
    closeup_beside(&b, &|e| {
        e["crops"][2]["verdict"] = json!("differs");
        e["outcome"] = json!("best-effort");
        e["remaining_differences"] = json!(["Crop 3: the chipped rims are still rounder than the reference's"]);
        e["stopped_because"] = json!("round 6 of 6 and the 100,000 triangle budget");
    });
    let be = pack_to(&r, &b, "out", true);
    assert_eq!(be.proof().unwrap_or_else(|| panic!("{be:?}"))["closeup"]["outcome"], "best-effort");
    // Refused evidence: matched with a crop that differs; crops cut from another picture; a crop file changed; too few crops.
    type Edit<'a> = &'a dyn Fn(&mut Value);
    let cases: [(&str, Edit); 3] = [
        ("still differs", &|e| e["crops"][0]["verdict"] = json!("differs")),
        ("another picture", &|e| e["picture_sha256"] = json!("d".repeat(64))),
        ("2 crop(s)", &|e| {
            e["crops"].as_array_mut().unwrap().truncate(2);
        }),
    ];
    for (why, edit) in cases {
        let b = bundle_at(&r, &|v| v["closeup_required"] = json!(true));
        closeup_beside(&b, edit);
        let o = pack_to(&r, &b, "out", true);
        assert!(o.code() == Some("no-closeup") && o.words().unwrap().contains(why), "{why}: {o:?}");
    }
    let b = bundle_at(&r, &|v| v["closeup_required"] = json!(true));
    closeup_beside(&b, &|_| {});
    std::fs::write(b.with_file_name("round4-crop2.png"), png(8, 8)).unwrap();
    let o = pack_to(&r, &b, "out", true);
    assert!(o.code() == Some("no-closeup") && o.words().unwrap().contains("crop 2 file"), "{o:?}");
    // Evidence present on an old round is still checked.
    let b = bundle_at(&r, &|_| {});
    closeup_beside(&b, &|e| e["changes"] = json!([]));
    assert_eq!(pack_to(&r, &b, "out", true).code(), Some("no-closeup"));
    let _ = std::fs::remove_dir_all(&r);
}

/// The author's close-up tool (tools/studio/closeup-crops.mjs): crops cut from
/// real pictures, the evidence written and checked, a hand-in with no evidence
/// sent back, and the author's brief carrying the rule. Skipped without Node.
#[test]
fn the_closeup_tool_cuts_writes_and_refuses() {
    let root = crate::workspace_root();
    let Ok(out) = Command::new("node").arg("--test").arg(root.join("tools/studio/closeup-crops.test.mjs")).current_dir(&root).output() else {
        eprintln!("node not found: the close-up tool tests were skipped");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "node --test failed:\n{text}\n{}", String::from_utf8_lossy(&out.stderr));
    assert!(text.contains("fail 0"), "{text}");
}
