//! Tests for `cargo xtask tidy`. Each test builds its own throwaway git
//! repository and side worktrees in the system temp folder (never a real
//! helper's folder), then runs the command on it. "Old" is made by moving the
//! clock 30 days on (`later`), not by touching file times.

use super::*;
use std::time::Duration;

fn git_ok() -> bool {
    Command::new("git").arg("--version").output().is_ok_and(|o| o.status.success())
}

fn g(dir: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(o.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn write(p: &Path, text: &str) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn blob(p: &Path, kb: usize) {
    write(p, &"x".repeat(kb * 1024));
}

struct Fx {
    base: PathBuf,
    repo: PathBuf,
    side: PathBuf,
}

impl Drop for Fx {
    fn drop(&mut self) {
        // Test folders only; ignore what a program still holds.
        let _ = remove_tree_all(&self.base);
    }
}

fn fx(name: &str) -> Fx {
    let base = std::env::temp_dir().join(format!("evani-tidy-test-{name}-{}", std::process::id()));
    let _ = remove_tree_all(&base);
    let repo = base.join("repo");
    let side = base.join("side");
    fs::create_dir_all(&repo).unwrap();
    fs::create_dir_all(&side).unwrap();
    g(&repo, &["init", "-q", "-b", "main"]);
    write(&repo.join("a.txt"), "tracked\n");
    write(&repo.join("apps/game/main.rs"), "fn main() {}\n");
    write(&repo.join(".gitignore"), ".evani/\ntarget/\n");
    g(&repo, &["add", "-A"]);
    g(&repo, &["commit", "-q", "-m", "base"]);
    Fx { base, repo, side }
}

impl Fx {
    fn ctx(&self, later: bool) -> Ctx {
        let o = PublicOpts { roots: vec![self.side.clone()], ..PublicOpts::default() };
        let mut c = Ctx::new(&self.repo, &o).unwrap();
        if later {
            c.now = SystemTime::now() + Duration::from_secs(30 * 86400);
        }
        c
    }

    /// A side worktree on a new branch, with a build folder inside it.
    fn wt(&self, name: &str) -> PathBuf {
        let p = self.side.join(name);
        g(&self.repo, &["worktree", "add", "-q", &p.to_string_lossy(), "-b", &format!("work/{name}")]);
        blob(&p.join("target/debug/big.bin"), 100);
        p
    }

    /// A commit in the worktree that main does not have.
    fn commit_in(&self, wt: &Path) {
        write(&wt.join("new.txt"), "work\n");
        g(wt, &["add", "new.txt"]);
        g(wt, &["commit", "-q", "-m", "work"]);
    }

    fn run(&self, args: &[&str], later: bool) -> Report {
        let a: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let side = self.side.clone();
        run(&a, &self.repo, &move |c: &mut Ctx| {
            if !c.roots.iter().any(|r| same(r, &canon(&side))) {
                c.roots.push(canon(&side));
            }
            if later {
                c.now = SystemTime::now() + Duration::from_secs(30 * 86400);
            }
        })
    }

    fn branches(&self) -> String {
        g(&self.repo, &["branch", "--format=%(refname:short)"])
    }

    fn listed(&self) -> String {
        g(&self.repo, &["worktree", "list", "--porcelain"])
    }
}

fn text(r: &Report) -> String {
    r.lines.join("\n")
}

fn p(x: &Path) -> String {
    x.to_string_lossy().into_owned()
}

// ----------------------------------------------------------------- tidy worktree

#[test]
fn worktree_removes_merged_copy_and_prints_bytes_freed() {
    if !git_ok() {
        return;
    }
    let f = fx("merged");
    let w = f.wt("job1");
    // Its build and temp folders beside it, named by the convention.
    blob(&f.side.join("target-job1/x.bin"), 50);
    blob(&f.side.join("tmp-job1/y.bin"), 30);
    // A neighbour that must stay.
    let other = f.wt("job2");
    let r = f.run(&["worktree", &p(&w)], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    assert!(!w.exists(), "the worktree folder is gone");
    assert!(!f.side.join("target-job1").exists() && !f.side.join("tmp-job1").exists());
    assert!(other.join("target/debug/big.bin").exists(), "another worktree is untouched");
    assert!(!f.listed().contains("job1") && f.listed().contains("job2"));
    assert!(!f.branches().contains("work/job1") && f.branches().contains("work/job2"), "merged branch deleted, the other kept");
    let freed = text(&r).lines().find_map(|l| l.strip_prefix("tidy: freed ")).unwrap().to_string();
    let n: u64 = freed.split(' ').next().unwrap().parse().unwrap();
    assert!(n >= (100 + 50 + 30) * 1024, "freed {n}");
    assert!(freed.contains("bytes ("), "{freed}");
    assert_eq!(fs::read_to_string(f.repo.join("a.txt")).unwrap(), "tracked\n");
}

#[test]
fn worktree_dry_run_deletes_nothing_and_json_is_one_object() {
    if !git_ok() {
        return;
    }
    let f = fx("dry");
    let w = f.wt("job1");
    let r = f.run(&["worktree", &p(&w), "--dry-run", "--json"], true);
    assert_eq!(r.code, EXIT_OK);
    assert!(w.exists() && f.branches().contains("work/job1"));
    let v: Value = serde_json::from_str(&r.lines[0]).unwrap();
    assert_eq!(v["dry_run"], true);
    assert!(v["would_free_bytes"].as_u64().unwrap() >= 100 * 1024);
}

#[test]
fn worktree_by_branch_name_works() {
    if !git_ok() {
        return;
    }
    let f = fx("bybranch");
    let w = f.wt("job1");
    let r = f.run(&["worktree", "work/job1"], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    assert!(!w.exists());
}

#[test]
fn refuses_an_unmerged_branch_unless_abandoned() {
    if !git_ok() {
        return;
    }
    let f = fx("unmerged");
    let w = f.wt("job1");
    f.commit_in(&w);
    let r = f.run(&["worktree", &p(&w)], true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(text(&r).contains("not merged"), "{}", text(&r));
    assert!(w.join("new.txt").exists() && f.branches().contains("work/job1"), "nothing deleted");
    let r = f.run(&["worktree", &p(&w), "--abandoned"], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    assert!(!w.exists() && !f.branches().contains("work/job1"), "abandoned: folder and branch go");
}

#[test]
fn a_branch_merged_into_main_goes_and_its_commits_stay() {
    if !git_ok() {
        return;
    }
    let f = fx("merge-then-tidy");
    let w = f.wt("job1");
    f.commit_in(&w);
    g(&f.repo, &["merge", "-q", "--no-edit", "work/job1"]);
    let r = f.run(&["worktree", &p(&w)], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    assert!(f.repo.join("new.txt").exists(), "the merged work is in main");
    assert!(!f.branches().contains("work/job1"));
}

#[test]
fn refuses_uncommitted_and_untracked_files_unless_abandoned() {
    if !git_ok() {
        return;
    }
    let f = fx("dirty");
    let w = f.wt("job1");
    write(&w.join("a.txt"), "edited\n");
    let r = f.run(&["worktree", &p(&w)], true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(text(&r).contains("uncommitted"));
    g(&w, &["checkout", "--", "a.txt"]);
    write(&w.join("notes.md"), "mine\n");
    let r = f.run(&["worktree", &p(&w)], true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(w.join("notes.md").exists());
    let r = f.run(&["worktree", &p(&w), "--abandoned"], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
}

#[test]
fn refuses_a_recently_changed_copy_unless_force_recent() {
    if !git_ok() {
        return;
    }
    let f = fx("recent");
    let w = f.wt("job1");
    let r = f.run(&["worktree", &p(&w)], false);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(text(&r).contains("last 6 hours"), "{}", text(&r));
    assert!(w.exists());
    // A recent build folder beside it counts too.
    let r = f.run(&["worktree", &p(&w), "--force-recent"], false);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    assert!(!w.exists());
}

#[test]
fn a_recent_extra_folder_also_refuses() {
    if !git_ok() {
        return;
    }
    let f = fx("recent-extra");
    let w = f.wt("job1");
    blob(&f.side.join("target-job1/x.bin"), 10);
    // Old worktree, but the build folder is recent: the later "now" is applied to both,
    // so check with the real clock on a folder that is only just made.
    let ctx = f.ctx(false);
    let e = plan_worktree(&ctx, &p(&w), Policy { force_recent: true, ..Policy::default() }, &[]).unwrap();
    assert_eq!(e.extras.len(), 1, "force-recent lets it through");
    match plan_worktree(&ctx, &p(&w), Policy::default(), &[]) {
        Err(Fail::Refused(m)) => assert!(m.contains("6 hours"), "{m}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn refuses_an_in_use_marker_and_the_in_use_list() {
    if !git_ok() {
        return;
    }
    let f = fx("inuse");
    let w = f.wt("job1");
    write(&w.join(IN_USE_MARKER), "");
    let r = f.run(&["worktree", &p(&w)], true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(text(&r).contains("in use"), "{}", text(&r));
    assert!(w.exists());
    fs::remove_file(w.join(IN_USE_MARKER)).unwrap();
    // A thread-owned list names it by folder, branch or path.
    for line in ["job1", "work/job1", &p(&w)] {
        write(&f.repo.join(IN_USE_FILE), &format!("# running helpers\n{line}\n"));
        let r = f.run(&["worktree", &p(&w)], true);
        assert_eq!(r.code, EXIT_REFUSED, "{line}: {}", text(&r));
        assert!(w.exists());
    }
    fs::remove_file(f.repo.join(IN_USE_FILE)).unwrap();
    assert_eq!(f.run(&["worktree", &p(&w)], true).code, EXIT_OK);
}

#[test]
fn refuses_a_locked_worktree_and_the_main_checkout() {
    if !git_ok() {
        return;
    }
    let f = fx("locked");
    let w = f.wt("job1");
    g(&f.repo, &["worktree", "lock", &p(&w)]);
    let r = f.run(&["worktree", &p(&w)], true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(text(&r).contains("locked") && w.exists());
    let r = f.run(&["worktree", &p(&f.repo)], true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(text(&r).contains("main checkout"), "{}", text(&r));
    let r = f.run(&["worktree", "main"], true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(f.repo.join("a.txt").exists());
}

#[test]
fn refuses_paths_outside_the_repo_and_side_folders() {
    if !git_ok() {
        return;
    }
    let f = fx("outside");
    let w = f.wt("job1");
    let out = f.base.join("elsewhere/precious");
    blob(&out.join("keep.bin"), 5);
    // As the thing to remove.
    let r = f.run(&["worktree", &p(&out)], true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(text(&r).contains("outside"), "{}", text(&r));
    // As an extra folder.
    let r = f.run(&["worktree", &p(&w), "--also", &p(&out)], true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(out.join("keep.bin").exists() && w.exists(), "nothing was deleted");
    // A worktree that git lists but that lives outside the allowed folders.
    let far = f.base.join("far/wt");
    g(&f.repo, &["worktree", "add", "-q", &p(&far), "-b", "far"]);
    let r = f.run(&["worktree", &p(&far)], true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(far.exists());
    // The drive root and the main folder's parent can never be a side folder.
    let o = PublicOpts { roots: vec![f.base.clone()], ..PublicOpts::default() };
    assert!(matches!(Ctx::new(&f.repo, &o), Err(Fail::Error(_))), "a side folder that holds the main folder is refused");
}

#[test]
fn guard_never_touches_tracked_files_vibedeck_git_or_main_sources() {
    if !git_ok() {
        return;
    }
    let f = fx("guard");
    let ctx = f.ctx(true);
    // Tracked files under .evani (force-added) and a plain source folder.
    write(&f.repo.join(".evani/pinned/f.txt"), "tracked on purpose\n");
    g(&f.repo, &["add", "-f", ".evani/pinned/f.txt"]);
    g(&f.repo, &["commit", "-q", "-m", "pin"]);
    write(&f.repo.join(".evani/tmp/scratch/s.txt"), "scratch\n");
    write(&f.repo.join(".vibedeck/review/card.md"), "keep\n");
    let refused = |path: PathBuf, word: &str| match guard(&ctx, &path) {
        Err(Fail::Refused(m)) => assert!(m.contains(word), "{}: {m}", path.display()),
        other => panic!("{}: {other:?}", path.display()),
    };
    refused(f.repo.join(".evani/pinned"), "git-tracked");
    refused(f.repo.join(".vibedeck/review"), ".vibedeck");
    refused(f.repo.join(".vibedeck"), ".vibedeck");
    refused(f.repo.join("apps/game"), "inside the main folder");
    refused(f.repo.join("a.txt"), "inside the main folder");
    refused(f.repo.clone(), "main folder");
    refused(f.repo.join(".git/worktrees"), ".git");
    refused(f.side.clone(), "side folder");
    refused(f.repo.join(".evani"), "itself");
    refused(f.base.join("nowhere"), "outside");
    assert!(guard(&ctx, &f.repo.join(".evani/tmp/scratch")).is_ok());
    // .vibedeck inside a side worktree too.
    let w = f.wt("job1");
    write(&w.join(".vibedeck/x.md"), "x\n");
    refused(w.join(".vibedeck"), ".vibedeck");
    // Uncommitted edits to a tracked file in the main folder survive any of it.
    write(&f.repo.join("a.txt"), "owner edit\n");
    let _ = f.run(&["sweep", "--apply", "--junk"], true);
    assert_eq!(fs::read_to_string(f.repo.join("a.txt")).unwrap(), "owner edit\n");
    assert!(f.repo.join(".vibedeck/review/card.md").exists() && f.repo.join(".evani/pinned/f.txt").exists());
}

#[test]
fn a_junction_or_symlink_inside_a_copy_is_never_followed() {
    if !git_ok() {
        return;
    }
    let f = fx("links");
    let w = f.wt("job1");
    let precious = f.base.join("packages/node_modules");
    blob(&precious.join("lib.js"), 5);
    let link = w.join("node_modules");
    #[cfg(windows)]
    let made = Command::new("cmd").args(["/C", "mklink", "/J", &link.to_string_lossy(), &precious.to_string_lossy()]).output().is_ok_and(|o| o.status.success());
    #[cfg(not(windows))]
    let made = std::os::unix::fs::symlink(&precious, &link).is_ok();
    if !made {
        return; // no permission to make a link here
    }
    // A link as the thing to remove is refused outright.
    match guard(&f.ctx(true), &link) {
        Err(Fail::Refused(m)) => assert!(m.contains("link"), "{m}"),
        other => panic!("{other:?}"),
    }
    let r = f.run(&["worktree", &p(&w), "--abandoned"], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    assert!(!w.exists());
    assert!(precious.join("lib.js").exists(), "what the link pointed to is untouched");
}

#[test]
fn a_missing_folder_is_forgotten_and_a_merged_branch_deleted() {
    if !git_ok() {
        return;
    }
    let f = fx("missing");
    let w = f.wt("job1");
    remove_tree(&w);
    assert!(f.listed().contains("job1"));
    let r = f.run(&["worktree", "work/job1"], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    assert!(!f.listed().contains("job1") && !f.branches().contains("work/job1"));
}

// ----------------------------------------------------------------- tidy sweep

/// Everything a sweep can meet, made once.
struct Zoo {
    done: PathBuf,
    unmerged: PathBuf,
    busy: PathBuf,
    far: PathBuf,
    orphan: PathBuf,
    orphan_busy: PathBuf,
    shell: PathBuf,
    unknown: PathBuf,
    gone: PathBuf,
}

fn zoo(f: &Fx) -> Zoo {
    let done = f.wt("done-1");
    let unmerged = f.wt("unmerged-1");
    f.commit_in(&unmerged);
    let busy = f.wt("busy-1");
    write(&busy.join(IN_USE_MARKER), "");
    let far = f.base.join("far/wt");
    g(&f.repo, &["worktree", "add", "-q", &p(&far), "-b", "far-branch"]);
    let orphan = f.side.join("target-col9-zz1");
    blob(&orphan.join("o.bin"), 20);
    let orphan_busy = f.side.join("tmp-col8-zz2");
    blob(&orphan_busy.join("o.bin"), 20);
    write(&orphan_busy.join(IN_USE_MARKER), "");
    let shell = f.side.join("dead-job");
    blob(&shell.join("target/x.bin"), 20);
    let unknown = f.side.join("my-notes");
    write(&unknown.join("notes.md"), "mine\n");
    let gone = f.wt("gone-1");
    remove_tree(&gone);
    // Scratch and screenshots in the main folder.
    blob(&f.repo.join(".evani/tmp/old-job/a.bin"), 10);
    blob(&f.repo.join(".evani/tmp/kept-job/a.bin"), 10);
    blob(&f.repo.join(".evani/tmp/busy-job/a.bin"), 10);
    write(&f.repo.join(".evani/tmp/busy-job").join(IN_USE_MARKER), "");
    // Saved evidence: never swept, listed in the keep file or not.
    blob(&f.repo.join(".evani/shots/old-shots/a.png"), 10);
    blob(&f.repo.join(".evani/shots/progress/task1/a.png"), 10);
    blob(&f.repo.join(".evani/shots/asset-studio/col7/round3.png"), 10);
    write(&f.repo.join(KEEP_FILE), "# never sweep these\nkept-job\n");
    write(&f.repo.join(".evani/tmp/tab-merge.lock"), "lock");
    // Junk in the root: one untracked, one tracked, one ordinary file.
    write(&f.repo.join("-side.png"), "junk");
    write(&f.repo.join("tracked.log"), "tracked");
    g(&f.repo, &["add", "-f", "tracked.log"]);
    g(&f.repo, &["commit", "-q", "-m", "log"]);
    Zoo { done, unmerged, busy, far, orphan, orphan_busy, shell, unknown, gone }
}

#[test]
fn sweep_is_a_dry_run_by_default_and_lists_what_would_go() {
    if !git_ok() {
        return;
    }
    let f = fx("dryrun");
    let z = zoo(&f);
    let before = f.listed();
    let r = f.run(&["sweep"], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    let t = text(&r);
    assert!(t.contains("dry run"), "{t}");
    assert!(t.contains("REMOVE") && t.contains("would free"), "{t}");
    for path in [&z.done, &z.unmerged, &z.busy, &z.far, &z.orphan, &z.orphan_busy, &z.shell, &z.unknown] {
        assert!(path.exists(), "{} must still exist", path.display());
    }
    assert!(f.repo.join(".evani/tmp/old-job").exists() && f.repo.join("-side.png").exists());
    assert_eq!(f.listed(), before, "git's worktree list is unchanged");
    assert_eq!(f.run(&["sweep", "--dry-run", "--apply"], true).code, EXIT_ERROR, "the two flags together are an error");
}

#[test]
fn sweep_apply_deletes_only_what_is_eligible() {
    if !git_ok() {
        return;
    }
    let f = fx("apply");
    let z = zoo(&f);
    write(&f.repo.join("a.txt"), "owner edit\n");
    let r = f.run(&["sweep", "--apply"], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    // Gone: the merged copy and its branch, the stale entry, the orphan, the shell and old scratch.
    assert!(!z.done.exists() && !f.branches().contains("work/done-1"));
    assert!(!f.listed().contains("gone-1") && !f.branches().contains("work/gone-1"));
    assert!(!z.orphan.exists() && !z.shell.exists());
    assert!(!f.repo.join(".evani/tmp/old-job").exists());
    // Never: anything under `.evani/shots` (round pictures, milestone shots).
    assert!(f.repo.join(".evani/shots/old-shots/a.png").exists() && f.repo.join(".evani/shots/progress/task1/a.png").exists());
    assert!(f.repo.join(".evani/shots/asset-studio/col7/round3.png").exists());
    // Kept: unmerged, in use (copy, orphan, scratch), outside the allowed folders, unknown folder,
    // the keep-listed scratch, the lock file, the keep list itself, junk (no --junk), tracked junk.
    assert!(z.unmerged.join("new.txt").exists() && f.branches().contains("work/unmerged-1"));
    assert!(z.busy.exists() && z.orphan_busy.exists() && f.repo.join(".evani/tmp/busy-job").exists());
    assert!(z.far.exists() && z.unknown.join("notes.md").exists());
    assert!(f.repo.join(".evani/tmp/kept-job").exists() && f.repo.join(".evani/tmp/tab-merge.lock").exists() && f.repo.join(KEEP_FILE).exists());
    assert!(f.repo.join("-side.png").exists() && f.repo.join("tracked.log").exists());
    // The owner's uncommitted edit and everything tracked is as it was.
    assert_eq!(fs::read_to_string(f.repo.join("a.txt")).unwrap(), "owner edit\n");
    assert!(f.repo.join("apps/game/main.rs").exists());
    assert!(text(&r).contains("freed"), "{}", text(&r));
    let _ = z.gone;
}

/// Every file under the given main-folder paths, as relative names with their sizes.
fn snapshot(repo: &Path, subs: &[&str]) -> Vec<(String, u64)> {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, u64)>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, base, out);
            } else {
                out.push((p.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/"), fs::metadata(&p).map(|m| m.len()).unwrap_or(0)));
            }
        }
    }
    let mut out = Vec::new();
    for s in subs {
        walk(&repo.join(s), repo, &mut out);
    }
    out.sort();
    out
}

#[test]
fn sweep_never_removes_evani_shots_dry_run_or_apply_with_or_without_a_keep_file() {
    if !git_ok() {
        return;
    }
    // The 2026-11-21 loss: `.evani/shots/asset-studio/col<N>/round<M>.png` was swept as "scratch".
    for keep_file in [false, true] {
        let f = fx(if keep_file { "shots-keep" } else { "shots-nokeep" });
        for col in [6, 19, 71] {
            for round in 1..=3 {
                blob(&f.repo.join(format!(".evani/shots/asset-studio/col{col}/round{round}.png")), 64);
            }
        }
        blob(&f.repo.join(".evani/shots/asset-studio-old/col1/round1.png"), 32);
        blob(&f.repo.join(".evani/shots/progress/task9/m1.png"), 16);
        blob(&f.repo.join(".evani/shots/loose.png"), 8);
        blob(&f.repo.join(".evani/tmp/scratch-job/a.bin"), 10);
        if keep_file {
            write(&f.repo.join(KEEP_FILE), ".evani/shots/asset-studio\n");
        }
        let before = snapshot(&f.repo, &[".evani/shots"]);
        assert_eq!(before.len(), 3 * 3 + 3, "fixture has every picture");
        // Idle for ages (`later = true`) and for real; dry run, apply, apply with --junk and --force-recent.
        for (args, later) in [
            (vec!["sweep"], true),
            (vec!["sweep", "--dry-run"], true),
            (vec!["sweep", "--apply"], true),
            (vec!["sweep", "--apply", "--junk", "--force-recent"], true),
            (vec!["sweep", "--apply", "--force-recent", "--older-than-days", "0"], true),
            (vec!["sweep", "--apply"], false),
        ] {
            let r = f.run(&args, later);
            assert_eq!(r.code, EXIT_OK, "{args:?}: {}", text(&r));
            assert_eq!(snapshot(&f.repo, &[".evani/shots"]), before, "{args:?} must leave .evani/shots untouched");
        }
        // The scratch next to it was fair game: the sweep did run.
        assert!(!f.repo.join(".evani/tmp/scratch-job").exists(), "scratch is still swept");
        // The dry run says so: one `keep` line for the folder, never a REMOVE of it.
        let t = text(&f.run(&["sweep", "--dry-run"], true));
        assert!(t.contains("shots") && t.contains("protected"), "{t}");
        assert!(!t.lines().any(|l| l.contains("REMOVE") && l.contains("shots")), "{t}");
    }
}

/// BUGS.md F-47, test `sweep-cannot-remove-a-recorded-artefact`: what a round's score rests on
/// (`.evani/commons/**`, `.evani/shots/asset-studio/**`) is never deleted by any tidy command,
/// wherever the folder sits (main folder, a side worktree, a leftover shell, an orphan build or
/// temp folder, a copy inside scratch), whatever the file is called, with no keep file, and
/// whatever flag is passed.
#[test]
fn sweep_cannot_remove_a_recorded_artefact() {
    if !git_ok() {
        return;
    }
    let f = fx("recorded");
    assert!(!f.repo.join(KEEP_FILE).exists(), "no keep file anywhere in this test");
    let round = ".evani/commons/rounds/r_01JABCDEFGHJKMNPQRSTVWXYZ0";
    // Every place a round's files can be left, each with a picture, a bundle and a file of no known type.
    let homes: Vec<PathBuf> = vec![
        f.repo.clone(),                      // the main folder
        f.side.join("dead-col9"),            // a leftover shell: its worktree entry is gone, only `.evani` is left
        f.side.join("tmp-col9-zz1"),         // an orphan temp folder
        f.side.join("target-col8-zz2"),      // an orphan build folder (its content is never looked at as source)
        f.repo.join(".evani/tmp/old-clone"), // a copy inside the main folder's scratch
    ];
    let mut files: Vec<PathBuf> = Vec::new();
    for h in &homes {
        for rel in [format!("{round}/picture.png"), format!("{round}/bundle.json"), format!("{round}/views.bin"), ".evani/shots/asset-studio/col9/round1.png".to_string()] {
            blob(&h.join(&rel), 8);
            files.push(h.join(rel));
        }
    }
    // Plain scratch beside them still goes, so the sweep is known to have run.
    blob(&f.repo.join(".evani/tmp/scratch-job/a.bin"), 10);
    blob(&f.side.join("tmp-col7-yy3/a.bin"), 10);
    for args in [
        vec!["sweep"],
        vec!["sweep", "--apply"],
        vec!["sweep", "--apply", "--junk", "--force-recent"],
        vec!["sweep", "--apply", "--force-recent", "--older-than-days", "0"],
    ] {
        let r = f.run(&args, true);
        assert_eq!(r.code, EXIT_OK, "{args:?}: {}", text(&r));
        for file in &files {
            assert!(file.exists(), "{args:?} removed a recorded artefact: {}", file.display());
        }
    }
    assert!(!f.repo.join(".evani/tmp/scratch-job").exists() && !f.side.join("tmp-col7-yy3").exists(), "plain scratch is still swept");
    let t = text(&f.run(&["sweep", "--dry-run"], true));
    assert!(t.contains("recorded round artefact"), "the dry run says why they are kept: {t}");

    // `tidy worktree`: a side worktree that holds them is kept, whatever the file type and
    // whatever is passed (`--abandoned` throws away code, never a round's record).
    for (name, file, flags) in [
        ("art-bin", format!("{round}/views.bin"), vec![]),
        ("art-abandoned", format!("{round}/picture.png"), vec!["--abandoned", "--force-recent"]),
        ("art-shots", ".evani/shots/asset-studio/col3/round1.png".to_string(), vec!["--abandoned", "--force-recent"]),
    ] {
        let w = f.wt(name);
        blob(&w.join(&file), 8);
        let mut args = vec!["worktree".to_string(), p(&w)];
        args.extend(flags.iter().map(|s| s.to_string()));
        let a: Vec<&str> = args.iter().map(String::as_str).collect();
        let r = f.run(&a, true);
        assert_eq!(r.code, EXIT_REFUSED, "{name}: {}", text(&r));
        assert!(text(&r).contains("recorded round artefact"), "{name}: {}", text(&r));
        assert!(w.join(&file).exists() && f.listed().contains(name), "{name}: nothing was deleted");
    }
    // As an extra folder too.
    let w = f.wt("art-also");
    let extra = f.side.join("tmp-art-also");
    blob(&extra.join(format!("{round}/picture.png")), 8);
    let r = f.run(&["worktree", &p(&w), "--abandoned", "--force-recent"], true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(extra.join(format!("{round}/picture.png")).exists() && w.exists(), "nothing was deleted");

    // The last line of defence: the delete itself steps over them, so a planning mistake cannot lose one.
    let loose = f.side.join("target-direct");
    blob(&loose.join(format!("{round}/picture.png")), 8);
    blob(&loose.join("debug/x.bin"), 8);
    let (_, errs) = remove_tree(&loose);
    assert!(loose.join(format!("{round}/picture.png")).exists(), "remove_tree stepped over the artefact");
    assert!(!loose.join("debug").exists(), "and removed the rest");
    assert!(errs.iter().any(|e| e.contains("recorded round artefact")), "{errs:?}");
}

#[test]
fn source_files_are_never_deleted_by_a_sweep_or_a_worktree_removal() {
    if !git_ok() {
        return;
    }
    let f = fx("source-files");
    // Scratch that holds an untracked source file (and one that holds only junk).
    write(&f.repo.join(".evani/tmp/job-with-code/tool.mjs"), "export {}\n");
    blob(&f.repo.join(".evani/tmp/job-with-code/big.bin"), 100);
    write(&f.repo.join(".evani/tmp/job-with-notes/REPORT.md"), "# findings\n");
    write(&f.repo.join(".evani/tmp/lone-recipe.toml"), "a = 1\n");
    blob(&f.repo.join(".evani/tmp/junk-only/a.bin"), 100);
    write(&f.repo.join(".evani/tmp/junk-only/run.log"), "log\n");
    // An orphan side folder with a source file, one without.
    write(&f.side.join("tmp-col5-aa1/recipe.ron"), "()\n");
    blob(&f.side.join("target-col6-bb2/out.bin"), 100);
    write(&f.side.join("target-col6-bb2/gen/out.rs"), "// build output\n");
    // Untracked source in the main folder outside .evani is untouched too.
    write(&f.repo.join("apps/game/new_module.rs"), "// mine\n");
    for args in [vec!["sweep"], vec!["sweep", "--apply", "--junk"], vec!["sweep", "--apply", "--force-recent"]] {
        let r = f.run(&args, true);
        assert_eq!(r.code, EXIT_OK, "{args:?}: {}", text(&r));
    }
    assert!(f.repo.join(".evani/tmp/job-with-code/tool.mjs").exists() && f.repo.join(".evani/tmp/job-with-code/big.bin").exists());
    assert!(f.repo.join(".evani/tmp/job-with-notes/REPORT.md").exists() && f.repo.join(".evani/tmp/lone-recipe.toml").exists());
    assert!(f.side.join("tmp-col5-aa1/recipe.ron").exists() && f.repo.join("apps/game/new_module.rs").exists());
    assert!(!f.repo.join(".evani/tmp/junk-only").exists(), "pure junk still goes");
    assert!(!f.side.join("target-col6-bb2").exists(), "build output goes, whatever it holds");
    assert!(text(&f.run(&["sweep"], true)).contains("source files are never deleted"));

    // A merged, clean worktree that holds git-ignored source, packages or round pictures is kept.
    for (name, file, content) in [
        ("hold-code", ".evani/commons/local/pack1/recipe.json", "{}"),
        ("hold-code2", ".evani/art/model.blend", "b"),
        ("hold-shots", ".evani/shots/asset-studio/col3/round1.png", "png"),
    ] {
        let w = f.wt(name);
        write(&w.join(file), content);
        let r = f.run(&["worktree", &p(&w)], true);
        assert_eq!(r.code, EXIT_REFUSED, "{name}: {}", text(&r));
        assert!(text(&r).contains("never deleted"), "{}", text(&r));
        assert!(w.join(file).exists());
    }
    // Scratch inside a worktree (and its build output) does not stop the removal.
    let w = f.wt("scratch-only");
    blob(&w.join(".evani/tmp/x/shot.png"), 50);
    write(&w.join(".evani/tmp/x/out.json"), "{}");
    blob(&w.join("target/debug/a.rs"), 50);
    let r = f.run(&["worktree", &p(&w)], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    assert!(!w.exists());
}

/// A scene's generated fly-around page (`commons fly`: its `evani-fly.json`
/// stamp) as `commons fly` writes it.
fn fly_site(dir: &Path) {
    write(&dir.join("index.html"), "<!doctype html><script type=\"module\" src=\"./app.js\"></script>\n");
    write(&dir.join("app.js"), "export {}\n");
    write(&dir.join("evani-loader.js"), "export {}\n");
    write(&dir.join("snippets/x/inline0.js"), "export {}\n");
    blob(&dir.join("app_bg.wasm"), 40);
    write(&dir.join("evani-fly.json"), &json!({ "format": FLY_SITE_STAMP.1, "item": { "key": "terrain-rolling-hills" } }).to_string());
}

/// 2026-12-08: `tidy worktree` refused a scene job's copy because its temp
/// folder held the generated fly pages (their page and scripts read as
/// source), and a sweep never saw a temp folder named `<job>.tmp`. A fly
/// page is build output; the engine's own test and tool folders and the
/// job's own wrapper scripts in a temp folder are test junk; a `.tmp` temp
/// folder beside a copy goes with it and a sweep lists one alone. Real
/// source in the same temp folder is still kept, and a page folder without
/// the stamp is still source.
#[test]
fn generated_fly_pages_and_a_jobs_test_junk_are_cleared_and_source_still_kept() {
    if !git_ok() {
        return;
    }
    let f = fx("fly-pages");
    let w = f.wt("scene-fly");
    let temp = f.side.join("scene-fly-tmp");
    fly_site(&temp.join("hills-gothic"));
    fly_site(&temp.join("rivers"));
    write(&temp.join("hills-gothic.log"), "commons fly: ready\n");
    blob(&temp.join("shots/hills.png"), 20);
    // The engine's own test fixtures and a studio tool's folder.
    write(&temp.join("evani-commons-test-merge-123/crates/lib/src/rocks.rs"), "// fixture\n");
    write(&temp.join("evani-commons-test-merge-123/Cargo.toml"), "[workspace]\n");
    write(&temp.join("visual-review-AbC123/spec.json"), "{}");
    write(&temp.join("review-backup-x1/stub.mjs"), "export {}\n");
    // The job's own wrapper scripts: they name this temp folder.
    let tp = p(&temp).replace('\\', "/");
    write(&temp.join("env.sh"), &format!("export TEMP={tp}\nexport TMP={tp}\n"));
    write(&temp.join("run.sh"), &format!("#!/bin/bash\nsource {tp}/env.sh\n\"$@\"\n"));
    let r = f.run(&["worktree", &p(&w), "--dry-run"], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    // A `.tmp` temp folder beside it is its own too, and is cleared with it.
    let dot = f.side.join("scene-fly.tmp");
    fly_site(&dot.join("flat"));
    // A commons test's fixture round in its own folder there (the job's TEMP):
    // test output, not a round's record.
    write(&dot.join("evani-recipe-test-refuse-builtwith-48904/.evani/commons/rounds/r_test/stats.json"), "{}");
    let r = f.run(&["worktree", &p(&w)], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    assert!(!w.exists() && !temp.exists() && !dot.exists(), "{}", text(&r));

    // Real source in a temp folder still keeps it: a script that is not the
    // job's own, a page folder without the stamp, a fixture-like name that
    // is not the engine's.
    for (name, file) in [("keep-a", "tool.mjs"), ("keep-b", "page/index.html"), ("keep-c", "my-test-1/lib.rs")] {
        let w = f.wt(name);
        let t = f.side.join(format!("{name}-tmp"));
        fly_site(&t.join("site"));
        write(&t.join(file), "// mine\n");
        let r = f.run(&["worktree", &p(&w)], true);
        assert_eq!(r.code, EXIT_REFUSED, "{name}: {}", text(&r));
        assert!(text(&r).contains("never deleted") && t.join(file).exists(), "{}", text(&r));
    }
    // A round's record in a temp folder outside an engine test folder is
    // never deleted, whatever flag is passed.
    let w = f.wt("keep-e");
    let t = f.side.join("keep-e-tmp");
    fly_site(&t.join("site"));
    write(&t.join("my-copy/.evani/commons/rounds/r_1/stats.json"), "{}");
    let r = f.run(&["worktree", &p(&w), "--abandoned", "--force-recent"], true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(text(&r).contains("recorded round artefact") && t.join("my-copy/.evani/commons/rounds/r_1/stats.json").exists(), "{}", text(&r));
    // A stamp that is not a fly site's does not make a folder build output.
    let w = f.wt("keep-d");
    let t = f.side.join("keep-d-tmp/site");
    fly_site(&t);
    write(&t.join("evani-fly.json"), "{\"format\":\"something-else\"}");
    assert_eq!(f.run(&["worktree", &p(&w)], true).code, EXIT_REFUSED);

    // A sweep lists a `<job>.tmp` whose copy is gone, and clears it.
    let orphan = f.side.join("gone-job.tmp");
    fly_site(&orphan.join("hills"));
    write(&orphan.join("evani-library-test-ok-9/Cargo.toml"), "[package]\n");
    write(&orphan.join("chk.sh"), &format!("source {}/env.sh\n", p(&orphan).replace('\\', "/")));
    let dry = text(&f.run(&["sweep"], true));
    assert!(dry.contains("gone-job.tmp"), "{dry}");
    let r = f.run(&["sweep", "--apply"], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    assert!(!orphan.exists(), "{}", text(&r));
}

#[test]
fn the_tool_temp_prefixes_are_the_ones_the_engine_writes() {
    // Every studio script's prefix is one its own mkdtemp names (so the list
    // never claims a folder nothing of ours makes).
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut studio = String::new();
    for e in fs::read_dir(root.join("tools/studio")).into_iter().flatten().flatten() {
        if e.path().extension().is_some_and(|x| x == "mjs") {
            studio.push_str(&fs::read_to_string(e.path()).unwrap_or_default());
        }
    }
    for pre in TOOL_TEMP_PREFIXES.iter().filter(|p| **p != "evani-") {
        assert!(studio.contains(&format!("'{pre}'")) || studio.contains(&format!("\"{pre}\"")), "no studio script makes `{pre}` temp folders");
    }
    assert!(tool_temp_dir("evani-commons-test-merge-48904") && tool_temp_dir("visual-review-16zN4T") && !tool_temp_dir("evani-") && !tool_temp_dir("my-evani-x"));
    assert!(temp_named("scene-fly-grass.tmp") && temp_named("x-tmp") && temp_named("tmp-x") && !temp_named("tmpl"));
}

#[test]
fn a_worktree_elsewhere_is_managed_once_its_folder_is_a_listed_side_folder() {
    if !git_ok() {
        return;
    }
    // Worker worktrees may live in any folder (E:\evani-wt): `.evani/tidy-roots.txt` lists it.
    let f = fx("roots-file");
    let elsewhere = f.base.join("elsewhere");
    let w = elsewhere.join("job-9");
    g(&f.repo, &["worktree", "add", "-q", &p(&w), "-b", "work/job-9"]);
    blob(&w.join("target/debug/big.bin"), 100);
    let plan = |f: &Fx| plan_worktree(&Ctx::new(&f.repo, &PublicOpts::default()).unwrap(), &p(&w), Policy::default(), &[]);
    assert!(matches!(plan(&f), Err(Fail::Refused(m)) if m.contains("outside")), "an unlisted folder is refused");
    write(&f.repo.join(".evani/tidy-roots.txt"), &format!("# side folders
{}
", p(&elsewhere)));
    let mut ctx = Ctx::new(&f.repo, &PublicOpts::default()).unwrap();
    ctx.now = SystemTime::now() + Duration::from_secs(30 * 86400);
    let pl = plan_worktree(&ctx, &p(&w), Policy::default(), &[]);
    assert!(pl.is_ok(), "{pl:?}");
    // Every other refusal still applies there: unmerged work is kept.
    let w2 = elsewhere.join("job-10");
    g(&f.repo, &["worktree", "add", "-q", &p(&w2), "-b", "work/job-10"]);
    f.commit_in(&w2);
    assert!(matches!(plan_worktree(&ctx, &p(&w2), Policy::default(), &[]), Err(Fail::Refused(m)) if m.contains("not merged")));
}

#[test]
fn guard_protects_evani_evidence_folders_and_only_tmp_and_worktrees_are_removable() {
    if !git_ok() {
        return;
    }
    let f = fx("guard-evani");
    let ctx = f.ctx(true);
    let protected = [
        ".evani/shots/asset-studio/col7/round3.png",
        ".evani/shots/progress/t1",
        ".evani/commons/local",
        ".evani/publish/pack1",
        ".evani/registry/x",
        ".evani/refs/r",
        ".evani/gate-calibration/g",
        ".evani/look-guard/l",
        ".evani/model/m",
        ".evani/tabs/t",
        ".evani/tmp/../shots/asset-studio/col7/round4.png",
    ];
    for rel in protected {
        write(&f.repo.join(rel), "x\n");
        match guard(&ctx, &f.repo.join(rel)) {
            Err(Fail::Refused(m)) => assert!(m.contains("protected") || m.contains("`..`"), "{rel}: {m}"),
            other => panic!("{rel} must be refused: {other:?}"),
        }
    }
    // The folders themselves too.
    for rel in [".evani/shots", ".evani/shots/asset-studio", ".evani/commons", ".evani/publish"] {
        assert!(matches!(guard(&ctx, &f.repo.join(rel)), Err(Fail::Refused(m)) if m.contains("protected")), "{rel}");
    }
    // Mixed case on Windows is the same folder.
    assert!(guard(&ctx, &f.repo.join(".evani/Shots/asset-studio/col7")).is_err());
    // As an extra folder of `tidy worktree`: refused, nothing deleted.
    let w = f.wt("job2");
    let shots = f.repo.join(".evani/shots/asset-studio");
    let r = f.run(&["worktree", &p(&w), "--also", &p(&shots), "--abandoned", "--force-recent"], true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(shots.exists() && w.exists(), "nothing was deleted");
    // Scratch and the side worktrees folder are still removable.
    write(&f.repo.join(".evani/tmp/job/a.txt"), "x\n");
    assert!(guard(&ctx, &f.repo.join(".evani/tmp/job")).is_ok());
    assert!(guard(&ctx, &f.repo.join(".evani/worktrees/job")).is_ok());
}

#[test]
fn sweep_removes_root_junk_only_with_the_junk_flag_and_never_tracked_files() {
    if !git_ok() {
        return;
    }
    let f = fx("junk");
    let _z = zoo(&f);
    let r = f.run(&["sweep", "--apply", "--junk"], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    assert!(!f.repo.join("-side.png").exists(), "untracked junk goes with --junk");
    assert!(f.repo.join("tracked.log").exists(), "a tracked file never goes");
    assert!(f.repo.join("a.txt").exists());
}

#[test]
fn sweep_leaves_everything_that_changed_recently() {
    if !git_ok() {
        return;
    }
    let f = fx("recent-sweep");
    let z = zoo(&f);
    // The real clock: every file was just written.
    let r = f.run(&["sweep", "--apply", "--junk"], false);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    for path in [&z.done, &z.unmerged, &z.busy, &z.far, &z.orphan, &z.orphan_busy, &z.shell, &z.unknown] {
        assert!(path.exists(), "{} is recent and must stay", path.display());
    }
    assert!(f.repo.join(".evani/tmp/old-job").exists() && f.repo.join("-side.png").exists());
    // A stale git entry for a folder that is gone is not "recent work": it may go.
    assert!(!f.listed().contains("gone-1"));
}

#[test]
fn a_new_copy_with_no_commits_of_its_own_waits_the_full_age_in_a_sweep() {
    if !git_ok() {
        return;
    }
    let f = fx("fresh");
    let w = f.wt("fresh-1");
    // 12 hours later: past the 6 hour rule, far inside the 7 day age.
    let a: Vec<String> = ["sweep", "--apply"].iter().map(|s| s.to_string()).collect();
    let side = f.side.clone();
    let r = run(&a, &f.repo, &move |c: &mut Ctx| {
        c.roots.push(canon(&side));
        c.now = SystemTime::now() + Duration::from_secs(12 * 3600);
    });
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    assert!(w.exists(), "{}", text(&r));
}

#[test]
fn sweep_json_lists_every_item_with_its_action() {
    if !git_ok() {
        return;
    }
    let f = fx("sweepjson");
    let _z = zoo(&f);
    let r = f.run(&["sweep", "--json"], true);
    let v: Value = serde_json::from_str(&r.lines[0]).unwrap();
    assert_eq!(v["applied"], false);
    let items = v["items"].as_array().unwrap();
    assert!(items.iter().any(|i| i["action"] == "remove") && items.iter().any(|i| i["action"] == "keep"));
    assert!(items.iter().all(|i| i["path"].is_string()));
}

// ----------------------------------------------------------------- tidy report

#[test]
fn report_groups_sizes_and_warns_past_the_threshold() {
    if !git_ok() {
        return;
    }
    let f = fx("report");
    let _w = f.wt("job1");
    blob(&f.repo.join(".evani/tmp/s/a.bin"), 200);
    let r = f.run(&["report"], false);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    let t = text(&r);
    assert!(t.contains("main folder: .evani/tmp") && t.contains("worktrees in") && t.contains("total"), "{t}");
    assert!(!t.contains("WARN"), "far under 60 GB: {t}");
    // A tiny limit warns; --fail-over turns the warning into exit 3.
    let r = f.run(&["report", "--threshold-gb", "0.000001"], false);
    assert!(text(&r).contains("WARN") && r.code == EXIT_OK, "{}", text(&r));
    let r = f.run(&["report", "--threshold-gb", "0.000001", "--fail-over"], false);
    assert_eq!(r.code, EXIT_OVER);
    let r = f.run(&["report", "--threshold-gb", "nope"], false);
    assert_eq!(r.code, EXIT_ERROR);
}

#[test]
fn bad_input_is_an_error_not_a_deletion() {
    if !git_ok() {
        return;
    }
    let f = fx("badargs");
    let w = f.wt("job1");
    assert_eq!(f.run(&[], true).code, EXIT_ERROR);
    assert_eq!(f.run(&["worktree"], true).code, EXIT_ERROR);
    assert_eq!(f.run(&["worktree", "no-such-branch"], true).code, EXIT_ERROR);
    assert_eq!(f.run(&["sweep", "--nope"], true).code, EXIT_ERROR);
    assert_eq!(f.run(&["bogus"], true).code, EXIT_ERROR);
    assert!(w.exists());
    // Outside any repository.
    let r = run(&["report".to_string()], &std::env::temp_dir().join("definitely-not-a-repo"), &|_| {});
    assert_eq!(r.code, EXIT_ERROR);
}

#[test]
fn human_sizes() {
    assert_eq!(human(0), "0 B");
    assert_eq!(human(1536), "1.5 KB");
    assert_eq!(human(5 * 1024 * 1024 * 1024), "5.0 GB");
}

#[test]
fn name_words_match_a_build_folder_to_its_worktree() {
    let t = tokens("col23-kqbxye6");
    assert!(t.is_subset(&tokens("as-col23-medium-rocks-kqbxye6")));
    assert!(!t.is_subset(&tokens("as-col23-medium-rocks-snpsu6p")));
}

// ----------------------------------------------------------------- tidy worktree --builds-only

#[test]
fn builds_only_clears_the_build_folders_of_an_unmerged_worktree_and_keeps_it() {
    if !git_ok() {
        return;
    }
    let f = fx("bo-unmerged");
    let w = f.wt("job1");
    f.commit_in(&w);
    // Untracked work of the round: a plain worktree removal would refuse; builds-only never looks at it.
    write(&w.join("notes.md"), "mine\n");
    blob(&f.side.join("target-job1/x.bin"), 50);
    blob(&f.side.join("tmp-job1/y.bin"), 30);
    blob(&f.side.join("elsewhere-build/z.bin"), 20);
    let also = p(&f.side.join("elsewhere-build"));
    let plain = f.run(&["worktree", &p(&w), "--also", &also], true);
    assert_eq!(plain.code, EXIT_REFUSED, "without the flag an unmerged worktree is refused: {}", text(&plain));
    let dry = f.run(&["worktree", &p(&w), "--builds-only", "--also", &also, "--dry-run"], true);
    assert_eq!(dry.code, EXIT_OK, "{}", text(&dry));
    assert!(text(&dry).contains("would keep worktree") && text(&dry).contains("target-job1"), "{}", text(&dry));
    assert!(f.side.join("target-job1").exists(), "a dry run deletes nothing");
    let r = f.run(&["worktree", &p(&w), "--builds-only", "--also", &also], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    assert!(!f.side.join("target-job1").exists() && !f.side.join("tmp-job1").exists() && !f.side.join("elsewhere-build").exists());
    assert!(w.join("new.txt").exists() && w.join("notes.md").exists() && w.join("target/debug/big.bin").exists(), "the worktree is untouched");
    assert!(f.branches().contains("work/job1") && f.listed().contains("job1"), "branch and git entry stay");
    let freed = text(&r).lines().find_map(|l| l.strip_prefix("tidy: freed ")).unwrap().to_string();
    let n: u64 = freed.split(' ').next().unwrap().parse().unwrap();
    assert!(n >= (50 + 30 + 20) * 1024, "freed {n}");
}

#[test]
fn builds_only_keeps_every_guard_on_the_build_folders() {
    if !git_ok() {
        return;
    }
    let f = fx("bo-guards");
    let w = f.wt("job1");
    f.commit_in(&w);
    let go = |later: bool| f.run(&["worktree", &p(&w), "--builds-only"], later);
    // In use: a marker in the folder, or the thread-owned list.
    blob(&f.side.join("target-job1/x.bin"), 10);
    write(&f.side.join("target-job1").join(IN_USE_MARKER), "");
    let r = go(true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(text(&r).contains("in use"), "{}", text(&r));
    fs::remove_file(f.side.join("target-job1").join(IN_USE_MARKER)).unwrap();
    write(&f.repo.join(IN_USE_FILE), "target-job1\n");
    let r = go(true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(text(&r).contains("in use"), "{}", text(&r));
    fs::remove_file(f.repo.join(IN_USE_FILE)).unwrap();
    // Changed in the last 6 hours (the real clock): refused, unless the caller says it is finished.
    let r = go(false);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(text(&r).contains("6 hours"), "{}", text(&r));
    assert!(f.side.join("target-job1/x.bin").exists());
    // A recorded round artefact in a temp folder is never deleted, whatever the flag.
    write(&f.side.join("tmp-job1/.evani/commons/round.json"), "{}\n");
    let r = f.run(&["worktree", &p(&w), "--builds-only", "--force-recent"], true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(text(&r).contains("recorded round artefact"), "{}", text(&r));
    assert!(f.side.join("tmp-job1/.evani/commons/round.json").exists() && f.side.join("target-job1/x.bin").exists(), "nothing deleted");
    fs::remove_dir_all(f.side.join("tmp-job1")).unwrap();
    // A source file in a temp folder is never deleted.
    write(&f.side.join("tmp-job1/recipe.ron"), "()\n");
    let r = go(true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(text(&r).contains("source file"), "{}", text(&r));
    assert!(f.side.join("tmp-job1/recipe.ron").exists() && f.side.join("target-job1/x.bin").exists());
    fs::remove_dir_all(f.side.join("tmp-job1")).unwrap();
    // A locked worktree, the main checkout and `--abandoned` together are refused too.
    g(&f.repo, &["worktree", "lock", &p(&w)]);
    let r = go(true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    assert!(text(&r).contains("locked"), "{}", text(&r));
    g(&f.repo, &["worktree", "unlock", &p(&w)]);
    let r = f.run(&["worktree", &p(&f.repo), "--builds-only"], true);
    assert_eq!(r.code, EXIT_REFUSED, "{}", text(&r));
    let r = f.run(&["worktree", &p(&w), "--builds-only", "--abandoned"], true);
    assert_eq!(r.code, EXIT_ERROR, "{}", text(&r));
    // With every guard satisfied it goes, and only the build folder.
    let r = go(true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    assert!(!f.side.join("target-job1").exists() && w.join("new.txt").exists() && f.branches().contains("work/job1"));
}

#[test]
fn a_column_number_claims_its_target_col_and_tmp_col_run_folders() {
    if !git_ok() {
        return;
    }
    let f = fx("bo-col");
    let w9 = f.wt("as-col9-foo-aa1");
    let w7 = f.wt("as-col7-bar-bb2");
    // Two runs of column 5 share the number: neither claims it.
    let _w5a = f.wt("as-col5-baz-cc3");
    let _w5b = f.wt("as-col5-baz-dd4");
    for n in ["target-col9-run1", "tmp-col9-run1", "target-col7-run1", "target-col5-run1", "target-col6-run1"] {
        blob(&f.side.join(n).join("x.bin"), 10);
    }
    let r = f.run(&["worktree", &p(&w9), "--builds-only"], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    assert!(!f.side.join("target-col9-run1").exists() && !f.side.join("tmp-col9-run1").exists(), "column 9's folders go");
    for n in ["target-col7-run1", "target-col5-run1", "target-col6-run1"] {
        assert!(f.side.join(n).exists(), "{n} belongs to another column (or to two) and stays");
    }
    let r = f.run(&["worktree", &p(&w7), "--builds-only"], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    assert!(!f.side.join("target-col7-run1").exists() && f.side.join("target-col5-run1").exists());
    let r = f.run(&["worktree", "work/as-col5-baz-cc3", "--builds-only"], true);
    assert_eq!(r.code, EXIT_OK, "{}", text(&r));
    assert!(f.side.join("target-col5-run1").exists(), "two worktrees carry col5: neither is sure to own it");
}

#[test]
fn the_guide_names_the_side_folder_for_round_build_and_temp_folders_and_sweep_finds_them() {
    // The guide's section 1.1 says where the folders go...
    let guide = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/ASSET_STUDIO_GUIDE.md")).unwrap();
    for want in [r"E:\evani-wt\target-col<N>-<run>", r"E:\evani-wt\tmp-col<N>-<run>", "--builds-only", "never at the root of the E: drive"] {
        assert!(guide.contains(want), "docs/ASSET_STUDIO_GUIDE.md 1.1 must say `{want}`");
    }
    assert!(!guide.contains("use your own folder names on E:"), "the old wording sent build folders to the drive root");
    // ...and a folder with that name inside a side folder is found by `tidy sweep` (here, as an orphan).
    if !git_ok() {
        return;
    }
    let f = fx("bo-sweep");
    blob(&f.side.join("target-col42-run7/x.bin"), 10);
    blob(&f.side.join("tmp-col42-run7/y.bin"), 10);
    let r = f.run(&["sweep", "--json"], true);
    let v: Value = serde_json::from_str(&r.lines[0]).unwrap();
    let remove: Vec<String> = v["items"].as_array().unwrap().iter().filter(|i| i["action"] == "remove").map(|i| i["path"].as_str().unwrap().to_string()).collect();
    for n in ["target-col42-run7", "tmp-col42-run7"] {
        assert!(remove.iter().any(|x| x.ends_with(n)), "sweep finds {n}: {remove:?}");
    }
}
