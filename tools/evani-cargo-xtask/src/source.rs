//! `cargo xtask` in an Evani.Dev checkout (the `.cargo/config.toml` alias runs
//! this launcher with [`MARK`]): build `evani-xtask`, copy it to a file of its
//! own under `<target>/xtask-run/`, run that copy, pass its exit code back.
//!
//! Why (2026-12-03): on Windows a running program's file can't be replaced.
//! The alias used to `cargo run` evani-xtask itself, so while one long command
//! (a fold, a pack) ran, the next `cargo xtask` after an xtask source change
//! failed with exit 101 "failed to remove file `target\debug\evani-xtask.exe`
//! ... Access is denied (os error 5)". Now no command runs from the file Cargo
//! writes: every command keeps the copy it started with, and a rebuild always
//! finds `target\debug\evani-xtask.exe` free. This launcher frees its own file
//! the same way as soon as it starts ([`free`]), so rebuilding it is safe too.
//!
//! No waiting on other builds (2026-12-03): Cargo locks a build folder for as
//! long as it builds, and `--quiet` hid "Blocking waiting for file lock", so a
//! `cargo xtask commons status` sat for minutes behind a fold's build. The
//! alias builds this launcher in a build folder of its own
//! (`build.build-dir = {workspace-root}/target/xtask-launch`), and in a main
//! checkout evani-xtask is built in `<target>/xtask` ([`own_target`]).

use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// First argument the checkout's alias passes (`run --quiet --package
/// evani-cargo-xtask -- --evani-from-source`): build xtask from source and run
/// a copy. Cargo's own `cargo xtask` (an engine pack) never passes it.
pub const MARK: &str = "--evani-from-source";

/// The build tool didn't build, or its copy couldn't start (the reason is on
/// stderr). Not 101: that is Cargo's and a Rust panic's code.
pub const EXIT_CANT_RUN: i32 = 70;
/// Another running program holds `evani-xtask.exe` and it couldn't be moved
/// aside: try again shortly.
pub const EXIT_BUSY: i32 = 75;

/// The folder the copies run from: `<target>/xtask-run/` beside the profile folder.
pub fn run_dir(profile_dir: &Path) -> PathBuf {
    profile_dir
        .parent()
        .unwrap_or(profile_dir)
        .join("xtask-run")
}

/// Set to `1` or `0`: build evani-xtask in a target folder of its own
/// (`<target>/xtask`), or in the shared one. Unset: its own in a main checkout,
/// the shared one in a linked git worktree ([`own_target`]).
pub const OWN_TARGET_VAR: &str = "EVANI_XTASK_OWN_TARGET";

/// Whether to build evani-xtask in its own target folder. Why (2026-12-03):
/// Cargo locks a whole build folder while it builds, so in the main checkout
/// (where Evani.App, folds and merges all build into one `target`) every
/// `cargo xtask` waited, silently (`--quiet`), for whatever build held the
/// lock: minutes behind a fold's build. Its own folder is locked only by other
/// `cargo xtask` launches, for the seconds a warm no-op build takes. A linked
/// worktree (its `.git` is a file) is one job's: there the shared folder,
/// whose dependencies its other builds share, saves building them twice.
/// `env` is [`OWN_TARGET_VAR`]'s value; `root` the checkout.
pub fn own_target(env: Option<&str>, root: Option<&Path>) -> bool {
    match env.map(str::trim) {
        Some("1") => true,
        Some("0") => false,
        _ => root.is_some_and(|r| r.join(".git").is_dir()),
    }
}

/// Copies and moved-aside files older than this, not in use, are deleted.
const SWEEP_AFTER: Duration = Duration::from_secs(10 * 60);

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
}

/// A file name no other launcher picks: `<stem>-<unix ms>-<pid>-<n>.exe`.
pub fn unique_name(stem: &str) -> String {
    static N: AtomicU32 = AtomicU32::new(0);
    format!(
        "{stem}-{}-{}-{}{}",
        now_ms(),
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed),
        std::env::consts::EXE_SUFFIX
    )
}

