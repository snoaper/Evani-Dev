//! `cargo xtask commons fold --round <bundle.json>`: one round, folded into the
//! main branch by one command (docs/EVANI_COMMONS.md "Fold a round"; the clean
//! rebuild's DESIGN 5.7 and BUGS F-44).
//!
//! It is the recipe helpers used to follow by hand (DECISIONS.md "How to fold a
//! helper's round into m1-foundation", 2026-11-04), with nothing left to
//! judgement:
//!
//! 1. The proof first: the round's commit is in the main branch and
//!    `catalog/procedural/commons.json` names the round: `already`.
//! 2. The round as a hand-in (`commons pack --dry-run`): a round that could not
//!    be packed is not folded, and its version is known before the fold.
//! 3. One lock, `.evani/commons/fold.lock` in the main checkout: a lease the
//!    running fold renews every few seconds. A fold that died stops renewing
//!    it, so its lock is taken over after [`LEASE_S`]; nobody removes locks by
//!    hand.
//! 4. A worktree of its own at the main branch: merge the round
//!    (`--no-ff --no-commit`), write the block's entry in `commons.json`
//!    (`local`) and the generated DECISIONS line, run the project's check,
//!    commit.
//! 5. The main checkout's files are brought to the new commit only where the
//!    owner has nothing uncommitted (`git read-tree -m -u`, which refuses
//!    rather than overwrite), then the branch moves by compare-and-swap. A
//!    note of that move (`.evani/commons/fold.pending`) lies there for the
//!    moment between the two, so a fold that died in it is undone by the
//!    next one: the files go back to where the branch is.
//!
//! It decides nothing about quality: whether a round is good enough to fold is
//! Evani.App's one bar (trusted, and better than what it started from).
//!
//! `commons fold --package <folder>` brings a version downloaded from
//! Evani.app into the main branch the same way ([`fold_package`]): step 4 is
//! `commons import` in the fold's worktree instead of a merge.

use crate::commons::{git_s, is_ancestor};
use crate::commons_ids::Ids;
use crate::commons_outcome::{Cmd, Outcome};
use crate::commons_pack::{Bundle, PackOpts};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const USAGE: &str = "commons fold --round <bundle.json> | --package <folder> [--server-score <x>] [--version-id <hash12>] [--explain [--trial [--trial-target <dir>]] | --over-local [--shared]] [--main <branch>] [--no-check] [--json]";
pub const LOCK: &str = ".evani/commons/fold.lock";
/// The move a fold is making in the main checkout: `{main, old, new}`, there
/// only between its last two steps.
pub const PENDING: &str = ".evani/commons/fold.pending";
pub const FOLD_WORKTREE: &str = ".evani/worktrees/commons-fold";
pub(crate) const CATALOG: &str = "catalog/procedural/commons.json";
pub(crate) const DECISIONS: &str = "DECISIONS.md";
/// The files every block used to register itself in by a shared line (until
/// 2026-12-04, docs/ASSET_STUDIO_GUIDE.md "Where a new block is registered").
/// A round made before then clashes in these files only, once: a fold that
/// clashes in nothing else answers `one_time_merge: true`.
pub(crate) const REGISTRATION_FILES: &[&str] = &[
    "examples/proc-field/kits/evani-kit-proc-field/src/lib.rs",
    "crates/evani-procedural-lib/src/lib.rs",
    "examples/proc-field/apps/proc-field/Cargo.toml",
    "examples/proc-field/kits/evani-kit-proc-field/Cargo.toml",
    "crates/evani-procedural-lib/Cargo.toml",
];
/// A lock not renewed for this long is a dead fold's and is taken over.
pub const LEASE_S: u64 = 120;
const BEAT_S: u64 = 15;

pub struct FoldOpts {
    pub root: PathBuf,
    pub bundle: PathBuf,
    /// The branch to fold into (default: the branch the project's main checkout is on).
    pub main: Option<String>,
    /// Run the project's check on the merged tree (`--no-check` turns it off).
    pub check: bool,
    /// The fold's time (tests pin it; default: now).
    pub when: Option<String>,
    /// The commit that brought in the server's render app (tests name their own).
    pub render_app: Option<String>,
}

pub(crate) fn error(words: String) -> Outcome {
    Outcome::no("error", words)
}

pub(crate) fn short(h: &str) -> &str {
    &h[..12.min(h.len())]
}

fn now_s() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// One git call: (it worked, its output, its error text).
fn git_run(dir: &Path, args: &[&str]) -> Result<(bool, String, String), Outcome> {
    let o = Command::new("git").arg("-C").arg(dir).args(args).output().map_err(|e| error(format!("git: {e}")))?;
    Ok((o.status.success(), String::from_utf8_lossy(&o.stdout).trim().to_string(), String::from_utf8_lossy(&o.stderr).trim().to_string()))
}

/// A git call that must work.
pub(crate) fn git_ok(dir: &Path, args: &[&str]) -> Result<String, Outcome> {
    match git_run(dir, args)? {
        (true, out, _) => Ok(out),
        (false, _, err) => Err(error(format!("git {} failed: {err}", args.first().copied().unwrap_or("")))),
    }
}

// ---------- the lock ----------

static LOCK_N: AtomicU32 = AtomicU32::new(0);

/// The fold lock: a lease file the holder renews. Dropping it gives it back.
pub struct Lock {
    path: PathBuf,
    token: String,
    stop: Arc<AtomicBool>,
    beat: Option<std::thread::JoinHandle<()>>,
}

fn lock_text(token: &str, round: &str) -> String {
    format!("{}\n", json!({ "token": token, "pid": std::process::id(), "round": round, "heartbeat": now_s() }))
}

fn lock_read(path: &Path) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

