//! `commons fold --package <dir> --explain --trial`: the slower proof of what
//! taking a live version over this project's copy would break
//! (docs/EVANI_COMMONS.md "Keep local when live can't be taken").
//!
//! It makes a throwaway worktree of the aimed checkout's main branch at its tip
//! (under `<checkout>/.evani/tmp/commons-trial/`, never the checkout itself),
//! writes the version over it exactly as `--over-local` would (the importer,
//! `over_local`), runs the quick check there (the static checks, then build,
//! clippy and tests of the touched crates and their dependents), adds what
//! failed to `over_local.breaks` as kind "build", and removes the worktree,
//! on failure too. Progress goes to its own output (stderr) while it runs; the
//! answer stays the last line of stdout.

use crate::commons_breaks::Break;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

/// What a trial's check answers: its exit code (0: clean), the lines that say
/// what failed, and the command it ran.
pub struct Ran {
    pub code: i32,
    pub failures: Vec<String>,
    pub command: String,
}

/// The trial's check on a worktree, with the target folder to use.
pub type Runner<'r> = dyn Fn(&Path, &Path) -> Ran + 'r;

/// One trial: the package, the cargo target folder, the check.
pub struct Trial<'a> {
    pub package: &'a Path,
    pub target: Option<PathBuf>,
    pub runner: &'a Runner<'a>,
}

static N: AtomicU32 = AtomicU32::new(0);
/// At most this many failure lines become breaks.
const MAX_FAILURES: usize = 20;

fn say(line: &str) {
    eprintln!("commons trial: {line}");
}

fn git(dir: &Path, args: &[&str]) -> (bool, String) {
    match Command::new("git").arg("-C").arg(dir).args(args).output() {
        Ok(o) => (o.status.success(), format!("{}{}", String::from_utf8_lossy(&o.stdout).trim(), String::from_utf8_lossy(&o.stderr).trim())),
        Err(e) => (false, e.to_string()),
    }
}

/// Does a line of the check's output say what failed?
pub fn failure_line(l: &str) -> bool {
    let t = l.trim_start();
    t.starts_with("ERROR")
        || t.starts_with("error[")
        || t.starts_with("error:")
        || t.contains("test result: FAILED")
        || t.contains("panicked at")
        || (t.starts_with("---- ") && t.ends_with(" ----"))
        || t.starts_with("quick: FAILED")
}

/// The real check: this program's own `check --quick`, run on the trial
/// worktree (`EVANI_ENGINE_ROOT`), every line echoed to stderr as it comes.
pub fn quick_check(wt: &Path, target: &Path) -> Ran {
    let command = "cargo xtask check --quick".to_string();
    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(e) => return Ran { code: -1, failures: vec![format!("this program can't find itself to run the check: {e}")], command },
    };
    let child = Command::new(exe)
        .args(["check", "--quick"])
        .current_dir(wt)
        .env(crate::engine_pack::ENGINE_ROOT_VAR, wt)
        .env("CARGO_TARGET_DIR", target)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => return Ran { code: -1, failures: vec![format!("the check could not start: {e}")], command },
    };
    let pump = |r: Box<dyn std::io::Read + Send>| {
        std::thread::spawn(move || {
            let mut bad = vec![];
            for l in BufReader::new(r).lines().map_while(Result::ok) {
                eprintln!("  | {l}");
                if failure_line(&l) {
                    bad.push(l.trim().to_string());
                }
            }
            bad
        })
    };
    let out = child.stdout.take().map(|s| pump(Box::new(s)));
    let err = child.stderr.take().map(|s| pump(Box::new(s)));
    let code = child.wait().ok().and_then(|s| s.code()).unwrap_or(-1);
    let mut failures = vec![];
    for h in [out, err].into_iter().flatten() {
        failures.extend(h.join().unwrap_or_default());
    }
    Ran { code, failures, command }
}

/// Run a trial: (the `over_local.trial` answer, the build breaks it found).
pub fn run(root: &Path, tip: &str, t: &Trial) -> (Value, Vec<Break>) {
    let started = Instant::now();
    let n = N.fetch_add(1, Ordering::Relaxed);
    let dir = root.join(".evani").join("tmp").join("commons-trial").join(format!("{}-{}-{n}", &tip[..12.min(tip.len())], std::process::id()));
    let target = t.target.clone().or_else(|| std::env::var_os("CARGO_TARGET_DIR").filter(|v| !v.is_empty()).map(PathBuf::from)).unwrap_or_else(|| root.join("target"));
    let at = crate::commons_fold::slash(&dir);
    let broke = |words: String| Break { kind: "build", block: None, words, files: vec![], entries: vec![], source: "trial" };
    say(&format!("making a throwaway copy of {} at {at}", &tip[..12.min(tip.len())]));
    if let Some(d) = dir.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let (ok, why) = git(root, &["worktree", "add", "--detach", "--force", &dir.to_string_lossy(), tip]);
    if !ok {
        say(&format!("could not make the throwaway copy: {why}"));
        let v = json!({ "ran": false, "passed": false, "why": format!("the throwaway copy could not be made: {why}"), "worktree": at, "removed": true });
        return (v, vec![broke(format!("The trial could not run: the throwaway copy could not be made ({why})"))]);
    }
    let res = (|| -> Result<(Ran, usize), String> {
        let io = crate::commons::ImportOpts { root: dir.clone(), dry_run: false, server_score: None, version_id: None, check: false, when: Some("2000-01-01T00:00:00Z".into()), over_local: true };
        let r = crate::commons::import(t.package, &io, &|_: &Path| 0)?;
        say(&format!("the live version written over the throwaway copy ({} file(s)); running {} there with target {} (this takes a while)", r.written.len(), "the quick check", crate::commons_fold::slash(&target)));
        Ok(((t.runner)(&dir, &target), r.written.len()))
    })();
    // Removed on every path: the trial never leaves its copy behind.
    let _ = git(root, &["worktree", "remove", "--force", &dir.to_string_lossy()]);
    if dir.exists() {
        let _ = std::fs::remove_dir_all(&dir);
    }
    let _ = git(root, &["worktree", "prune"]);
    let removed = !dir.exists();
    say(&format!("the throwaway copy {}", if removed { "removed" } else { "could NOT be removed: remove it with cargo xtask tidy" }));
    let seconds = started.elapsed().as_secs();
    match res {
        Err(why) => {
            say(&format!("the live version could not be written over the copy: {why}"));
            let v = json!({ "ran": false, "passed": false, "why": why, "worktree": at, "removed": removed, "seconds": seconds });
            (v, vec![broke(format!("The trial could not write the live version over a copy of this project: {}", why.lines().next().unwrap_or("")))])
        }
        Ok((ran, written)) => {
            let passed = ran.code == 0;
            let mut failures: Vec<String> = vec![];
            for f in ran.failures {
                if !failures.contains(&f) {
                    failures.push(f);
                }
            }
            say(&format!("{} in {seconds} s", if passed { "passed" } else { "FAILED" }));
            let mut breaks: Vec<Break> = failures.iter().take(MAX_FAILURES).map(|f| broke(format!("The trial build and tests in a throwaway copy failed: {f}"))).collect();
            if !passed && breaks.is_empty() {
                breaks.push(broke(format!("The trial build and tests in a throwaway copy failed ({} exited with {})", ran.command, ran.code)));
            }
            let v = json!({
                "ran": true, "passed": passed, "exit_code": ran.code, "command": ran.command, "at": tip,
                "written": written, "failures": failures, "seconds": seconds, "worktree": at, "removed": removed,
                "target": crate::commons_fold::slash(&target),
            });
            (v, breaks)
        }
    }
}