/// When a [`unique_name`] was made (unix ms), or `None` for another file.
pub fn made_at(name: &str) -> Option<u128> {
    let base = name
        .strip_suffix(std::env::consts::EXE_SUFFIX)
        .unwrap_or(name);
    let base = base.strip_suffix(".tmp").unwrap_or(base);
    let mut parts = base.rsplitn(4, '-');
    let (_n, _pid, ms, stem) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    if !(stem == "evani-xtask" || stem == "cargo-xtask") {
        return None;
    }
    ms.parse().ok()
}

/// Delete old copies nobody runs any more (a copy in use refuses to go).
pub fn sweep(dir: &Path, now: u128) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if made_at(&name).is_some_and(|t| now.saturating_sub(t) > SWEEP_AFTER.as_millis()) {
            let _ = fs::remove_file(e.path());
        }
    }
}

/// Is `p` held by a running program (Windows refuses to open it for writing)?
pub fn in_use(p: &Path) -> bool {
    p.is_file() && OpenOptions::new().write(true).open(p).is_err()
}

/// The names Cargo gives one built program: `<profile>/<bin>.exe` and its
/// hard-linked twin `<profile>/deps/<bin with _>.exe` (same size and time).
pub fn cargo_names(exe: &Path) -> Vec<PathBuf> {
    let mut v = vec![exe.to_path_buf()];
    let (Some(dir), Some(name)) = (exe.parent(), exe.file_name()) else {
        return v;
    };
    let twin = dir
        .join("deps")
        .join(name.to_string_lossy().replace('-', "_"));
    let same = |a: &Path, b: &Path| match (fs::metadata(a), fs::metadata(b)) {
        (Ok(x), Ok(y)) => x.len() == y.len() && x.modified().ok() == y.modified().ok(),
        _ => false,
    };
    if same(exe, &twin) {
        v.push(twin);
    }
    v
}

/// Free a running program's file for Cargo: move each of its names aside into
/// `aside` (Windows allows renaming a running program, not replacing it) and
/// put an identical copy back (same time, so Cargo still sees it up to date).
/// A name Cargo rewrote meanwhile is left as it is. Best effort.
pub fn free(names: &[PathBuf], aside: &Path, stem: &str) {
    if fs::create_dir_all(aside).is_err() {
        return;
    }
    for name in names {
        let moved = aside.join(unique_name(stem));
        if fs::rename(name, &moved).is_err() {
            continue;
        }
        let tmp = aside.join(format!("{}.tmp", unique_name(stem)));
        if fs::copy(&moved, &tmp).is_ok() {
            // hard_link never replaces: a fresh build that landed here wins.
            let _ = fs::hard_link(&tmp, name);
        }
        let _ = fs::remove_file(&tmp);
    }
}

/// Copy the built program to a file of its own. The copy is checked against
/// the source before and after, so a build writing it meanwhile is never half-copied.
pub fn copy_for_run(exe: &Path, dir: &Path) -> std::io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let stamp = |p: &Path| fs::metadata(p).map(|m| (m.len(), m.modified().ok()));
    let mut last = None;
    for _ in 0..10 {
        let before = stamp(exe)?;
        let copy = dir.join(unique_name("evani-xtask"));
        match fs::copy(exe, &copy) {
            Ok(n) if n == before.0 && stamp(exe).ok() == Some(before) => return Ok(copy),
            Ok(_) => last = Some(std::io::Error::other("it changed while being copied")),
            Err(e) => last = Some(e),
        }
        let _ = fs::remove_file(&copy);
        std::thread::sleep(Duration::from_millis(300));
    }
    Err(last.unwrap_or_else(|| std::io::Error::other("copy failed")))
}

/// Hold `<target>/xtask-run/.launch.lock` while building and copying, so two
/// launchers never copy while the other's build writes the program.
fn launch_lock(dir: &Path) -> Option<File> {
    fs::create_dir_all(dir).ok()?;
    let f = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join(".launch.lock"))
        .ok()?;
    f.lock().ok()?;
    Some(f)
}