impl Lock {
    /// Take the lock, or answer `lock-held` (a wait) while a living fold has it.
    pub fn take(main_dir: &Path, round: &str) -> Result<Lock, Outcome> {
        let path = main_dir.join(LOCK);
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d).map_err(|e| error(format!("{}: {e}", d.display())))?;
        }
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
        let token = format!("{}-{}-{}", std::process::id(), nanos, LOCK_N.fetch_add(1, Ordering::Relaxed));
        for _ in 0..2 {
            match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut f) => {
                    use std::io::Write;
                    f.write_all(lock_text(&token, round).as_bytes()).map_err(|e| error(format!("{}: {e}", path.display())))?;
                    drop(f);
                    let stop = Arc::new(AtomicBool::new(false));
                    let beat = {
                        let (path, token, round, stop) = (path.clone(), token.clone(), round.to_string(), stop.clone());
                        std::thread::spawn(move || {
                            let mut waited = 0u64;
                            while !stop.load(Ordering::Relaxed) {
                                std::thread::sleep(Duration::from_millis(200));
                                waited += 200;
                                if waited >= BEAT_S * 1000 {
                                    waited = 0;
                                    // Renew only a lock that is still this fold's.
                                    if lock_read(&path).is_some_and(|v| v["token"] == token.as_str()) {
                                        let _ = std::fs::write(&path, lock_text(&token, &round));
                                    }
                                }
                            }
                        })
                    };
                    return Ok(Lock { path, token, stop, beat: Some(beat) });
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    let held = lock_read(&path);
                    // A lock that can't be read yet is being written: its file time is its heartbeat.
                    let beat = held.as_ref().and_then(|v| v["heartbeat"].as_u64()).or_else(|| std::fs::metadata(&path).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs())).unwrap_or(0);
                    let age = now_s().saturating_sub(beat);
                    if age <= LEASE_S {
                        let who = held.as_ref().map(|v| format!(" (round {}, process {})", v["round"].as_str().unwrap_or("?"), v["pid"])).unwrap_or_default();
                        return Err(Outcome::wait("lock-held", format!("another fold is running{who}; its lock was renewed {age} s ago. Nothing was folded"), (LEASE_S - age).clamp(5, 60)));
                    }
                    // Not renewed for longer than the lease: a fold that died. Take it over.
                    let _ = std::fs::remove_file(&path);
                }
                Err(e) => return Err(error(format!("{}: {e}", path.display()))),
            }
        }
        Err(Outcome::wait("lock-held", "another fold took the lock first. Nothing was folded", 5))
    }

    /// Is the lock file still this fold's? (Checked before the branch moves.)
    pub fn ours(&self) -> bool {
        lock_read(&self.path).is_some_and(|v| v["token"] == self.token.as_str())
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(b) = self.beat.take() {
            let _ = b.join();
        }
        if self.ours() {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

// ---------- where things are ----------

/// The project's main checkout (git's first worktree) and the branch to fold into.
fn main_checkout(root: &Path, main: Option<&str>) -> Result<(PathBuf, String), Outcome> {
    let list = git_ok(root, &["worktree", "list", "--porcelain"])?;
    let mut dir = None;
    let mut branch = None;
    for l in list.lines() {
        if l.is_empty() {
            break;
        }
        if let Some(p) = l.strip_prefix("worktree ") {
            dir = Some(PathBuf::from(p));
        }
        if let Some(b) = l.strip_prefix("branch refs/heads/") {
            branch = Some(b.to_string());
        }
    }
    let dir = dir.ok_or_else(|| error("git names no main checkout for this project".to_string()))?;
    let main = match main.map(str::to_string).or(branch) {
        Some(m) => m,
        None => return Err(Outcome::no("bad-arguments", "the project's main checkout is on no branch: name the branch to fold into with --main <branch>")),
    };
    Ok((dir, main))
}

/// A path with forward slashes, as git and the answers write them.
pub(crate) fn slash(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

fn same_dir(a: &str, b: &str) -> bool {
    let n = |s: &str| s.replace('\\', "/").trim_end_matches('/').to_ascii_lowercase();
    n(a) == n(b)
}

/// The checkout a downloaded version (`fold --package`, its `--explain`,
/// `--over-local` and `--trial`) and `keep-local` act on: the one the command is
/// aimed at (the checkout it runs in, or `EVANI_ENGINE_ROOT`). The project's
/// main checkout is what it always was ([`main_checkout`]); a side copy (a git
/// worktree of its own) is its own target, with its lock, its fold worktree and
/// its branch, never the main checkout behind it. `--main` there may name only a
/// branch no other checkout has (moving one would leave that checkout's files
/// behind its branch).
pub(crate) fn aimed_checkout(root: &Path, main: Option<&str>) -> Result<(PathBuf, String), Outcome> {
    let top = git_ok(root, &["rev-parse", "--show-toplevel"])?;
    let list = git_ok(root, &["worktree", "list", "--porcelain"])?;
    let mut trees: Vec<(String, Option<String>)> = vec![];
    for l in list.lines() {
        if let Some(p) = l.strip_prefix("worktree ") {
            trees.push((p.to_string(), None));
        } else if let (Some(b), Some(last)) = (l.strip_prefix("branch refs/heads/"), trees.last_mut()) {
            last.1 = Some(b.to_string());
        }
    }
    if trees.first().is_none_or(|(p, _)| same_dir(p, &top)) {
        return main_checkout(root, main);
    }
    let here = trees.iter().find(|(p, _)| same_dir(p, &top)).and_then(|(_, b)| b.clone());
    let Some(branch) = main.map(str::to_string).or(here) else {
        return Err(Outcome::no("bad-arguments", format!("the side copy {top} is on no branch: name the branch to act on with --main <branch>")));
    };
    if let Some((other, _)) = trees.iter().find(|(p, b)| b.as_deref() == Some(branch.as_str()) && !same_dir(p, &top)) {
        return Err(Outcome::no(
            "bad-arguments",
            format!("this command is aimed at the side copy {top}, and {branch} is checked out in {other}: it acts only on the checkout it is aimed at, so run it there. Nothing was changed"),
        ));
    }
    Ok((PathBuf::from(top), branch))
}

/// The first commit of the main line that holds `commit`.
pub(crate) fn holder(root: &Path, commit: &str, tip: &str) -> Option<String> {
    let line: Vec<String> = git_s(root, &["rev-list", "--first-parent", "--reverse", tip]).ok()?.lines().map(str::to_string).collect();
    let test = |c: &str| is_ancestor(root, commit, c).ok_or_else(|| "git".to_string());
    crate::commons::first_true(&line, 0, &test).ok().flatten().map(|i| line[i].clone())
}

/// The main-line commit that wrote a block's current record: walking the
/// main line's commits that touch the catalogue back from `tip`, the oldest of
/// the unbroken run whose `local[block]` still names this content hash and
/// version (E-12, fault A). An imported version's `round_commit` is the
/// maker's round commit, which is never in this project's history (an import
/// applies a patch; it merges nothing), so [`holder`] can't find it; the
/// record's own commit always exists. None only when no commit on the main
/// line records it.
pub fn record_holder(root: &Path, ids: &Ids, tip: &str, block: &str, content_hash: &str, version: &str) -> Option<String> {
    let line = git_s(root, &["rev-list", "--first-parent", tip, "--", CATALOG]).ok()?;
    let mut found = None;
    for c in line.lines().map(str::trim).filter(|c| !c.is_empty()) {
        let cat: Option<Value> = crate::commons::git_show_pub(root, c, CATALOG).and_then(|b| serde_json::from_slice(&b).ok());
        // The block under its one name or an alias an older record used.
        let hit = cat.as_ref().is_some_and(|v| ids.entries(&v["local"], block).into_iter().any(|(_, e)| e["content_hash"].as_str() == Some(content_hash) && e["version"].as_str() == Some(version)));
        if hit {
            found = Some(c.to_string());
        } else {
            break;
        }
    }
    found
}

/// The fold's proof when it is already done: the round's commit is in the main
/// branch and the catalogue at its tip names the round for this block.
fn already(root: &Path, ids: &Ids, main: &str, tip: &str, block: &str, round: &str, round_commit: &str) -> Option<Value> {
    if is_ancestor(root, round_commit, tip) != Some(true) {
        return None;
    }
    let cat: Value = serde_json::from_slice(&crate::commons::git_show_pub(root, tip, CATALOG)?).ok()?;
    // The round recorded under the block's one name or an alias an older fold used.
    // (A kept-local record keeps the round it sat on under `local_before`: the round is still folded.
    //  An own copy's `local_before` is never read so: `fold_inner` refuses before this.)
    let (_, e) = ids.entries(&cat["local"], block).into_iter().find(|(_, e)| e["round"].as_str() == Some(round) || (e["kept_local"] == json!(true) && e["local_before"]["round"].as_str() == Some(round)))?;
    Some(json!({
        "round": round, "block": ids.block(block), "round_commit": round_commit, "main": main,
        "commit": holder(root, round_commit, tip), "version": e["version"], "content_hash": e["content_hash"],
    }))
}

/// Is the block's current record at `tip` an own-copy row (`commons own-copy`), or kept-local
/// rows (`commons keep-local`) sitting on one? A kept row nests the row it replaced under
/// `local_before`, so the own copy is looked for under every kept row.
fn own_copy_row(root: &Path, ids: &Ids, tip: &str, block: &str) -> bool {
    let Some(cat) = crate::commons::git_show_pub(root, tip, CATALOG).and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else { return false };
    ids.entries(&cat["local"], block).into_iter().next().is_some_and(|(_, e)| {
        let mut e = e;
        while e["kept_local"] == json!(true) {
            e = &e["local_before"];
        }
        crate::commons_own::is_own_row(e)
    })
}

/// The paths with uncommitted changes in a checkout (`git status --porcelain -z`):
/// a file, or a folder ending in `/` for an untracked folder.
pub(crate) fn uncommitted(dir: &Path) -> Result<Vec<String>, Outcome> {
    let o = Command::new("git").arg("-C").arg(dir).args(["status", "--porcelain", "-z"]).output().map_err(|e| error(format!("git: {e}")))?;
    if !o.status.success() {
        return Err(error(format!("git status failed in {}: {}", dir.display(), String::from_utf8_lossy(&o.stderr).trim())));
    }
    let text = String::from_utf8_lossy(&o.stdout).into_owned();
    let mut out = vec![];
    let mut parts = text.split('\0');
    while let Some(e) = parts.next() {
        if e.len() < 4 {
            continue;
        }
        let (xy, path) = e.split_at(3);
        out.push(path.to_string());
        // A rename or a copy names the path it came from next.
        if (xy.starts_with('R') || xy.starts_with('C'))
            && let Some(from) = parts.next()
        {
            out.push(from.to_string());
        }
    }
    Ok(out)
}

pub(crate) fn remove_worktree(root: &Path, wt: &Path) {
    let _ = git_run(root, &["worktree", "remove", "--force", &wt.to_string_lossy()]);
    if wt.exists() {
        let _ = std::fs::remove_dir_all(wt);
    }
    let _ = git_run(root, &["worktree", "prune"]);
}

// ---------- the fold ----------

/// Fold the round a bundle describes into the main branch. `check` is the
/// project's gate on a folder (0: clean).
pub fn fold(o: &FoldOpts, check: &dyn Fn(&Path) -> i32) -> (Outcome, String) {
    match fold_inner(o, check) {
        Ok(done) => done,
        Err(no) => (no, String::new()),
    }
}

fn fold_inner(o: &FoldOpts, check: &dyn Fn(&Path) -> i32) -> Result<(Outcome, String), Outcome> {
    let b = Bundle::read(&o.bundle)?;
    let round = b.need(&["round"])?.to_string();
    let (asset, style) = b.block()?;
    let root = &o.root;
    // One name per block: a round under a material's short id is folded and recorded under its long one.
    let ids = Ids::at(root);
    let block = ids.block(&format!("{asset}@{style}"));
    let said = b.need(&["build", "commit"])?.to_string();
    let round_commit = git_s(root, &["rev-parse", "--verify", "--quiet", &format!("{said}^{{commit}}")])
        .map_err(|_| error(format!("round {round}'s commit {} isn't in this project's git history: fetch the column's branch, then fold again", short(&said))))?;
    let (main_dir, main) = main_checkout(root, o.main.as_deref())?;
    let main_ref = format!("refs/heads/{main}");
    let old = git_s(root, &["rev-parse", "--verify", "--quiet", &main_ref]).map_err(|_| Outcome::no("bad-arguments", format!("this project has no branch `{main}` to fold into")))?;
    // 0. Over this PC's own copy (`commons own-copy`) a round already in the main history is never
    //    recorded again: its files may no longer be the round's (it was turned down, reverted, or
    //    the live round no longer merges here), and the record must not say otherwise.
    if is_ancestor(root, &round_commit, &old) == Some(true) && own_copy_row(root, &ids, &old, &block) {
        return Err(Outcome::no(
            "own-copy-recorded",
            format!("{block}'s record says this PC's own copy; round {round} is already in {main}'s history, and a round already folded is never recorded over an own copy (its files may no longer be the round's). Fold a new round instead. Nothing was changed"),
        ));
    }
    // 1. The proof first: running it twice is once.
    if let Some(mut p) = already(root, &ids, &main, &old, &block, &round, &round_commit) {
        p["block_id"] = ids.named(&format!("{asset}@{style}"));
        let text = format!("commons fold: round {round} of {block} is already in {main} (at {}); nothing to do", p["commit"].as_str().map_or("?", short));
        return Ok((Outcome::Already(p), text));
    }
    // 2. The round as a hand-in: what it will be packed as. A round that can't be packed is not folded.
    let (packed, _) = crate::commons_pack::pack(&PackOpts { root: root.clone(), bundle: o.bundle.clone(), out: None, dry_run: true, render_app: o.render_app.clone(), require_closeup: false });
    let pack = match packed {
        Outcome::Done(p) | Outcome::Already(p) => p,
        no => return Err(no),
    };
    if pack["preflight"].as_bool() == Some(true) {
        return Err(Outcome::no("not-certified", format!("round {round} of {block} has no review yet: only a round reviewed by a trusted model is folded")));
    }
    // 3. One lock.
    let lock = Lock::take(&main_dir, &round)?;
    let wt = main_dir.join(FOLD_WORKTREE);
    let job = Job { root, do_check: o.check, check, lock: &lock, wt: &wt, main_dir: &main_dir, main: &main, old: &old };
    let res = undo_dead_fold(&main_dir).and_then(|()| merge_and_move(&job, &ids, o, &b, &round_commit, &pack));
    remove_worktree(root, &wt);
    drop(lock);
    res
}

/// A fold that died between its last two steps left the main checkout's files
/// at a commit its branch never reached, and a note of it. Put the files back
/// to where the branch is (git changes only what that fold changed, and
/// refuses rather than overwrite anything else). Called with the lock held.
pub(crate) fn undo_dead_fold(main_dir: &Path) -> Result<(), Outcome> {
    let file = main_dir.join(PENDING);
    if !file.exists() {
        return Ok(());
    }
    if let Some(v) = lock_read(&file)
        && let (Some(main), Some(old), Some(new)) = (v["main"].as_str(), v["old"].as_str(), v["new"].as_str())
    {
        let at = git_run(main_dir, &["rev-parse", "--verify", "--quiet", &format!("refs/heads/{main}")])?.1;
        let on_main = git_run(main_dir, &["symbolic-ref", "--quiet", "--short", "HEAD"])?.1 == main;
        // (The branch at `new`: that fold did move it, and only its note was left.)
        if at == old && on_main {
            let (ok, _, err) = git_run(main_dir, &["read-tree", "-m", "-u", new, old])?;
            if !ok {
                return Err(error(format!(
                    "an earlier fold stopped half way, and the main checkout's files could not be put back to {main} ({}): run `git read-tree -m -u {} {}` there, then fold again. Nothing was folded",
                    err.lines().next().unwrap_or("git read-tree refused"),
                    short(new),
                    short(old)
                )));
            }
        }
    }
    std::fs::remove_file(&file).map_err(|e| error(format!("{}: {e}", file.display())))
}

/// What every fold shares, from the lock on: a round's merge and a downloaded
/// version's import differ only in what they put in the fold's worktree.
#[derive(Clone, Copy)]
pub(crate) struct Job<'a> {
    pub root: &'a Path,
    /// Run the project's check on the result (`--no-check` turns it off).
    pub do_check: bool,
    pub check: &'a dyn Fn(&Path) -> i32,
    pub lock: &'a Lock,
    /// The fold's own worktree.
    pub wt: &'a Path,
    pub main_dir: &'a Path,
    pub main: &'a str,
    /// Where the main branch was when the fold began.
    pub old: &'a str,
}

impl Job<'_> {
    /// A worktree of the fold's own, at the main branch (a dead fold's leftover goes first).
    pub(crate) fn open(&self) -> Result<(), Outcome> {
        // A fold killed inside `git worktree add` (Evani.App restarting, 28 Nov) leaves
        // the worktree registered as locked ("initializing") with no folder: git's
        // `remove --force` and `prune` both skip a locked worktree, and every later
        // fold's `add` failed on it. Only the fold's own worktree is ever unlocked,
        // and only here, with the folds' lock held (a living fold renews it, so its
        // worktree is never touched); a column's worktree is never this path.
        if self.wt == self.main_dir.join(FOLD_WORKTREE) {
            let _ = git_run(self.root, &["worktree", "unlock", &self.wt.to_string_lossy()]);
        }
        remove_worktree(self.root, self.wt);
        if let Some(d) = self.wt.parent() {
            std::fs::create_dir_all(d).map_err(|e| error(format!("{}: {e}", d.display())))?;
        }
        git_ok(self.root, &["worktree", "add", "--detach", "--force", &self.wt.to_string_lossy(), self.old]).map(|_| ())
    }

    /// One generated section at the end of the decisions log.
    pub(crate) fn log(&self, section: &str) -> Result<(), Outcome> {
        let file = self.wt.join(DECISIONS);
        let mut dec = std::fs::read_to_string(&file).unwrap_or_default();
        if !dec.is_empty() && !dec.ends_with('\n') {
            dec.push('\n');
        }
        dec.push_str(section);
        std::fs::write(&file, dec).map_err(|e| error(format!("{}: {e}", file.display())))
    }

    /// The project's check on the worktree as it is staged, then the commit:
    /// the new commit. `what` names what is folded, `fix` what its maker does
    /// about a check that is clean without it and not with it.
    pub(crate) fn commit(&self, what: &str, fix: &str, msg: &str) -> Result<String, Outcome> {
        let (wt, main) = (self.wt, self.main);
        if self.do_check && (self.check)(wt) != 0 {
            // Whose fault: the same check on the main branch as it is.
            let _ = git_run(wt, &["merge", "--abort"]);
            git_ok(wt, &["reset", "--hard", "-q", self.old])?;
            let _ = git_run(wt, &["clean", "-fdq"]);
            return Err(if (self.check)(wt) == 0 {
                Outcome::no("check-failed", format!("{what}: the project's check is clean on {main} and is not with it in ({fix}). Nothing was folded"))
            } else {
                error(format!("the project's check is not clean on {main} itself, so {what} can't be judged by it: fix {main} first. Nothing was folded"))
            });
        }
        git_ok(wt, &["commit", "-q", "-m", msg])?;
        git_ok(wt, &["rev-parse", "HEAD"])
    }

    /// The last step: the main checkout's files, only where the owner has
    /// nothing uncommitted, then the branch, by compare-and-swap. Answers how
    /// many files the fold changed and whether the main checkout was updated.
    pub(crate) fn land(&self, new: &str, what: &str) -> Result<(usize, bool), Outcome> {
        let Job { root, lock, main_dir, main, old, .. } = *self;
        let main_ref = format!("refs/heads/{main}");
        let changed: Vec<String> = git_ok(root, &["diff", "--name-only", old, new])?.lines().map(str::to_string).collect();
        let on_main = git_run(main_dir, &["symbolic-ref", "--quiet", "--short", "HEAD"])?.1 == main;
        if on_main {
            let dirty = uncommitted(main_dir)?;
            let overlap: Vec<&str> = changed.iter().filter(|c| dirty.iter().any(|d| *c == d || (d.ends_with('/') && c.starts_with(d.as_str())))).map(String::as_str).collect();
            if !overlap.is_empty() {
                return Err(Outcome::wait(
                    "main-checkout-overlap",
                    format!("the fold of {what} would change {} file(s) with uncommitted changes in the main checkout ({}): commit them or put them aside, then fold again. Nothing was folded", overlap.len(), overlap.join(", ")),
                    600,
                ));
            }
        }
        if !lock.ours() {
            return Err(Outcome::wait("lock-held", "the fold's lock was taken over while it ran. Nothing was folded", 30));
        }
        let moved = |words: &str| Outcome::wait("main-moved", format!("{main} moved while {what} was being folded ({words}): fold again. Nothing was folded"), 5);
        if git_s(root, &["rev-parse", "--verify", "--quiet", &main_ref]).ok().as_deref() != Some(old) {
            return Err(moved("another commit landed on it"));
        }
        let pending = main_dir.join(PENDING);
        if on_main {
            // The note of the move, for the moment between the files and the branch (see `undo_dead_fold`).
            std::fs::write(&pending, format!("{}\n", json!({ "main": main, "old": old, "new": new, "what": what }))).map_err(|e| error(format!("{}: {e}", pending.display())))?;
            let (ok, _, err) = git_run(main_dir, &["read-tree", "-m", "-u", old, new])?;
            if !ok {
                let _ = std::fs::remove_file(&pending);
                return Err(Outcome::wait("main-checkout-overlap", format!("the main checkout's files could not be brought to the fold of {what} ({}): fold again. Nothing was folded", err.lines().next().unwrap_or("git read-tree refused")), 60));
            }
        }
        let (ok, _, err) = git_run(root, &["update-ref", "-m", &format!("commons fold: {what}"), &main_ref, new, old])?;
        if !ok {
            // Put the main checkout's files back to where its branch still is.
            if on_main {
                let (back, _, why) = git_run(main_dir, &["read-tree", "-m", "-u", new, old])?;
                if !back {
                    return Err(error(format!("{main} moved while the fold ran and the main checkout's files could not be put back ({why}): run `git read-tree -m -u {} {}` there, then fold again", short(new), short(old))));
                }
                let _ = std::fs::remove_file(&pending);
            }
            return Err(moved(err.lines().next().unwrap_or("the compare-and-swap lost")));
        }
        if on_main {
            let _ = std::fs::remove_file(&pending);
        }
        Ok((changed.len(), on_main))
    }
}

pub(crate) fn checkout_words(on_main: bool) -> &'static str {
    if on_main { "updated" } else { "on another branch: left as it was" }
}

pub(crate) fn check_words(checked: bool) -> &'static str {
    if checked { "; check clean" } else { "; not checked (--no-check)" }
}

/// A round: merged in the fold's worktree, recorded, checked, landed.
fn merge_and_move(j: &Job, ids: &Ids, o: &FoldOpts, b: &Bundle, round_commit: &str, pack: &Value) -> Result<(Outcome, String), Outcome> {
    let Job { root, wt, main, old, .. } = *j;
    let round = pack["round"].as_str().unwrap_or("");
    let block = pack["block"].as_str().unwrap_or("");
    let what = format!("round {round} of {block}");
    j.open()?;
    let merged_before = is_ancestor(root, round_commit, old) == Some(true);
    if !merged_before {
        // `diff3` style: git's union merge (`merge=union`, the round manifests)
        // then keeps each side's new block whole instead of writing the lines
        // both blocks end with once (the fences' fold lost a list's `]` so).
        let (ok, _, err) = git_run(wt, &["-c", "merge.conflictStyle=diff3", "merge", "--no-ff", "--no-commit", round_commit])?;
        if !ok {
            let both: Vec<String> = git_ok(wt, &["diff", "--name-only", "--diff-filter=U"])?.lines().map(str::to_string).collect();
            if both.is_empty() {
                return Err(error(format!("git merge failed: {err}")));
            }
            // The decisions log is only ever added to: both sides' new lines are kept.
            let mut left = vec![];
            for f in &both {
                if f == DECISIONS && union_merge(wt, f)? {
                    continue;
                }
                left.push(f.clone());
            }
            if !left.is_empty() {
                let one_time = left.iter().all(|f| REGISTRATION_FILES.contains(&f.as_str()));
                let how = if one_time {
                    format!(
                        "only the shared registration lines clash (a round made before blocks registered in their own files): its author merges {main} in once, as docs/ASSET_STUDIO_GUIDE.md \"Where a new block is registered\" says, and hands it in again"
                    )
                } else {
                    format!("merge {main} into the round's branch, then build and review it again")
                };
                return Err(Outcome::no(
                    "merge-conflict",
                    format!("{what} does not merge into {main}: {} changed on both sides. It goes back to its author: {how}. Nothing was folded", left.join(", ")),
                )
                .with("files", json!(left))
                .with("one_time_merge", json!(one_time)));
            }
        }
    }
    // Every union-merged manifest still parses, `--no-check` or not.
    union_merged_parse(wt, &what)?;
    // ... and the merge registers no block in a shared lib.rs line (the crates' `block_layout` rule, on the merged tree).
    layout_guard(wt, old, main, &what)?;
    // ... and every block it brings takes the caller's seed (DECISIONS.md "Blocks are built to a seed and can be re-seeded").
    seed_guard(wt, old, main, &what)?;
    // The block's entry and the generated decisions line.
    let when = o.when.clone().unwrap_or_else(|| crate::model_import::iso_utc(SystemTime::now()));
    let review = &b.v["review"];
    let entry = json!({
        "version": pack["version"], "content_hash": pack["content_hash"], "source": "fold",
        "round": round, "round_commit": round_commit,
        "score": { "stars": review["stars"], "total": review["total"], "cats": review["cats"] },
        "at": when,
    });
    let cat_file = wt.join(CATALOG);
    let mut cat: Value = match std::fs::read_to_string(&cat_file) {
        Ok(t) => serde_json::from_str(&t).map_err(|e| error(format!("{CATALOG}: {e}")))?,
        Err(_) => json!({ "format": crate::commons::ADOPTED_FORMAT, "about": "Evani.commons versions in this project: `adopted` and `versions` by the importer, `local` (each block's current local version) by `cargo xtask commons fold` and `commons import` (docs/EVANI_COMMONS.md).", "adopted": {} }),
    };
    if !cat.is_object() {
        return Err(error(format!("{CATALOG} is not a JSON object")));
    }
    if !cat["local"].is_object() {
        cat["local"] = json!({});
    }
    // One name per block: a record still under an alias of this block goes to `merged`, whole.
    crate::commons_ids::retire_aliases(&mut cat, ids, block, &when, crate::commons_ids::WHY);
    cat["local"][block] = entry;
    if let Some(d) = cat_file.parent() {
        std::fs::create_dir_all(d).map_err(|e| error(format!("{}: {e}", d.display())))?;
    }
    let text = serde_json::to_string_pretty(&cat).map_err(|e| error(e.to_string()))?;
    std::fs::write(&cat_file, format!("{text}\n")).map_err(|e| error(format!("{}: {e}", cat_file.display())))?;
    let n = b.v["n"].as_u64().map_or("?".to_string(), |n| n.to_string());
    let stars = review["stars"].as_f64().map_or("?".to_string(), |s| format!("{s}"));
    j.log(&format!(
        "\n## Fold: {block} round {n}, {stars} stars ({})\n\n- fold: {block} round {n}, score {stars} (round {round}, commit {}, reviewed by {}; version {}). Written by `cargo xtask commons fold`.\n",
        when.get(..10).unwrap_or(&when),
        short(round_commit),
        b.text(&["review", "reviewer", "model"]).unwrap_or("?"),
        pack["version"].as_str().unwrap_or("?"),
    ))?;
    git_ok(wt, &["add", "--", CATALOG, DECISIONS])?;
    let fix = format!("run `cargo xtask check` on the round's branch with {main} merged in");
    let new = j.commit(&what, &fix, &format!("Fold: {block} round {n}, {stars} stars (round {round}; cargo xtask commons fold)"))?;
    let (files, on_main) = j.land(&new, &what)?;
    let commit = if merged_before { holder(root, round_commit, &new).unwrap_or_else(|| new.clone()) } else { new.clone() };
    let proof = json!({
        "round": round, "block": block, "block_id": pack["block_id"], "round_commit": round_commit, "main": main, "commit": commit, "recorded": new,
        "version": pack["version"], "content_hash": pack["content_hash"], "source": "fold",
        "merged": !merged_before, "files": files, "checked": o.check,
        "main_checkout": checkout_words(on_main),
    });
    let text = format!(
        "commons fold: {what} {} {main} at {} (version {}); {files} file(s){}",
        if merged_before { "was already in, now recorded on" } else { "folded into" },
        short(&new),
        pack["version"].as_str().unwrap_or("?"),
        check_words(o.check),
    );
    Ok((Outcome::Done(proof), text))
}

/// The merged tree's union-merged TOML files (`.gitattributes` `merge=union`)
/// all parse; else the merge is undone and the fold refused with the fix.
pub(crate) fn union_merged_parse(wt: &Path, what: &str) -> Result<(), Outcome> {
    let bad = evani_guide::union_merge::problems(wt);
    if bad.is_empty() {
        return Ok(());
    }
    let _ = git_run(wt, &["merge", "--abort"]);
    let files: Vec<&str> = bad.iter().map(|p| p.file.as_str()).collect();
    let words: Vec<String> = bad.iter().map(|p| format!("{} Fix: {}", p.what, p.fix)).collect();
    // The round's author merges the main branch in and mends the block: a
    // `merge-conflict`, as any other clash.
    Err(Outcome::no("merge-conflict", format!("{what}: the merge leaves a union-merged file that does not parse. {}. It goes back to its author: merge the main branch in, mend the file, build and hand it in again. Nothing was folded", words.join(" ")))
        .with("files", json!(files))
        .with("one_time_merge", json!(false)))
}

/// The shared `lib.rs` files a block never registers itself in (since
/// 2026-12-04 a block's own file carries its `// evani-block` lines, read by
/// its crate's build.rs; docs/ASSET_STUDIO_GUIDE.md "Where a new block is
/// registered"), each with whether it also guards the features it names: the
/// library's lib.rs declares no new module and no `MATERIAL_ITEMS` list; the
/// kit's names no new feature and declares no new module. The crates'
/// `block_layout` tests check the same on a checked-out tree, but the fold's
/// own check did not run them, so a round that still declared its module in
/// lib.rs landed (rocks-scree-slopes@gothic, a86e6f754) and broke the
/// library's test on the main branch.
pub(crate) const LAYOUT_LIB_RS: &[(&str, bool)] = &[
    ("crates/evani-procedural-lib/src/lib.rs", false),
    ("examples/proc-field/kits/evani-kit-proc-field/src/lib.rs", true),
];

/// The module a line declares (`mod x;`, `pub mod x;`, `pub(crate) mod x;`).
fn declared_module(line: &str) -> Option<&str> {
    let t = line.trim();
    let t = t.strip_prefix("pub(crate) ").or_else(|| t.strip_prefix("pub(super) ")).or_else(|| t.strip_prefix("pub ")).unwrap_or(t);
    t.strip_prefix("mod ")?.strip_suffix(';').map(str::trim).filter(|m| !m.is_empty() && !m.contains(char::is_whitespace))
}

/// Every `feature = "<name>"` a text names, once.
fn feature_names(text: &str) -> std::collections::BTreeSet<String> {
    text.split("feature = \"").skip(1).filter_map(|s| s.split('"').next()).map(String::from).collect()
}