/// Run `exe` with `args`, standard streams shared; its exit code.
pub fn run(exe: &Path, args: &[OsString], envs: &[(&str, OsString)]) -> std::io::Result<i32> {
    let mut c = Command::new(exe);
    c.args(args);
    for (k, v) in envs {
        c.env(k, v);
    }
    let s = c.status()?;
    Ok(s.code().unwrap_or_else(|| {
        eprintln!("cargo xtask: the build tool was stopped before it finished ({s})");
        EXIT_CANT_RUN
    }))
}

/// `cargo xtask <args>` from source: the exit code to leave with.
pub fn main(args: Vec<OsString>) -> i32 {
    let Some(me) = std::env::current_exe().ok() else {
        eprintln!("cargo xtask: can't tell which folder this program is in; no command ran");
        return EXIT_CANT_RUN;
    };
    let Some(profile) = me.parent().map(Path::to_path_buf) else {
        eprintln!("cargo xtask: can't tell which folder this program is in; no command ran");
        return EXIT_CANT_RUN;
    };
    let dir = run_dir(&profile);
    // Only inside a Cargo build folder (never an engine pack's tools/bin).
    let in_target = profile.join("deps").is_dir();
    let root = std::env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .and_then(|m| m.ancestors().nth(2).map(Path::to_path_buf));
    let own_dir = (in_target
        && own_target(
            std::env::var(OWN_TARGET_VAR).ok().as_deref(),
            root.as_deref(),
        ))
    .then(|| profile.parent().unwrap_or(&profile).join("xtask"));
    let exe_name = format!("evani-xtask{}", std::env::consts::EXE_SUFFIX);
    let xtask = match &own_dir {
        Some(t) => t.join("debug").join(&exe_name),
        None => profile.join(&exe_name),
    };
    if cfg!(windows) && in_target {
        free(&cargo_names(&me), &dir, "cargo-xtask");
    }
    sweep(&dir, now_ms());

    let copy = {
        let _lock = launch_lock(&dir);
        // A command started before this launcher existed still runs from the
        // file Cargo writes: move it aside so the build can replace it.
        if cfg!(windows) && in_use(&xtask) {
            free(&cargo_names(&xtask), &dir, "evani-xtask");
        }
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let mut build = Command::new(&cargo);
        build.args(["build", "--quiet", "--package", "evani-xtask"]);
        if let Some(t) = &own_dir {
            build.arg("--target-dir").arg(t);
        }
        let built = build.status();
        match built {
            Ok(s) if s.success() => {}
            Ok(s) => {
                let code = s.code().map_or_else(|| s.to_string(), |c| c.to_string());
                if in_use(&xtask) {
                    eprintln!(
                        "cargo xtask: the build tool couldn't be rebuilt because another running program holds {} (cargo exit {code}); no command ran, try again shortly",
                        xtask.display()
                    );
                    return EXIT_BUSY;
                }
                eprintln!(
                    "cargo xtask: the build tool (evani-xtask) didn't build (cargo exit {code}, its message is above); no command ran"
                );
                return EXIT_CANT_RUN;
            }
            Err(e) => {
                eprintln!(
                    "cargo xtask: can't start cargo ({}) to build the build tool: {e}; no command ran",
                    Path::new(&cargo).display()
                );
                return EXIT_CANT_RUN;
            }
        }
        copy_for_run(&xtask, &dir)
    };

    // What `cargo run --package evani-xtask` gave the program.
    let manifest = std::env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .and_then(|m| m.parent().map(|p| p.join("xtask")));
    let mut envs: Vec<(&str, OsString)> = vec![
        ("CARGO_PKG_NAME", "evani-xtask".into()),
        ("CARGO_BIN_NAME", "evani-xtask".into()),
        ("CARGO_CRATE_NAME", "evani_xtask".into()),
    ];
    if let Some(m) = manifest {
        envs.push(("CARGO_MANIFEST_DIR", m.into_os_string()));
    }
    let (exe, own_copy) = match copy {
        Ok(c) => (c, true),
        Err(e) => {
            eprintln!(
                "cargo xtask: note: couldn't copy {} to run it ({e}); running it in place",
                xtask.display()
            );
            (xtask.clone(), false)
        }
    };
    let code = match run(&exe, &args, &envs) {
        Ok(c) => c,
        Err(e) => {
            eprintln!(
                "cargo xtask: can't start the build tool {}: {e}; no command ran",
                exe.display()
            );
            EXIT_CANT_RUN
        }
    };
    if own_copy {
        let _ = fs::remove_file(&exe);
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scratch folder under the target folder (never the system temp).
    fn scratch(name: &str) -> PathBuf {
        let d = std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("launcher-test")
            .join(format!("{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("debug").join("deps")).unwrap();
        d
    }

    /// Not a test by itself: the long-running "xtask" the tests below start
    /// (this test program, copied, run with `--ignored --exact`).
    #[test]
    #[ignore]
    fn helper_runs_a_while() {
        if let Some(ms) = std::env::var_os("EVANI_LAUNCHER_TEST_RUN_MS") {
            std::thread::sleep(Duration::from_millis(ms.to_string_lossy().parse().unwrap()));
        }
    }

    fn helper_args() -> Vec<OsString> {
        [
            "--ignored",
            "--exact",
            "source::tests::helper_runs_a_while",
            "--quiet",
        ]
        .iter()
        .map(OsString::from)
        .collect()
    }

    /// Start `exe` as the long-running helper; wait until it has surely started.
    fn start_helper(exe: &Path) -> std::process::Child {
        let c = Command::new(exe)
            .args(helper_args())
            .env("EVANI_LAUNCHER_TEST_RUN_MS", "4000")
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        std::thread::sleep(Duration::from_millis(700));
        c
    }

    /// What Cargo does to the program it rebuilds: delete the old file, write the new one.
    fn rebuild(exe: &Path) -> std::io::Result<()> {
        fs::remove_file(exe)?;
        fs::write(exe, b"new build")
    }

    #[test]
    fn names_and_sweep() {
        let n = unique_name("evani-xtask");
        assert!(made_at(&n).is_some(), "{n}");
        assert!(made_at(&format!("{}.tmp", unique_name("cargo-xtask"))).is_some());
        assert_eq!(made_at("evani-xtask.exe"), None);
        assert_eq!(made_at("other-1-2-3.exe"), None);
        assert_eq!(
            run_dir(Path::new("t/debug")),
            Path::new("t").join("xtask-run")
        );

        let d = scratch("sweep");
        let old = d.join(format!(
            "evani-xtask-1000-1-0{}",
            std::env::consts::EXE_SUFFIX
        ));
        let new = d.join(unique_name("evani-xtask"));
        let keep = d.join("notes.txt");
        for f in [&old, &new, &keep] {
            fs::write(f, b"x").unwrap();
        }
        sweep(&d, now_ms());
        assert!(!old.exists() && new.exists() && keep.exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_main_checkout_builds_the_tool_in_its_own_target_folder() {
        let d = scratch("own-target");
        let main = d.join("main");
        let wt = d.join("worktree");
        fs::create_dir_all(main.join(".git")).unwrap();
        fs::create_dir_all(&wt).unwrap();
        fs::write(wt.join(".git"), b"gitdir: elsewhere\n").unwrap();
        assert!(
            own_target(None, Some(&main)),
            "a main checkout: its own folder"
        );
        assert!(
            !own_target(None, Some(&wt)),
            "a linked worktree: the shared folder"
        );
        assert!(
            !own_target(None, None),
            "no checkout known: the shared folder"
        );
        assert!(own_target(Some("1"), Some(&wt)) && own_target(Some(" 1 "), None));
        assert!(!own_target(Some("0"), Some(&main)));
        assert!(
            own_target(Some("yes?"), Some(&main)),
            "anything else: the default"
        );
        let _ = fs::remove_dir_all(&d);
    }

    /// The alias builds this launcher in a build folder of its own, so a
    /// `cargo xtask` never waits on another build's lock of the shared folder.
    #[test]
    fn the_alias_builds_the_launcher_in_its_own_build_folder() {
        let cfg = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.cargo/config.toml");
        let Ok(text) = fs::read_to_string(&cfg) else {
            return;
        };
        // An engine pack's config has no alias (engine_pack.rs drops it).
        let Some(alias) = text.lines().find(|l| l.trim_start().starts_with("xtask =")) else {
            return;
        };
        assert!(
            alias.contains("build.build-dir='{workspace-root}/target/xtask-launch'")
                && alias.contains(MARK),
            "{alias}"
        );
    }

    #[test]
    fn the_twin_counts_only_when_it_is_the_same_build() {
        let d = scratch("twin");
        let exe = d
            .join("debug")
            .join(format!("evani-xtask{}", std::env::consts::EXE_SUFFIX));
        let twin = d
            .join("debug")
            .join("deps")
            .join(format!("evani_xtask{}", std::env::consts::EXE_SUFFIX));
        fs::write(&exe, b"build").unwrap();
        fs::hard_link(&exe, &twin).unwrap();
        assert_eq!(cargo_names(&exe), vec![exe.clone(), twin.clone()]);
        fs::remove_file(&twin).unwrap();
        fs::write(&twin, b"other build!").unwrap();
        assert_eq!(cargo_names(&exe), vec![exe.clone()]);
        let _ = fs::remove_dir_all(&d);
    }

    /// The 2026-12-02 failure and its fix, on the real file system: while a
    /// command runs, the program file Cargo rebuilds must stay replaceable.
    #[test]
    fn a_rebuild_succeeds_while_a_command_runs() {
        let d = scratch("rebuild");
        let exe = d
            .join("debug")
            .join(format!("evani-xtask{}", std::env::consts::EXE_SUFFIX));
        fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();

        // Before: running the built file itself (what `cargo run` did).
        if cfg!(windows) {
            let mut c = start_helper(&exe);
            assert!(in_use(&exe), "a running program's file reads as in use");
            let e = rebuild(&exe).expect_err("Windows refuses to replace a running program");
            assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied, "{e}");
            assert!(c.wait().unwrap().success());
        }

        // After: the launcher runs a copy; the built file stays free, and the
        // running command keeps its own copy until it ends.
        let copy = copy_for_run(&exe, &run_dir(&d.join("debug"))).unwrap();
        let mut c = start_helper(&copy);
        assert!(!in_use(&exe));
        rebuild(&exe).unwrap();
        assert!(c.wait().unwrap().success());
        let _ = fs::remove_dir_all(&d);
    }

    /// A command started the old way (from the built file) is moved aside, so
    /// the rebuild still works, and the moved-aside name is put back identical.
    #[test]
    #[cfg(windows)]
    fn a_program_running_from_the_built_file_is_moved_aside() {
        let d = scratch("aside");
        let exe = d
            .join("debug")
            .join(format!("evani-xtask{}", std::env::consts::EXE_SUFFIX));
        let twin = d
            .join("debug")
            .join("deps")
            .join(format!("evani_xtask{}", std::env::consts::EXE_SUFFIX));
        fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
        fs::hard_link(&exe, &twin).unwrap();
        let before = (
            fs::metadata(&exe).unwrap().len(),
            fs::metadata(&exe).unwrap().modified().unwrap(),
        );
        let mut c = start_helper(&exe);
        free(
            &cargo_names(&exe),
            &run_dir(&d.join("debug")),
            "evani-xtask",
        );
        for n in [&exe, &twin] {
            let m = fs::metadata(n).unwrap();
            assert_eq!(
                (m.len(), m.modified().unwrap()),
                before,
                "{} is put back unchanged",
                n.display()
            );
            assert!(!in_use(n), "{} is free", n.display());
        }
        rebuild(&exe).unwrap();
        rebuild(&twin).unwrap();
        assert!(c.wait().unwrap().success());
        let _ = fs::remove_dir_all(&d);
    }

    /// The launcher passes arguments through and gives back the exact exit code.
    #[test]
    fn exit_codes_pass_through() {
        let me = std::env::current_exe().unwrap();
        let ok = run(
            &me,
            &helper_args(),
            &[("EVANI_LAUNCHER_TEST_RUN_MS", "1".into())],
        )
        .unwrap();
        assert_eq!(ok, 0);
        let bad: Vec<OsString> = ["--exact", "no::such::test", "--definitely-not-a-flag"]
            .iter()
            .map(OsString::from)
            .collect();
        assert_ne!(run(&me, &bad, &[]).unwrap(), 0);
    }
}