/// What a merged `lib.rs` registers that the main branch's did not: the
/// modules it declares, the features it names (the kit's), `MATERIAL_ITEMS`.
pub(crate) fn lib_rs_registrations(before: &str, after: &str, names_features: bool) -> Vec<String> {
    let before_mods: Vec<&str> = before.lines().filter_map(declared_module).collect();
    let mut out: Vec<String> = after.lines().filter_map(declared_module).filter(|m| !before_mods.contains(m)).map(|m| format!("declares module `{m}`")).collect();
    if names_features {
        let had = feature_names(before);
        out.extend(feature_names(after).into_iter().filter(|f| !had.contains(f)).map(|f| format!("names feature `{f}`")));
    }
    // A material's art-style heap arm (`key == "material-..."`, in `material_heap_styled`).
    let styled = |t: &str| -> Vec<String> { t.split("key == \"material-").skip(1).filter_map(|s| s.split('"').next()).map(|k| format!("material-{k}")).collect() };
    let had = styled(before);
    for k in styled(after) {
        if !had.contains(&k) {
            out.push(format!("adds a styled heap arm for `{k}`"));
        }
    }
    let list = "MATERIAL_ITEMS: &[&str] = &[";
    if after.contains(list) && !before.contains(list) {
        out.push("lists `MATERIAL_ITEMS`".to_string());
    }
    out
}

/// The merged tree (in the fold's worktree, merge not yet committed) adds no
/// module, feature or material list to a shared `lib.rs`: the same rule as the
/// crates' `block_layout` tests, applied to what the merge brings. Else the
/// merge is undone and the fold refused as a `merge-conflict` that goes back to
/// the round's author, who moves the registration into the block's own file.
pub(crate) fn layout_guard(wt: &Path, old: &str, main: &str, what: &str) -> Result<(), Outcome> {
    let mut found: Vec<(String, Vec<String>)> = vec![];
    for (file, names_features) in LAYOUT_LIB_RS {
        let (ok, after, _) = git_run(wt, &["show", &format!(":{file}")])?;
        if !ok {
            continue; // not in the merged tree: nothing is registered there
        }
        let (had, before, _) = git_run(wt, &["show", &format!("{old}:{file}")])?;
        let added = lib_rs_registrations(if had { &before } else { "" }, &after, *names_features);
        if !added.is_empty() {
            found.push((file.to_string(), added));
        }
    }
    if found.is_empty() {
        return Ok(());
    }
    let _ = git_run(wt, &["merge", "--abort"]);
    let files: Vec<&str> = found.iter().map(|(f, _)| f.as_str()).collect();
    let words: Vec<String> = found.iter().map(|(f, a)| format!("{f} {}", a.join(", "))).collect();
    Err(Outcome::no(
        "merge-conflict",
        format!(
            "{what} registers its block in a shared lib.rs line ({}); a block registers itself in its own file instead. It goes back to its author: merge {main} in, remove those lines from lib.rs and give the block's own file its `// evani-block` lines (a library module: `// evani-block mod: feature = \"<its feature>\"`, a material's art-style heap `// evani-block styled: <style> => <expression>`; a scene: `// evani-block slot:` and `// evani-block feature:`), as docs/ASSET_STUDIO_GUIDE.md \"Where a new block is registered\" says, build it, run the crate's `block_layout` test and hand it in again. Nothing was folded",
            words.join("; ")
        ),
    )
    .with("files", json!(files))
    .with("one_time_merge", json!(true)))
}

/// The library's block sources and its list of blocks that truly have no
/// seed (`<key> | <reason>` per line; DECISIONS.md "Blocks are built to a
/// seed and can be re-seeded").
pub(crate) const SEED_SRC: &str = "crates/evani-procedural-lib/src/";
pub(crate) const SEED_FREE: &str = "crates/evani-procedural-lib/seed_free.txt";

/// What wall-clock time or an unseeded random source looks like in a block
/// (`Instant` is left out: tests time themselves with it).
const UNSEEDED: &[&str] = &["SystemTime::now", "thread_rng", "rand::random", "getrandom", "Math::random", "Date::now", "RandomState"];

/// The keys a seed-free list names (`<key> | <reason>`; `#` lines are notes).
pub(crate) fn seed_free_keys(text: &str) -> Vec<String> {
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).filter_map(|l| l.split('|').next()).map(|k| k.trim().to_string()).collect()
}

/// Whether `text` names the identifier `word` (not as part of a longer one).
fn names_word(text: &str, word: &str) -> bool {
    let id = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(word).any(|(i, _)| {
        let before = text[..i].chars().next_back();
        let after = text[i + word.len()..].chars().next();
        !before.is_some_and(id) && !after.is_some_and(id)
    })
}

/// What a block file, as the merge leaves it (`after`; `before`: the main
/// branch's, empty when new), does against the seed rule: a material item
/// with no default seed line or a heap that ignores `seed`, and new lines
/// that throw a generator's seed away (`_seed`) or mix in wall-clock time or
/// an unseeded random source.
pub(crate) fn seed_problems(before: &str, after: &str) -> Vec<String> {
    let mut out = vec![];
    let tag = |l: &str, k: &str| l.trim().strip_prefix("// evani-block ").and_then(|r| r.strip_prefix(k)).map(|v| v.trim().to_string());
    let material = after.lines().find_map(|l| tag(l, "material:")).and_then(|v| v.split_whitespace().next().map(String::from));
    if let Some(key) = &material {
        if !after.lines().any(|l| tag(l, "seed:").is_some()) {
            out.push(format!("material item `{key}` names no default seed (`// evani-block seed: <expression>`)"));
        }
        for expr in after.lines().filter_map(|l| tag(l, "heap:").or_else(|| tag(l, "styled:"))) {
            if !names_word(&expr, "seed") {
                out.push(format!("`{key}`'s heap `{expr}` ignores the caller's `seed`"));
            }
        }
    }
    let had: std::collections::HashSet<&str> = before.lines().map(str::trim).collect();
    for l in after.lines().map(str::trim).filter(|l| !had.contains(l) && !l.starts_with("//")) {
        // A generator's own entry (`fn generate`, a `pub fn`, an asset's closure) that names its seed `_seed`.
        if names_word(l, "_seed") && (l.contains("fn generate") || l.contains("pub fn") || l.contains('|')) {
            out.push(format!("a generator throws its seed away (`{l}`)"));
        }
        if let Some(w) = UNSEEDED.iter().find(|w| l.contains(*w)) {
            out.push(format!("`{w}` mixes wall-clock time or an unseeded random source into a block (`{l}`)"));
        }
    }
    out
}

/// The merged tree (merge not yet committed) brings no block that ignores the
/// caller's seed: every library source the merge changes passes
/// [`seed_problems`], and the merge adds nothing to the seed-free list (only an
/// engine change adds a truly seed-free block, with its reason). Else the merge
/// is undone and the fold refused as `check-failed`, back to the round's author.
/// The crate's `block_seeds` test is the same rule run on every block.
pub(crate) fn seed_guard(wt: &Path, old: &str, main: &str, what: &str) -> Result<(), Outcome> {
    let mut found: Vec<(String, Vec<String>)> = vec![];
    let changed = git_ok(wt, &["diff", "--cached", "--name-only", old, "--", SEED_SRC, SEED_FREE])?;
    for file in changed.lines().map(str::trim).filter(|f| !f.is_empty()) {
        let (ok, after, _) = git_run(wt, &["show", &format!(":{file}")])?;
        if !ok {
            continue; // removed by the merge
        }
        let (had, before, _) = git_run(wt, &["show", &format!("{old}:{file}")])?;
        let before = if had { before } else { String::new() };
        let problems = if file == SEED_FREE {
            let was = seed_free_keys(&before);
            seed_free_keys(&after).into_iter().filter(|k| !was.contains(k)).map(|k| format!("adds `{k}` to the seed-free list")).collect()
        } else if file.ends_with(".rs") && !file.ends_with("_tests.rs") && !file.ends_with("/tests.rs") {
            seed_problems(&before, &after)
        } else {
            vec![]
        };
        if !problems.is_empty() {
            found.push((file.to_string(), problems));
        }
    }
    if found.is_empty() {
        return Ok(());
    }
    let _ = git_run(wt, &["merge", "--abort"]);
    let files: Vec<&str> = found.iter().map(|(f, _)| f.as_str()).collect();
    let words: Vec<String> = found.iter().map(|(f, a)| format!("{f}: {}", a.join(", "))).collect();
    Err(Outcome::no(
        "check-failed",
        format!(
            "{what} brings a block that ignores the caller's seed ({}). Every block is built to a default seed and can be re-seeded: it goes back to its author: merge {main} in, take the seed from the caller (a material item: `// evani-block seed: <default>` and heap lines that pass `seed`; a registered asset: use the `seed` it is given, never a fixed number, the clock or an unseeded random source), run the crate's `block_seeds` test and hand it in again, as docs/ASSET_STUDIO_GUIDE.md \"Seeds\" says. Nothing was folded",
            words.join("; ")
        ),
    )
    .with("files", json!(files)))
}

/// Resolve a both-sides-added conflict in an add-only log by keeping both
/// sides' lines (`git merge-file --union`). True when it is resolved and staged.
fn union_merge(wt: &Path, file: &str) -> Result<bool, Outcome> {
    let stage = |n: u8| -> Option<Vec<u8>> {
        let o = Command::new("git").arg("-C").arg(wt).args(["show", &format!(":{n}:{file}")]).output().ok()?;
        o.status.success().then_some(o.stdout)
    };
    let (Some(base), Some(ours), Some(theirs)) = (stage(1), stage(2), stage(3)) else {
        return Ok(false);
    };
    let dir = wt.join(".git-union");
    std::fs::create_dir_all(&dir).map_err(|e| error(format!("{}: {e}", dir.display())))?;
    let res = (|| -> Result<bool, Outcome> {
        let (b, o, t) = (dir.join("base"), dir.join("ours"), dir.join("theirs"));
        for (p, bytes) in [(&b, &base), (&o, &ours), (&t, &theirs)] {
            std::fs::write(p, bytes).map_err(|e| error(format!("{}: {e}", p.display())))?;
        }
        let out = Command::new("git").args(["merge-file", "-p", "--diff3", "--union"]).arg(&o).arg(&b).arg(&t).output().map_err(|e| error(format!("git merge-file: {e}")))?;
        if !out.status.success() {
            return Ok(false);
        }
        std::fs::write(wt.join(file), &out.stdout).map_err(|e| error(format!("{file}: {e}")))?;
        Ok(true)
    })();
    let _ = std::fs::remove_dir_all(&dir);
    if res? {
        git_ok(wt, &["add", "--", file])?;
        return Ok(true);
    }
    Ok(false)
}

// ---------- a downloaded version ----------

/// `commons fold --package <folder>`: a version downloaded from Evani.app,
/// brought into the main branch by the same one command (the heartbeat's
/// "live is ahead" case). It is `commons import` run in the fold's own
/// worktree at the main branch's tip, under the folds' one lock, then the same
/// check, commit and move as a round's fold: Evani.App never runs git itself.
pub struct PackageOpts {
    pub root: PathBuf,
    pub package: PathBuf,
    pub main: Option<String>,
    pub check: bool,
    /// The import's time (tests pin it; default: now).
    pub when: Option<String>,
    /// The website's score for the version, when it has one.
    pub server_score: Option<f64>,
    pub version_id: Option<String>,
    /// `--explain` (E-12): say, file by file, why the version would or wouldn't
    /// adopt into the main branch, and what `--over-local` would replace. Read
    /// only: no lock, no worktree, nothing written.
    pub explain: bool,
    /// `--over-local` (E-12): take the version over the main branch's own
    /// differing copy of its files, in one commit. Refused when one of them has
    /// uncommitted changes, when a replaced copy is shared (without `shared`),
    /// or when the project's check is off.
    pub over_local: bool,
    /// `--shared`: let `--over-local` replace a differing copy of a file other
    /// blocks or crates use.
    pub shared: bool,
    /// `--trial` (with `--explain`): the slower proof. The version is written
    /// over a throwaway worktree of the main branch's tip (made and removed
    /// here, never the checkout itself), the quick check (build, clippy and the
    /// tests of the touched crates and their dependents) runs there, and what
    /// fails joins `over_local.breaks` as kind "build".
    pub trial: bool,
    /// `--trial-target <dir>`: cargo's target folder for the trial (default
    /// `CARGO_TARGET_DIR`, else the aimed checkout's own `target`, so its cache is used).
    pub trial_target: Option<PathBuf>,
}

impl PackageOpts {
    /// The plain options of a fold of a downloaded version (no explain, no over-local).
    pub fn new(root: PathBuf, package: PathBuf) -> PackageOpts {
        PackageOpts { root, package, main: None, check: true, when: None, server_score: None, version_id: None, explain: false, over_local: false, shared: false, trial: false, trial_target: None }
    }
}

/// Import the package into the main branch. `check` is the project's gate on
/// a folder (0: clean).
pub fn fold_package(o: &PackageOpts, check: &dyn Fn(&Path) -> i32) -> (Outcome, String) {
    fold_package_with(o, check, &crate::commons_trial::quick_check)
}

/// [`fold_package`] with the trial's own check (`--trial`; tests name their own).
pub fn fold_package_with(o: &PackageOpts, check: &dyn Fn(&Path) -> i32, trial: &crate::commons_trial::Runner<'_>) -> (Outcome, String) {
    match fold_package_inner(o, check, trial) {
        Ok(done) => done,
        Err(no) => (no, String::new()),
    }
}

fn fold_package_inner(o: &PackageOpts, check: &dyn Fn(&Path) -> i32, trial: &crate::commons_trial::Runner<'_>) -> Result<(Outcome, String), Outcome> {
    if o.trial && !o.explain {
        return Err(Outcome::no("bad-arguments", "--trial goes with --explain: it is the slower proof of what --explain says, in a throwaway copy"));
    }
    if o.explain && o.over_local {
        return Err(Outcome::no("bad-arguments", "--explain and --over-local together: --explain only says what --over-local would do; run them one after the other"));
    }
    if o.over_local && !o.check {
        return Err(Outcome::no("bad-arguments", "--over-local with --no-check: taking a version over this project's copy always runs the project's check, so a version that can't build on this engine is refused, never forced"));
    }
    let refused = |words: String| Outcome::from_words(Cmd::Import, &words);
    let pkg = crate::commons::verify(&o.package).map_err(refused)?;
    let root = &o.root;
    // One name per block: an older package keyed by a material's short id is the block under its long id.
    let ids = Ids::at(root);
    let block_id = ids.named(&pkg.key());
    let block = ids.block(&pkg.key());
    let version = o.version_id.clone().unwrap_or_else(|| pkg.hash12());
    let what = format!("version {version} of {block}");
    // The checkout this is aimed at: the main checkout, or a side copy acting on itself only.
    let (main_dir, main) = aimed_checkout(root, o.main.as_deref())?;
    let main_ref = format!("refs/heads/{main}");
    let old = git_s(root, &["rev-parse", "--verify", "--quiet", &main_ref]).map_err(|_| Outcome::no("bad-arguments", format!("this project has no branch `{main}` to fold into")))?;
    let recorded: Option<Value> = crate::commons::git_show_pub(root, &old, CATALOG).and_then(|b| serde_json::from_slice(&b).ok());
    // The record read with every block under its one name.
    let cat = recorded.as_ref().map(|c| crate::commons_ids::canonical_store(c, &ids, "", crate::commons_ids::WHY).0).unwrap_or_default();
    let place = Place { root, ids: &ids, main_dir: &main_dir, main: &main, old: &old, block: &block, cat };
    if o.explain {
        let t = o.trial.then(|| crate::commons_trial::Trial { package: &o.package, target: o.trial_target.clone(), runner: trial });
        return explain(&place, &pkg, &version, t);
    }
    // 1. The proof first: the catalogue at the main branch names this very version for
    //    the block (under its one name, or an alias an older record used).
    let found = recorded.as_ref().and_then(|c| {
        ids.entries(&c["local"], &block).into_iter().map(|(_, e)| e.clone()).find(|e| {
            e["content_hash"].as_str() == Some(pkg.content_hash.as_str()) && e["version"].as_str() == Some(version.as_str()) && o.server_score.is_none_or(|s| e["score"]["stars"].as_f64() == Some(s))
        })
    });
    if let Some(e) = found {
        // The main-branch commit that holds it: a folded round's own fold, else (an
        // import, whose round commit is the maker's) the commit that wrote its record,
        // else the tip, which holds it too. Never null (E-12, fault A).
        let rec = record_holder(root, &ids, &old, &block, &pkg.content_hash, &version);
        let commit = e["round_commit"].as_str().filter(|c| is_ancestor(root, c, &old) == Some(true)).and_then(|c| holder(root, c, &old)).or(rec.clone()).unwrap_or_else(|| old.clone());
        let proof = json!({
            "block": block, "block_id": block_id, "version": version, "content_hash": pkg.content_hash, "source": e["source"], "main": main,
            "commit": commit, "recorded": rec.unwrap_or_else(|| commit.clone()), "already_adopted": true,
        });
        return Ok((Outcome::Already(proof), format!("commons fold: {what} is already in {main} (at {}); nothing to do", short(&commit))));
    }
    // 1a. The same round, packed again (2026-11-26): the block's record is the very round
    //     the package carries, so its id is recorded and no file is written.
    if !o.over_local
        && let Some(same) = same_round(&place, &pkg)
    {
        let lock = Lock::take(&main_dir, &version)?;
        let wt = main_dir.join(FOLD_WORKTREE);
        let job = Job { root, do_check: o.check, check, lock: &lock, wt: &wt, main_dir: &main_dir, main: &main, old: &old };
        let res = undo_dead_fold(&main_dir).and_then(|()| record_same_round(&job, o, &pkg, &block, &block_id, &version, &what, &same));
        remove_worktree(root, &wt);
        drop(lock);
        return res;
    }
    // 1b. Over the local copy: its guards, before anything is locked or written.
    let taken = if o.over_local { Some(over_local_guards(&place, &pkg, o.shared, &what)?) } else { None };
    // 2. One lock: the folds'.
    let lock = Lock::take(&main_dir, &version)?;
    let wt = main_dir.join(FOLD_WORKTREE);
    let job = Job { root, do_check: o.check, check, lock: &lock, wt: &wt, main_dir: &main_dir, main: &main, old: &old };
    let res = undo_dead_fold(&main_dir).and_then(|()| import_and_move(&job, o, &pkg, &block, &version, &what, taken.as_deref()));
    remove_worktree(root, &wt);
    drop(lock);
    res
}

// ---------- the same round, packed again (2026-11-26) ----------

/// A package that is the round this branch already holds for the block, only
/// packed again (another area, an added original reference: Evani.App re-packs a
/// folded round before it sends it, so Evani.app's live id is not the fold's).
/// All three must hold, or it is `None` and the version is weighed as any other:
/// the block's current record (`local`, not kept-local) names the package's round
/// commit (`version.commit`); that commit is in the main branch's history; and
/// every file of the package, read at that commit with the importer's own
/// planner, is already the version's (`as-version`). Answers
/// `{ round, round_commit, was: { version, content_hash } }`.
///
/// Packed before the round was merged again (2026-12-07): the package's commit
/// may also be an earlier commit of the round's own branch than the recorded
/// round commit, when the round was packed and sent first and only then
/// merged the main branch again (a fold clash) before its fold. That holds
/// only when [`merged_again`] proves it: nothing but merges lie between the
/// two on the round's first-parent line, and the block's own change at the
/// recorded commit is the package's, line for line once the merges' noise is
/// set aside. The answer then also names `packed_at` and `merges`.
fn same_round(p: &Place, pkg: &crate::commons::Package) -> Option<Value> {
    let rc = pkg.manifest["version"]["commit"].as_str().filter(|c| c.len() == 40)?;
    let e = &p.cat["local"][p.block];
    let src = e["source"].as_str()?;
    let recorded = e["round_commit"].as_str()?;
    if !(src == "fold" || src == "import") || e["kept_local"].as_bool() == Some(true) {
        return None;
    }
    if is_ancestor(p.root, recorded, p.old) != Some(true) {
        return None;
    }
    // The package is its commit's code, file for file.
    let states = crate::commons::file_states_at(p.root, rc, pkg).ok()?;
    if states.is_empty() || states.iter().any(|s| s.state != "as-version") {
        return None;
    }
    let was = json!({ "version": e["version"], "content_hash": e["content_hash"] });
    if recorded == rc {
        return Some(json!({ "round": e["round"], "round_commit": rc, "was": was }));
    }
    let merges = merged_again(p.root, pkg, rc, recorded)?;
    Some(json!({ "round": e["round"], "round_commit": recorded, "packed_at": rc, "merges": merges, "was": was }))
}

/// A package packed at `packed`, an earlier commit of the round whose recorded
/// commit is `recorded`, is that round merged again, or `None`:
///
/// - `packed` is on `recorded`'s first-parent line and every commit after it
///   on that line is a merge (the author only merged, never edited);
/// - the round's change at `recorded`, measured from the newest main-branch
///   commit it merged in (the pack's own [`crate::commons_pack::engine_base`]),
///   touches the package's files and no other file a package carries;
/// - that change is the package's (base to version), line for line, once
///   [`same_code_lines`] sets aside comments, blank lines, spacing, where a
///   registration line sits and which other blocks a scene-precedence
///   `any(feature = ...)` list names (they grow as other blocks are folded and
///   merged in); and every file the package adds is the same code in the same
///   order.
///
/// Answers how many merges lie between the two.
fn merged_again(root: &Path, pkg: &crate::commons::Package, packed: &str, recorded: &str) -> Option<usize> {
    let line = git_s(root, &["rev-list", "--first-parent", "--parents", &format!("{packed}..{recorded}")]).ok()?;
    let rows: Vec<Vec<&str>> = line.lines().map(|l| l.split_whitespace().collect()).filter(|r: &Vec<&str>| !r.is_empty()).collect();
    // Newest first; the oldest's first parent must be the packed commit, and each one a merge.
    if rows.is_empty() || rows.last()?.get(1) != Some(&packed) || rows.iter().any(|r| r.len() < 3) {
        return None;
    }
    let engine = pkg.manifest["engine"]["commit"].as_str()?;
    let base = crate::commons_pack::engine_base(root, engine, recorded);
    if base == recorded || is_ancestor(root, &base, recorded) != Some(true) {
        return None;
    }
    let paths: std::collections::BTreeSet<&str> = pkg.patches.iter().map(|fp| fp.path.as_str()).collect();
    let changed = git_s(root, &["diff", "--name-only", "--no-renames", &base, recorded]).ok()?;
    if changed.lines().map(str::trim).filter(|l| !l.is_empty() && crate::commons::path_problem(l).is_none()).any(|l| !paths.contains(l)) {
        return None;
    }
    let (mut theirs, mut ours) = (vec![], vec![]);
    for fp in &pkg.patches {
        let before = pkg.bases.get(&fp.path).map(Vec::as_slice);
        let after = crate::commons::apply(before, fp).ok()?;
        let (r_before, r_after) = (crate::commons::git_show_pub(root, &base, &fp.path), crate::commons::git_show_pub(root, recorded, &fp.path));
        if before.is_none() && (r_before.is_some() || code_order(after.as_deref()) != code_order(r_after.as_deref())) {
            return None;
        }
        theirs.push((fp.path.as_str(), before.map(<[u8]>::to_vec), after));
        ours.push((fp.path.as_str(), r_before, r_after));
    }
    (same_code_lines(&theirs) == same_code_lines(&ours)).then_some(rows.len())
}

/// One file's change: (path, before, after); None for no file.
pub(crate) type Change<'a> = (&'a str, Option<Vec<u8>>, Option<Vec<u8>>);

/// The lines a set of file changes adds and removes, as one count per
/// normalised line (`+1` added, `-1` removed; moved lines cancel out, within
/// a file or between files: a registration line moved into the block's own
/// file header is no change). Comments, blank lines and spacing are dropped,
/// `#![cfg(...)]` reads as `#[cfg(...)]`, and every `any(...)` list of
/// `feature = "..."` items reads as `any(...)`.
pub(crate) fn same_code_lines(changes: &[Change<'_>]) -> std::collections::BTreeMap<String, i64> {
    let mut count: std::collections::BTreeMap<String, i64> = std::collections::BTreeMap::new();
    for (path, before, after) in changes {
        for (text, sign) in [(before, -1), (after, 1)] {
            for l in code_lines(path, text.as_deref()) {
                *count.entry(l).or_default() += sign;
            }
        }
    }
    count.retain(|_, n| *n != 0);
    count
}

/// A file's code lines in order, without its `cfg` lines (for a file the
/// package adds: its code must be the same code in the same order).
fn code_order(text: Option<&[u8]>) -> Vec<String> {
    code_lines("x.rs", text).into_iter().filter(|l| !l.starts_with("#[cfg(")).collect()
}

/// A file's lines as [`same_code_lines`] weighs them.
fn code_lines(path: &str, text: Option<&[u8]>) -> Vec<String> {
    let Some(t) = text else { return vec![] };
    let toml = path.ends_with(".toml");
    String::from_utf8_lossy(t)
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty() && !l.starts_with("//") && !(toml && l.starts_with('#')))
        .map(|l| any_list(&l.replace("#![cfg(", "#[cfg(")))
        .collect()
}

/// `l` with every `any(...)` whose items are all `feature = "..."` read as `any(...)`.
fn any_list(l: &str) -> String {
    let mut out = String::new();
    let mut rest = l;
    while let Some(i) = rest.find("any(") {
        let (head, tail) = rest.split_at(i + 4);
        out.push_str(head);
        let close = tail.find(')').unwrap_or(tail.len());
        let inner = &tail[..close];
        let only_features = !inner.trim().is_empty()
            && !inner.contains('(')
            && inner.split(',').map(str::trim).filter(|s| !s.is_empty()).all(|s| s.strip_prefix("feature").map(str::trim_start).and_then(|s| s.strip_prefix('=')).map(str::trim).is_some_and(|v| v.len() >= 2 && v.starts_with('"') && v.ends_with('"')));
        if only_features {
            out.push_str("...");
            rest = &tail[close..];
        } else {
            rest = tail;
        }
    }
    out.push_str(rest);
    out
}

/// [`same_round`]'s record: the block's `local` entry keeps its round, round
/// commit, source and score and takes the package's version id and content
/// hash, with `repacked: { from, last, at }` (`from` the first id the round was
/// recorded under, kept through every later re-pack; `last` the id just
/// before; each `{ version, content_hash }`) (and
/// Evani.app's stars, when `--server-score` gives them, as an import does). Nothing else
/// changes: no code file, no `adopted`, no version history. One commit
/// `Record: <block> round ... is version <id> (the same round packed again; ...)`
/// through the folds' own lock, worktree, check and compare-and-swap.
#[allow(clippy::too_many_arguments)]
fn record_same_round(j: &Job, o: &PackageOpts, pkg: &crate::commons::Package, block: &str, block_id: &Value, version: &str, what: &str, same: &Value) -> Result<(Outcome, String), Outcome> {
    let Job { wt, main, main_dir, .. } = *j;
    j.open()?;
    let when = o.when.clone().unwrap_or_else(|| crate::model_import::iso_utc(SystemTime::now()));
    let cat_file = wt.join(CATALOG);
    let mut cat: Value = std::fs::read_to_string(&cat_file).map_err(|e| error(format!("{CATALOG}: {e}"))).and_then(|t| serde_json::from_str(&t).map_err(|e| error(format!("{CATALOG}: {e}"))))?;
    let ids = Ids::at(wt);
    crate::commons_ids::retire_aliases(&mut cat, &ids, block, &when, crate::commons_ids::WHY);
    let mut entry = cat["local"][block].clone();
    if !entry.is_object() {
        return Err(error(format!("{CATALOG} has no local record of {block} to record the version on")));
    }
    entry["version"] = json!(version);
    entry["content_hash"] = json!(pkg.content_hash);
    // `from` stays the first id the round was recorded under (the fold's), however often it is packed again;
    // `last` is the id just before this one.
    let mut first = if entry["repacked"]["from"].is_object() { entry["repacked"]["from"].clone() } else { same["was"].clone() };
    // The code proof (2026-12-07, `commons recorded-from`): each id's code hashed with the
    // fold's own normalisation, the new id's from this package, an earlier id's from its own
    // package when it is still there, else from the round's code at the recorded commit.
    let code = record_code(j.root, o, pkg, block, same, &first);
    if first["code_hash"].is_null() {
        first["code_hash"] = code["from"].clone();
    }
    let mut last = same["was"].clone();
    last["code_hash"] = code["last"].clone();
    entry["repacked"] = json!({ "from": first, "last": last, "at": when, "code_hash": code["new"], "code_norm": crate::commons_recorded::CODE_NORM });
    // Evani.app's score of the version, when given, as a plain import records it (so running it again is `already`).
    if let Some(s) = o.server_score {
        if !entry["score"].is_object() {
            entry["score"] = json!({});
        }
        entry["score"]["stars"] = json!(s);
    }
    cat["local"][block] = entry;
    let text = serde_json::to_string_pretty(&cat).map_err(|e| error(e.to_string()))?;
    std::fs::write(&cat_file, format!("{text}\n")).map_err(|e| error(format!("{}: {e}", cat_file.display())))?;
    let rc = same["round_commit"].as_str().unwrap_or("");
    let was = same["was"]["version"].as_str().unwrap_or("?");
    let round = same["round"].as_str().map_or_else(|| format!("commit {}", short(rc)), str::to_string);
    // Packed before the round merged the main branch again: say where, and that only merges came after.
    let before = same["packed_at"].as_str().map_or_else(String::new, |at| {
        format!(" (packed at the round's earlier commit {}, before its {} merge(s) of the main branch; its own change is the same)", short(at), same["merges"].as_u64().unwrap_or(0))
    });
    j.log(&format!(
        "\n## Record: {block} round {round} is version {version} ({})\n\n- record: {block} is version {version} ({}), the same round as the recorded {was} (round commit {}), packed again{before}; no file changed. Written by `cargo xtask commons fold --package`.\n",
        when.get(..10).unwrap_or(&when),
        pkg.content_hash,
        short(rc),
    ))?;
    git_ok(wt, &["add", "--", CATALOG, DECISIONS])?;
    let msg = format!("Record: {block} round {round} is version {version} (the same round packed again; was {was}; cargo xtask commons fold --package)");
    let new = j.commit(what, "the record alone changed: fix the main branch's check first", &msg)?;
    let (files, on_main) = j.land(&new, what)?;
    let proof = json!({
        "block": block, "block_id": block_id, "version": version, "content_hash": pkg.content_hash, "source": cat["local"][block]["source"],
        "same_round": true, "round": same["round"], "round_commit": rc, "was": same["was"], "packed_at": same["packed_at"], "merges": same["merges"],
        "main": main, "commit": new, "recorded": new, "checkout": slash(main_dir),
        "written": 0, "merged": [], "files": files, "checked": o.check,
        "main_checkout": checkout_words(on_main),
        "code": { "norm": crate::commons_recorded::CODE_NORM, "new": code["new"], "last": code["last"], "from": code["from"], "match": code["match"] },
    });
    let text = format!("commons fold: {what} is the same round as the recorded {was}, packed again: recorded on {main} at {}; no code file written{}", short(&new), check_words(o.check));
    Ok((Outcome::Done(proof), text))
}

/// [`record_same_round`]'s code proof: `{ new, last, from, match }`, each a
/// `sha256:` of the id's code as [`same_code_lines`] weighs it (null when it
/// can't be read); `match` when all three are read and equal. The packages are
/// looked for beside the given one and in the project's package folders.
fn record_code(root: &Path, o: &PackageOpts, pkg: &crate::commons::Package, block: &str, same: &Value, first: &Value) -> Value {
    let mut dirs: Vec<PathBuf> = o.package.parent().map(Path::to_path_buf).into_iter().collect();
    dirs.extend(crate::commons_recorded::default_dirs(root));
    let engine = pkg.manifest["engine"]["commit"].as_str();
    let recorded = same["round_commit"].as_str();
    let new = crate::commons_recorded::package_code_hash(pkg);
    let old = |was: &Value| crate::commons_recorded::old_code(root, &dirs, block, was, engine, recorded)["code_hash"].clone();
    let last = old(&same["was"]);
    let from = if first["code_hash"].is_string() {
        first["code_hash"].clone()
    } else if first["version"] == same["was"]["version"] {
        last.clone()
    } else {
        old(first)
    };
    let matched = new.is_some() && last.as_str() == new.as_deref() && from.as_str() == new.as_deref();
    json!({ "new": new, "last": last, "from": from, "match": matched })
}

// ---------- why it does or doesn't adopt (E-12) ----------

/// Where a downloaded version is weighed: the main branch at its tip.
struct Place<'a> {
    root: &'a Path,
    ids: &'a Ids,
    main_dir: &'a Path,
    main: &'a str,
    old: &'a str,
    block: &'a str,
    /// `catalog/procedural/commons.json` at the tip (Null when there is none).
    cat: Value,
}

/// The folders whose `.rs` files are one block's own: the procedural library's
/// sources and the dev scene's (one file per asset). Every other path a package
/// may carry (an engine crate's file, a shader, a Cargo.toml, the library's
/// catalogue) is shared by its nature.
const OWN_FOLDERS: &[&str] = &["crates/evani-procedural-lib/src/", "examples/proc-field/kits/evani-kit-proc-field/src/"];
/// Files that hold a crate together, whatever folder they are in.
const STRUCTURAL: &[&str] = &["Cargo.toml", "lib.rs", "mod.rs", "main.rs", "build.rs"];
/// At most this many users are named per file.
const MAX_USERS: usize = 20;

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Could `path` be one block's own file by its place: a `.rs` file directly in
/// one of [`OWN_FOLDERS`], not [`STRUCTURAL`]?
pub(crate) fn in_own_folder(path: &str) -> bool {
    let name = file_name(path);
    OWN_FOLDERS.iter().any(|f| path.strip_prefix(*f).is_some_and(|rest| !rest.contains('/'))) && name.ends_with(".rs") && !STRUCTURAL.contains(&name)
}

/// `commons own-copy` (commons_own.rs): why `path` is not a block's own file at
/// `tip` by the rule explain's `owned` uses (a `.rs` file directly in one of
/// [`OWN_FOLDERS`], not [`STRUCTURAL`], with no other user: [`users`]); None
/// when it is. Read only; explain itself is unchanged.
pub(crate) fn not_own_file(root: &Path, ids: &Ids, main_dir: &Path, main: &str, tip: &str, block: &str, path: &str) -> Option<String> {
    if !in_own_folder(path) {
        return Some(format!("{path} is not a block's own file: a block owns only .rs files directly in {}, never a crate root, a manifest or another crate's file", OWN_FOLDERS.join(" or ")));
    }
    let recorded: Option<Value> = crate::commons::git_show_pub(root, tip, CATALOG).and_then(|b| serde_json::from_slice(&b).ok());
    let cat = recorded.map(|c| crate::commons_ids::canonical_store(&c, ids, "", crate::commons_ids::WHY).0).unwrap_or_default();
    let block = ids.block(block);
    let place = Place { root, ids, main_dir, main, old: tip, block: &block, cat };
    let u = users(&place, path);
    (!u.is_empty()).then(|| format!("{path} is shared: {}", u.iter().map(|x| format!("{} ({})", x["name"].as_str().unwrap_or("?"), x["why"].as_str().unwrap_or("?"))).collect::<Vec<_>>().join("; ")))
}

/// `git grep -l` at a commit: the matching paths (without the `<commit>:` prefix).
fn grep_at(root: &Path, commit: &str, pattern: &str, spec: &str) -> Vec<String> {
    match git_run(root, &["grep", "-l", "-E", pattern, commit, "--", spec]) {
        Ok((true, out, _)) => out.lines().map(|l| l.strip_prefix(&format!("{commit}:")).unwrap_or(l).to_string()).collect(),
        _ => vec![],
    }
}

/// Who else uses a file at the main branch's tip (E-12): other blocks the
/// project's record or the main line's Fold/Import commits name for it, the
/// crates that depend on the engine crate it is in, the library files that call
/// into it, and whether it holds a crate together. Empty: it is this block's own.
fn users(p: &Place, path: &str) -> Vec<Value> {
    let mut out = vec![];
    let name = file_name(path);
    if STRUCTURAL.contains(&name) || path.starts_with("catalog/") {
        out.push(json!({ "kind": "structural", "name": path, "why": "it holds a crate or the library together, so every block in it uses it" }));
    }
    // Other blocks: the importer's records (current and history), then the main line's generated commits.
    let mut blocks = std::collections::BTreeSet::new();
    let lists = |v: &Value| v["files"].as_array().is_some_and(|f| f.iter().any(|x| x.as_str() == Some(path)));
    if let Some(a) = p.cat["adopted"].as_object() {
        blocks.extend(a.iter().filter(|(k, v)| !p.ids.same(k, p.block) && lists(v)).map(|(k, _)| k.clone()));
    }
    if let Some(vs) = p.cat["versions"].as_object() {
        for (k, v) in vs.iter().filter(|(k, _)| !p.ids.same(k, p.block)) {
            if v["history"].as_array().is_some_and(|h| h.iter().any(|e| lists(&e["adopted"]) || lists(e))) {
                blocks.insert(k.clone());
            }
        }
    }
    if let Ok((true, log, _)) = git_run(p.root, &["log", "--format=%s", p.old, "--", path]) {
        for s in log.lines() {
            let b = s.strip_prefix("Fold: ").or_else(|| s.strip_prefix("Import: ")).and_then(|r| r.split_whitespace().next());
            if let Some(b) = b.filter(|b| b.contains('@') && !p.ids.same(b, p.block)) {
                blocks.insert(p.ids.block(b));
            }
        }
    }
    out.extend(blocks.into_iter().map(|b| json!({ "kind": "block", "name": b, "why": "its record or a fold of it changed this file" })));
    match OWN_FOLDERS.iter().find(|f| path.strip_prefix(**f).is_some_and(|rest| !rest.contains('/'))) {
        Some(folder) if !STRUCTURAL.contains(&name) => {
            // A block's own file: shared only when another file of the library calls into it.
            if let Some(stem) = name.strip_suffix(".rs") {
                let calls = grep_at(p.root, p.old, &format!("(^|[^A-Za-z0-9_]){stem}::"), folder);
                out.extend(
                    calls
                        .into_iter()
                        .filter(|f| f != path && !STRUCTURAL.contains(&file_name(f)))
                        .map(|f| json!({ "kind": "file", "name": f, "why": format!("it calls into {name}") })),
                );
            }
        }
        Some(_) => {}
        None => {
            // An engine crate's file (a shader, a module): the crate is everyone's who depends on it.
            let mut parts = path.split('/');
            let krate = match (parts.next(), parts.next()) {
                (Some("crates"), Some(c)) => Some(c.to_string()),
                _ => None,
            };
            let mut named = false;
            if let Some(c) = krate.as_deref() {
                let own_toml = format!("crates/{c}/Cargo.toml");
                for t in grep_at(p.root, p.old, &format!("^[[:space:]]*{c}[[:space:]]*(=|\\.)"), "*Cargo.toml").into_iter().filter(|t| *t != own_toml && t != "Cargo.toml") {
                    let dir = t.strip_suffix("/Cargo.toml").unwrap_or(&t).to_string();
                    out.push(json!({ "kind": "crate", "name": dir, "why": format!("it depends on {c}") }));
                    named = true;
                }
            }
            if !named && out.is_empty() {
                let c = krate.unwrap_or_else(|| path.split('/').take(2).collect::<Vec<_>>().join("/"));
                out.push(json!({ "kind": "crate", "name": c, "why": "an engine file outside the block's own folders" }));
            }
        }
    }
    out.truncate(MAX_USERS);
    out
}

/// The last main-line commit that touched a file: `{commit, at, subject}`, or Null.
fn last_commit(p: &Place, path: &str) -> Value {
    match git_run(p.root, &["log", "-1", "--format=%H%x1f%cI%x1f%s", p.old, "--", path]) {
        Ok((true, out, _)) if !out.is_empty() => {
            let mut f = out.splitn(3, '\u{1f}');
            json!({ "commit": f.next(), "at": f.next(), "subject": f.next() })
        }
        _ => Value::Null,
    }
}

/// The main checkout's uncommitted paths, when it is on the main branch (else none:
/// its files are not the main branch's).
fn dirty_on_main(p: &Place) -> Result<Vec<String>, Outcome> {
    let on_main = git_run(p.main_dir, &["symbolic-ref", "--quiet", "--short", "HEAD"])?.1 == p.main;
    if on_main { uncommitted(p.main_dir) } else { Ok(vec![]) }
}

fn is_dirty(dirty: &[String], path: &str) -> bool {
    dirty.iter().any(|d| d == path || (d.ends_with('/') && path.starts_with(d.as_str())))
}

/// What `--over-local` replaces: the files whose own copy is neither the
/// version's base nor the version (a conflict, or a clean merge it doesn't make).
fn replaces(state: &str) -> bool {
    state == "conflict" || state == "merges"
}

fn file_states(p: &Place, pkg: &crate::commons::Package) -> Result<Vec<crate::commons::FileState>, Outcome> {
    crate::commons::file_states_at(p.root, p.old, pkg).map_err(|w| Outcome::from_words(Cmd::Import, &w))
}

/// `commons fold --package <folder> --explain`: why the version would or
/// wouldn't adopt into the main branch, file by file. Read only.
fn explain(p: &Place, pkg: &crate::commons::Package, version: &str, trial: Option<crate::commons_trial::Trial>) -> Result<(Outcome, String), Outcome> {
    let states = file_states(p, pkg)?;
    let dirty = dirty_on_main(p)?;
    let engine = pkg.manifest["engine"]["commit"].as_str().unwrap_or("").to_string();
    let known = !engine.is_empty() && git_s(p.root, &["rev-parse", "--verify", "--quiet", &format!("{engine}^{{commit}}")]).is_ok();
    let on_main_line = known && is_ancestor(p.root, &engine, p.old) == Some(true);
    let (mut files, mut conflicts, mut merges, mut shared, mut blocked) = (vec![], vec![], vec![], vec![], vec![]);
    for s in &states {
        let users = users(p, &s.path);
        let last = last_commit(p, &s.path);
        let unsaved = is_dirty(&dirty, &s.path);
        if s.state == "conflict" {
            conflicts.push(s.path.clone());
        }
        if s.state == "merges" {
            merges.push(s.path.clone());
        }
        if replaces(s.state) && !users.is_empty() {
            shared.push(s.path.clone());
        }
        if unsaved {
            blocked.push(s.path.clone());
        }
        files.push(json!({
            "path": s.path, "state": s.state, "why": s.why,
            "committed": !last.is_null(), "uncommitted": unsaved, "last_commit": last,
            "owned": users.is_empty(), "shared_with": users,
        }));
    }
    let e = &p.cat["local"][p.block];
    let already = e["content_hash"].as_str() == Some(pkg.content_hash.as_str()) && e["version"].as_str() == Some(version);
    let replaced: Vec<&String> = conflicts.iter().chain(merges.iter()).collect();
    // The same round as the block's record, packed again: a plain adopt records its id and writes no file.
    let same = if already { None } else { same_round(p, pkg) };
    let words = if already {
        format!("{} {version} is already this project's local version; nothing to adopt", p.block)
    } else if let Some(s) = &same {
        format!(
            "{} {version} is the same round as the recorded {} (round commit {}), packed again: a plain adopt records its id on {} and writes no file",
            p.block,
            s["was"]["version"].as_str().unwrap_or("?"),
            short(s["round_commit"].as_str().unwrap_or("")),
            p.main
        )
    } else if conflicts.is_empty() {
        format!("{} {version} adopts into {} as it is ({} file(s); {} merged with this project's own changes)", p.block, p.main, states.len(), merges.len())
    } else {
        format!(
            "{} {version} does not adopt into {}: this project's own copy of {} differs where the version changes it (the version was made on engine {}). --over-local would take the version over {} file(s){}{}",
            p.block,
            p.main,
            conflicts.join(", "),
            short(&engine),
            replaced.len(),
            if shared.is_empty() { String::new() } else { format!("; {} of them other blocks or crates use, so it needs --shared", shared.len()) },
            if blocked.is_empty() { String::new() } else { format!("; refused while {} has uncommitted changes", blocked.join(", ")) },
        )
    };
    // What taking it over this copy would break: read from git (static), then, with --trial, built.
    let over = crate::commons::over_local_files_at(p.root, p.old, pkg).map_err(|w| Outcome::from_words(Cmd::Import, &w))?;
    let ctx = crate::commons_breaks::Ctx { root: p.root, tip: p.old, ids: p.ids, block: p.block };
    let found = crate::commons_breaks::find(&ctx, &over);
    let mut breaks: Vec<Value> = found.breaks.iter().map(crate::commons_breaks::Break::to_json).collect();
    let tried = trial.map(|t| {
        let (v, b) = crate::commons_trial::run(p.root, p.old, &t);
        breaks.extend(b.iter().map(crate::commons_breaks::Break::to_json));
        v
    });
    let break_words = crate::commons_breaks::words(&breaks, tried.as_ref());
    let proof = json!({
        "explain": true, "block": p.block, "version": version, "content_hash": pkg.content_hash,
        "main": p.main, "at": p.old, "checkout": slash(p.main_dir),
        "already_adopted": already, "adoptable": conflicts.is_empty() || same.is_some(), "same_round": same,
        "engine": { "package_commit": engine, "known_here": known, "on_main_line": on_main_line },
        "files": files, "conflicts": conflicts, "merges": merges, "shared": shared, "uncommitted": blocked,
        "over_local": {
            "replaces": replaced, "needs_shared": !shared.is_empty(), "blocked_by_uncommitted": !blocked.is_empty(),
            "possible": !replaced.is_empty() && blocked.is_empty(), "replaced_commit": p.old,
            "breaks": breaks, "clean": breaks.is_empty(), "checked": if tried.is_some() { "static+trial" } else { "static" },
            "words": break_words, "history": found.history, "trial": tried,
        },
        "words": words,
    });
    Ok((Outcome::Done(proof), format!("commons fold --explain: {words}")))
}

/// `--over-local`'s guards, before the lock: no file of the package has
/// uncommitted changes in the main checkout, and a replaced copy that other
/// blocks or crates use is replaced only with `--shared`. Answers what it will
/// replace: `{path, state, last_commit, shared_with}` per file.
fn over_local_guards(p: &Place, pkg: &crate::commons::Package, shared_ok: bool, what: &str) -> Result<Vec<Value>, Outcome> {
    let states = file_states(p, pkg)?;
    let dirty = dirty_on_main(p)?;
    let unsaved: Vec<&str> = states.iter().map(|s| s.path.as_str()).filter(|f| is_dirty(&dirty, f)).collect();
    if !unsaved.is_empty() {
        return Err(Outcome::no(
            "local-uncommitted",
            format!("{what} can't be taken over this project's copy: {} has uncommitted changes in the main checkout. Commit them or put them aside first, so the copy it replaces can be brought back from git. Nothing was changed", unsaved.join(", ")),
        ));
    }
    let mut out = vec![];
    let mut refuse = vec![];
    for s in states.iter().filter(|s| replaces(s.state)) {
        let users = users(p, &s.path);
        if !users.is_empty() && !shared_ok {
            let names: Vec<&str> = users.iter().filter_map(|u| u["name"].as_str()).collect();
            refuse.push(format!("{} (also used by {})", s.path, names.join(", ")));
        }
        out.push(json!({ "path": s.path, "state": s.state, "why": s.why, "last_commit": last_commit(p, &s.path), "shared_with": users }));
    }
    if !refuse.is_empty() {
        return Err(Outcome::no(
            "shared-file",
            format!("{what} would replace this project's own copy of a file other blocks or crates use: {}. Nothing was changed. Taking it over could change those too: --explain lists them; pass --shared to take it over anyway", refuse.join("; ")),
        ));
    }
    Ok(out)
}

fn import_and_move(j: &Job, o: &PackageOpts, pkg: &crate::commons::Package, block: &str, version: &str, what: &str, taken: Option<&[Value]>) -> Result<(Outcome, String), Outcome> {
    let Job { wt, main_dir, main, old, .. } = *j;
    j.open()?;
    // 3. The import, in the fold's worktree: every file planned first, a conflict and nothing is written.
    let when = o.when.clone().unwrap_or_else(|| crate::model_import::iso_utc(SystemTime::now()));
    let over = taken.is_some();
    let io = crate::commons::ImportOpts { root: wt.to_path_buf(), dry_run: false, server_score: o.server_score, version_id: o.version_id.clone(), check: false, when: Some(when.clone()), over_local: over };
    let hint = if over { String::new() } else { format!(" `cargo xtask commons fold --package {} --explain` says why, file by file; `--over-local` takes the version over this copy", o.package.display()) };
    let r = crate::commons::import(&o.package, &io, &|_: &Path| 0).map_err(|words| Outcome::from_words(Cmd::Import, &format!("{words} (the project's copy is {main}'s).{hint}")))?;
    let stars = o.server_score.or(pkg.score()).map_or("?".to_string(), |s| format!("{s}"));
    let engine = pkg.manifest["engine"]["commit"].as_str().map_or("?", short).to_string();
    let replaced_line = if over && !r.taken.is_empty() {
        format!(
            " It replaced this project's own copy of {} (as it was at {}: `git checkout {} -- <file>` brings a copy back).",
            r.taken.join(", "),
            short(old),
            short(old)
        )
    } else {
        String::new()
    };
    j.log(&format!(
        "\n## Import{}: {block} version {version}, {stars} stars ({})\n\n- import: {block} version {version}, score {stars} ({}, made on engine {engine}; {} file(s) written, {} merged with this project's own changes).{replaced_line} Written by `cargo xtask commons fold --package{}`.\n",
        if over { " over the local copy" } else { "" },
        when.get(..10).unwrap_or(&when),
        pkg.content_hash,
        r.written.len(),
        r.merged.len(),
        if over { " --over-local" } else { "" },
    ))?;
    // What the import wrote, by name (never the earlier copies it keeps under `.evani` for a rollback).
    let mut add = vec!["add", "-A", "--", "catalog/procedural", DECISIONS];
    add.extend(r.written.iter().map(String::as_str));
    git_ok(wt, &add)?;
    let fix = "the version does not pass this project's check on this engine: update the engine, or leave the version out";
    let msg = if over {
        format!("Import over the local copy: {block} version {version}, {stars} stars (replaces {} from {}; cargo xtask commons fold --package --over-local)", if r.taken.is_empty() { "nothing".to_string() } else { r.taken.join(", ") }, short(old))
    } else {
        format!("Import: {block} version {version}, {stars} stars (cargo xtask commons fold --package)")
    };
    let new = j.commit(what, fix, &msg)?;
    let (files, on_main) = j.land(&new, what)?;
    // The earlier copies belong to the project, not to the fold's worktree.
    let kept = Path::new(".evani").join("commons").join("registry").join(block).join(version);
    let (from, to) = (wt.join(&kept), main_dir.join(&kept));
    if from.is_dir() && !to.exists() {
        if let Some(d) = to.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::rename(&from, &to);
    }
    let mut proof = json!({
        "block": block, "version": version, "content_hash": pkg.content_hash, "source": "import",
        "main": main, "commit": new, "recorded": new, "checkout": slash(main_dir),
        "written": r.written.len(), "merged": r.merged, "files": files, "checked": o.check,
        "main_checkout": checkout_words(on_main),
    });
    if let Some(t) = taken {
        proof["over_local"] = json!(true);
        proof["replaced"] = json!(old);
        proof["taken"] = json!(t);
        proof["engine"] = json!(pkg.manifest["engine"]["commit"]);
    }
    let text = format!(
        "commons fold: {what} imported into {main} at {}{}; {} file(s) written, {files} changed{}",
        short(&new),
        if over { format!(" over the local copy (replaced from {})", short(old)) } else { String::new() },
        r.written.len(),
        check_words(o.check)
    );
    Ok((Outcome::Done(proof), text))
}

// ---------- one name per block: the records' migration ----------

pub const MIGRATE_USAGE: &str = "commons ids migrate [--dry-run] [--main <branch>] [--no-check] [--json]  |  commons ids --resolve <asset or block> [--json]";

pub struct MigrateOpts {
    pub root: PathBuf,
    pub main: Option<String>,
    pub dry_run: bool,
    pub check: bool,
    /// The migration's time (tests pin it; default: now).
    pub when: Option<String>,
}

/// `cargo xtask commons ids migrate`: the main branch's record
/// (`catalog/procedural/commons.json`) brought to one name per block
/// ([`crate::commons_ids::canonical_store`]): every block under its long id, a
/// block recorded under both of its names keeping its better-ranked record as
/// current and the other, whole, in `merged`. `--dry-run` only says what it
/// would change. A real run is a fold's: the folds' one lock, their worktree at
/// the main branch, one commit, the branch moved by compare-and-swap. Run twice,
/// it answers `already`.
pub fn migrate(o: &MigrateOpts, check: &dyn Fn(&Path) -> i32) -> (Outcome, String) {
    match migrate_inner(o, check) {
        Ok(done) => done,
        Err(no) => (no, String::new()),
    }
}

fn migration_of(root: &Path, at: &str, when: &str) -> Result<(Value, Value, Vec<Value>), Outcome> {
    let before: Value = match crate::commons::git_show_pub(root, at, CATALOG) {
        Some(b) => serde_json::from_slice(&b).map_err(|e| error(format!("{CATALOG} at {}: {e}", short(at))))?,
        None => Value::Null,
    };
    let ids = Ids::at_commit(root, at);
    let (after, changes) = crate::commons_ids::canonical_store(&before, &ids, when, crate::commons_ids::WHY);
    Ok((before, after, changes))
}

fn change_words(changes: &[Value]) -> String {
    changes
        .iter()
        .map(|c| match c["action"].as_str() {
            Some("renamed") => format!("{} {} -> {} ({})", c["table"].as_str().unwrap_or("?"), c["from"].as_str().unwrap_or("?"), c["to"].as_str().unwrap_or("?"), c["version"].as_str().unwrap_or("-")),
            _ => format!(
                "{} {} ({}) merged into {} (current {})",
                c["table"].as_str().unwrap_or("?"),
                c["from"].as_str().unwrap_or("?"),
                c["version"].as_str().unwrap_or("-"),
                c["into"].as_str().unwrap_or("?"),
                c["current"].as_str().unwrap_or("-")
            ),
        })
        .collect::<Vec<_>>()
        .join("; ")
}

fn migrate_inner(o: &MigrateOpts, check: &dyn Fn(&Path) -> i32) -> Result<(Outcome, String), Outcome> {
    let root = &o.root;
    let (main_dir, main) = main_checkout(root, o.main.as_deref())?;
    let main_ref = format!("refs/heads/{main}");
    let tip = || git_s(root, &["rev-parse", "--verify", "--quiet", &main_ref]).map_err(|_| Outcome::no("bad-arguments", format!("this project has no branch `{main}`")));
    let when = o.when.clone().unwrap_or_else(|| crate::model_import::iso_utc(SystemTime::now()));
    let first = tip()?;
    let (before, after, changes) = migration_of(root, &first, &when)?;
    let keys = |v: &Value| v["local"].as_object().map(|m| m.keys().cloned().collect::<Vec<_>>()).unwrap_or_default();
    if changes.is_empty() {
        let proof = json!({ "main": main, "at": first, "changes": [], "dry_run": o.dry_run, "local": keys(&before) });
        return Ok((Outcome::Already(proof), format!("commons ids migrate: {main}'s record has one name per block already; nothing to do")));
    }
    if o.dry_run {
        let proof = json!({ "main": main, "at": first, "changes": changes, "dry_run": true, "before": { "local": keys(&before) }, "after": { "local": keys(&after), "merged": after["merged"] } });
        return Ok((Outcome::Done(proof), format!("commons ids migrate --dry-run: {} change(s) at {} ({}); nothing written", changes.len(), short(&first), change_words(&changes))));
    }
    let lock = Lock::take(&main_dir, "records-migration")?;
    let wt = main_dir.join(FOLD_WORKTREE);
    let res = undo_dead_fold(&main_dir).and_then(|()| {
        // The branch as it is now, under the lock: what is migrated.
        let old = tip()?;
        let (_, after, changes) = migration_of(root, &old, &when)?;
        let job = Job { root, do_check: o.check, check, lock: &lock, wt: &wt, main_dir: &main_dir, main: &main, old: &old };
        if changes.is_empty() {
            return Ok((Outcome::Already(json!({ "main": main, "at": old, "changes": [] })), format!("commons ids migrate: {main}'s record has one name per block already; nothing to do")));
        }
        job.open()?;
        let text = serde_json::to_string_pretty(&after).map_err(|e| error(e.to_string()))?;
        let file = wt.join(CATALOG);
        std::fs::write(&file, format!("{text}\n")).map_err(|e| error(format!("{}: {e}", file.display())))?;
        let words = change_words(&changes);
        job.log(&format!(
            "\n## Records: one name per block ({})\n\n- records: {words}. A catalogue material's block is recorded under its long catalogue id; its short library id is an alias. A block recorded under both keeps its better-scored record as current; the other is kept whole in `merged`. Written by `cargo xtask commons ids migrate`.\n",
            when.get(..10).unwrap_or(&when)
        ))?;
        git_ok(&wt, &["add", "--", CATALOG, DECISIONS])?;
        let new = job.commit("the records' migration", "the migration changes only catalog/procedural/commons.json and DECISIONS.md: fix the main branch's check first", "Records: one name per block (cargo xtask commons ids migrate)")?;
        let (files, on_main) = job.land(&new, "the records' migration")?;
        let proof = json!({
            "main": main, "commit": new, "replaced": old, "changes": changes, "dry_run": false, "files": files,
            "checked": o.check, "main_checkout": checkout_words(on_main), "local": keys(&after),
        });
        Ok((Outcome::Done(proof), format!("commons ids migrate: {} change(s) recorded on {main} at {} ({words}){}", changes.len(), short(&new), check_words(o.check))))
    });
    remove_worktree(root, &wt);
    drop(lock);
    res
}

/// `cargo xtask commons ids ...`: the answer and the words for a person.
pub fn run_ids(root: &Path, rest: &[String]) -> (Outcome, String) {
    let has = |k: &str| rest.iter().any(|a| a == k);
    let opt = |k: &str| rest.iter().position(|a| a == k).and_then(|i| rest.get(i + 1)).filter(|v| !v.starts_with("--")).cloned();
    if let Some(given) = opt("--resolve") {
        let v = Ids::at(root).resolve(&given);
        let text = format!("commons ids: {given} is {} (library feature {})", v["canonical"].as_str().unwrap_or(&given), v["feature"].as_str().unwrap_or(&given));
        return (Outcome::Done(v), text);
    }
    if rest.first().map(String::as_str) == Some("migrate") {
        let o = MigrateOpts { root: root.to_path_buf(), main: opt("--main"), dry_run: has("--dry-run"), check: !has("--no-check"), when: None };
        return migrate(&o, &crate::commons::run_check);
    }
    (Outcome::no("bad-arguments", format!("usage: cargo xtask {MIGRATE_USAGE}")), String::new())
}

/// The first argument that is an option this command doesn't know: `valued`
/// take the next argument as their value, `bare` stand alone.
pub(crate) fn unknown_flag(rest: &[String], valued: &[&str], bare: &[&str]) -> Option<String> {
    let mut skip = false;
    for a in rest {
        if skip {
            skip = false;
            continue;
        }
        if valued.contains(&a.as_str()) {
            skip = true;
        } else if a.starts_with("--") && !bare.contains(&a.as_str()) {
            return Some(a.clone());
        }
    }
    None
}

/// `cargo xtask commons fold ...`: the answer and the words for a person.
pub fn run(root: &Path, rest: &[String]) -> (Outcome, String) {
    let has = |k: &str| rest.iter().any(|a| a == k);
    let opt = |k: &str| rest.iter().position(|a| a == k).and_then(|i| rest.get(i + 1)).filter(|v| !v.starts_with("--")).cloned();
    let usage = || (Outcome::no("bad-arguments", format!("usage: cargo xtask {USAGE}")), String::new());
    // An option this command doesn't know is never ignored (a typo of --over-local would otherwise be a plain adopt).
    if let Some(f) = unknown_flag(rest, &["--round", "--package", "--server-score", "--version-id", "--main", "--trial-target"], &["--explain", "--over-local", "--shared", "--trial", "--no-check", "--json"]) {
        return (Outcome::no("unknown-flag", format!("commons fold doesn't know the option {f}: usage: cargo xtask {USAGE}")), String::new());
    }
    match (opt("--round"), opt("--package")) {
        (Some(_), None) if has("--explain") || has("--over-local") || has("--shared") || has("--trial") => {
            (Outcome::no("bad-arguments", "--explain, --over-local, --shared and --trial are for a downloaded version (--package), not a round"), String::new())
        }
        (Some(bundle), None) => {
            let o = FoldOpts { root: root.to_path_buf(), bundle: PathBuf::from(bundle), main: opt("--main"), check: !has("--no-check"), when: None, render_app: None };
            fold(&o, &crate::commons::run_check)
        }
        (None, Some(package)) => {
            let server_score = match opt("--server-score").map(|s| crate::commons::parse_score(&s)).transpose() {
                Ok(s) => s,
                Err(e) => return (Outcome::from_words(Cmd::Import, &e), String::new()),
            };
            if has("--shared") && !has("--over-local") {
                return (Outcome::no("bad-arguments", "--shared only goes with --over-local"), String::new());
            }
            let o = PackageOpts {
                main: opt("--main"),
                check: !has("--no-check"),
                server_score,
                version_id: opt("--version-id"),
                explain: has("--explain"),
                over_local: has("--over-local"),
                shared: has("--shared"),
                trial: has("--trial"),
                trial_target: opt("--trial-target").map(PathBuf::from),
                ..PackageOpts::new(root.to_path_buf(), PathBuf::from(package))
            };
            fold_package(&o, &crate::commons::run_check)
        }
        _ => usage(),
    }
}
