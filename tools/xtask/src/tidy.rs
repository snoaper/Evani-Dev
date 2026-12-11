//! `cargo xtask tidy`: automatic clean-up of what a job leaves behind (side
//! worktrees, their build and temp folders, old scratch and screenshots).
//! The contract (what is deleted, what never, exit codes, how Evani.App calls
//! it after a thread ends) is `docs/TIDY.md`.
//!
//! ```text
//! cargo xtask tidy worktree <path-or-branch> [--abandoned] [--force-recent] [--builds-only] [--also <dir>].. [--dry-run]
//! cargo xtask tidy sweep [--dry-run | --apply] [--junk] [--older-than-days N]
//! cargo xtask tidy report [--threshold-gb N] [--fail-over]
//! (all: --root <dir>.. --main <branch> --repo <dir> --json)
//! ```
//!
//! Nothing here runs by itself. The safety rules are checked in one place
//! ([`guard`], [`in_use`], [`any_newer`], the merged and clean checks in
//! [`plan_worktree`]) and again just before each removal in a sweep.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use serde_json::{Value, json};

/// Everything went as asked.
pub const EXIT_OK: i32 = 0;
/// Bad arguments, or git or the disk failed.
pub const EXIT_ERROR: i32 = 1;
/// A safety rule refused the request (nothing was deleted).
pub const EXIT_REFUSED: i32 = 2;
/// `report --fail-over`: the total is over the threshold.
pub const EXIT_OVER: i32 = 3;
/// Some of it was deleted, some could not be (in use, locked by a program).
pub const EXIT_PARTIAL: i32 = 4;

const RECENT_HOURS: u64 = 6;
const DEFAULT_DAYS: u64 = 7;
const DEFAULT_THRESHOLD_GB: f64 = 60.0;
/// Name of the marker file that stops a folder being swept or removed.
pub const IN_USE_MARKER: &str = ".in-use";
/// The only folders inside the main project's `.evani/` that tidy may ever delete from.
/// Everything else there (`shots`, `commons`, `publish`, `registry`, `refs`, ...) is
/// evidence or a deliverable and is refused by `guard`. Not configurable.
const REMOVABLE_IN_EVANI: [&str; 2] = ["tmp", "worktrees"];
/// Folders that hold what a round's score rests on (the round's bundle, picture, views and
/// stats; BUGS F-47, the 89 round pictures lost on 2026-11-21). No file in one is ever
/// deleted by any tidy command, wherever the folder sits (the main folder, a side worktree, a
/// leftover or build folder, a copy inside scratch), whatever it is called and whatever flag
/// is passed. Not configurable; `tidy-keep.txt` plays no part.
const RECORDED: [&[&str]; 2] = [&[".evani", "commons"], &[".evani", "shots", "asset-studio"]];
const RECORDED_WORDS: &str = "what a round's score rests on (`.evani/commons`, `.evani/shots/asset-studio`) is never deleted by tidy, whatever flag is passed";
const KEEP_FILE: &str = ".evani/tmp/tidy-keep.txt";
const IN_USE_FILE: &str = ".evani/tmp/tidy-in-use.txt";
const ROOTS_FILE: &str = ".evani/tidy-roots.txt";
const ROOTS_ENV: &str = "EVANI_TIDY_ROOTS";
const THRESHOLD_ENV: &str = "EVANI_TIDY_THRESHOLD_GB";

pub fn usage() -> &'static str {
    "  cargo xtask tidy worktree <path-or-branch> [--abandoned] [--force-recent] [--builds-only] [--also <dir>].. [--dry-run]
  cargo xtask tidy sweep [--dry-run | --apply] [--junk] [--older-than-days N] [--force-recent]
  cargo xtask tidy report [--threshold-gb N] [--fail-over]
    all: [--root <dir>].. [--main <branch>] [--repo <dir>] [--json]   (docs/TIDY.md)"
}

/// Why a request did not go through.
#[derive(Debug)]
pub enum Fail {
    /// A safety rule said no; nothing was deleted.
    Refused(String),
    /// Bad arguments, git or the disk failed.
    Error(String),
}

impl From<String> for Fail {
    fn from(e: String) -> Self {
        Fail::Error(e)
    }
}

fn refuse<T>(why: impl Into<String>) -> Result<T, Fail> {
    Err(Fail::Refused(why.into()))
}

/// What the checks use: the main folder, the side folders, "now".
pub struct Ctx {
    /// The main checkout (canonical).
    pub repo: PathBuf,
    /// Side folders where worktrees and their build/temp folders live (canonical).
    pub roots: Vec<PathBuf>,
    pub now: SystemTime,
    /// The branch the main checkout is on: "merged" means merged into it.
    pub main_ref: String,
    pub days: u64,
}

/// The flags that loosen a check. Only the caller's own words set them.
#[derive(Clone, Copy, Default)]
pub struct Policy {
    pub abandoned: bool,
    pub force_recent: bool,
    /// Clear only the worktree's build and temp folders (`target-*`, `tmp-*`, `--also`): the
    /// worktree and its branch stay, so an unmerged round can still be cleaned up.
    pub builds_only: bool,
}

#[derive(Default)]
struct Opts {
    positional: Vec<String>,
    abandoned: bool,
    force_recent: bool,
    builds_only: bool,
    apply: bool,
    dry_run: bool,
    junk: bool,
    json: bool,
    fail_over: bool,
    days: Option<u64>,
    threshold_gb: Option<f64>,
    roots: Vec<PathBuf>,
    also: Vec<PathBuf>,
    main: Option<String>,
    repo: Option<PathBuf>,
}

fn parse(args: &[String]) -> Result<Opts, Fail> {
    let mut o = Opts::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().cloned().ok_or_else(|| Fail::Error(format!("{name} needs a value\n{}", usage())));
        match a.as_str() {
            "--abandoned" => o.abandoned = true,
            "--force-recent" => o.force_recent = true,
            "--builds-only" => o.builds_only = true,
            "--apply" => o.apply = true,
            "--dry-run" => o.dry_run = true,
            "--junk" => o.junk = true,
            "--json" => o.json = true,
            "--fail-over" => o.fail_over = true,
            "--older-than-days" => {
                let v = val("--older-than-days")?;
                o.days = Some(v.parse().map_err(|_| Fail::Error(format!("--older-than-days {v}: a whole number of days")))?);
            }
            "--threshold-gb" => {
                let v = val("--threshold-gb")?;
                o.threshold_gb = Some(v.parse().ok().filter(|g: &f64| *g > 0.0).ok_or_else(|| Fail::Error(format!("--threshold-gb {v}: a number above 0")))?);
            }
            "--root" => o.roots.push(PathBuf::from(val("--root")?)),
            "--also" => o.also.push(PathBuf::from(val("--also")?)),
            "--main" => o.main = Some(val("--main")?),
            "--repo" => o.repo = Some(PathBuf::from(val("--repo")?)),
            f if f.starts_with("--") => return Err(Fail::Error(format!("unknown option {f}\n{}", usage()))),
            _ => o.positional.push(a.clone()),
        }
    }
    if o.apply && o.dry_run {
        return Err(Fail::Error("--apply and --dry-run together: pick one".into()));
    }
    if o.builds_only && o.abandoned {
        return Err(Fail::Error("--builds-only keeps the worktree and its branch and --abandoned throws them away: pick one".into()));
    }
    Ok(o)
}

// ---------------------------------------------------------------- paths

#[cfg(windows)]
fn lc(p: &Path) -> PathBuf {
    PathBuf::from(p.to_string_lossy().to_lowercase())
}
#[cfg(not(windows))]
fn lc(p: &Path) -> PathBuf {
    p.to_path_buf()
}

fn strip_verbatim(p: PathBuf) -> PathBuf {
    let s = p.to_string_lossy().into_owned();
    match s.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC\\") => PathBuf::from(rest),
        _ => p,
    }
}

/// Absolute, links resolved as far as the path exists, the rest joined on.
fn canon(p: &Path) -> PathBuf {
    let abs = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    if let Ok(c) = fs::canonicalize(&abs) {
        return strip_verbatim(c);
    }
    match (abs.parent(), abs.file_name()) {
        (Some(par), Some(name)) if par != abs => canon(par).join(name),
        _ => abs,
    }
}

fn inside(child: &Path, parent: &Path) -> bool {
    lc(child).starts_with(lc(parent))
}

fn same(a: &Path, b: &Path) -> bool {
    lc(a) == lc(b)
}

fn has_component(p: &Path, name: &str) -> bool {
    p.components().any(|c| matches!(c, Component::Normal(n) if n.to_string_lossy().eq_ignore_ascii_case(name)))
}

/// Is `p` one of the [`RECORDED`] folders, or inside one? (By name, any letter case.)
fn in_recorded(p: &Path) -> bool {
    let names: Vec<String> = p
        .components()
        .filter_map(|c| match c {
            Component::Normal(n) => Some(n.to_string_lossy().to_lowercase()),
            _ => None,
        })
        .collect();
    RECORDED.iter().any(|r| names.windows(r.len()).any(|w| w.iter().zip(r.iter()).all(|(a, b)| a == b)))
}

/// The first file under `dir` that sits in a [`RECORDED`] folder. Links are never followed;
/// build output and `.git` inside `dir` are not entered (`dir` itself always is), nor,
/// inside a temp folder, the engine's own test and tool folders ([`TOOL_TEMP_PREFIXES`]):
/// a test's fixture round there (`evani-recipe-test-*/.evani/commons/rounds/r_test`, a
/// job whose TEMP was that folder, 2026-12-08) is test output, not a round.
fn find_recorded(dir: &Path) -> Option<PathBuf> {
    let mut stack = vec![(dir.to_path_buf(), temp_named(&name_of(dir)))];
    while let Some((d, in_tmp)) = stack.pop() {
        let Ok(md) = fs::symlink_metadata(&d) else { continue };
        if is_link(&md) {
            continue;
        }
        if !md.is_dir() {
            if in_recorded(&d) {
                return Some(d);
            }
            continue;
        }
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let n = name_of(&p);
            let is_dir = e.file_type().is_ok_and(|t| t.is_dir());
            if is_dir && (build_output_dir(&n) || (in_tmp && tool_temp_dir(&n))) {
                continue;
            }
            let tmp = in_tmp || (is_dir && temp_named(&n));
            stack.push((p, tmp));
        }
    }
    None
}

fn is_link(md: &fs::Metadata) -> bool {
    if md.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // FILE_ATTRIBUTE_REPARSE_POINT: junctions too.
        if md.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    false
}

fn name_of(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn human(b: u64) -> String {
    const U: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = b as f64;
    let mut i = 0;
    while v >= 1024.0 && i < U.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 { format!("{b} B") } else { format!("{v:.1} {}", U[i]) }
}

/// Bytes in a tree. Links are not followed and count as nothing.
fn dir_size(p: &Path) -> u64 {
    let mut total = 0;
    let mut stack = vec![p.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(md) = fs::symlink_metadata(&d) else { continue };
        if is_link(&md) {
            continue;
        }
        if !md.is_dir() {
            total += md.len();
            continue;
        }
        if let Ok(rd) = fs::read_dir(&d) {
            stack.extend(rd.flatten().map(|e| e.path()));
        }
    }
    total
}

/// Is any file under `p` newer than `cutoff`? (Directories count only when
/// empty. An unreadable folder counts as newer: when unsure, keep.)
fn any_newer(p: &Path, cutoff: SystemTime) -> bool {
    let mut stack = vec![p.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(md) = fs::symlink_metadata(&d) else { return true };
        if is_link(&md) {
            continue;
        }
        if md.is_dir() {
            match fs::read_dir(&d) {
                Ok(rd) => {
                    let before = stack.len();
                    stack.extend(rd.flatten().map(|e| e.path()));
                    if stack.len() == before && md.modified().is_ok_and(|m| m > cutoff) {
                        return true;
                    }
                }
                Err(_) => return true,
            }
        } else if md.modified().map_or(true, |m| m > cutoff) {
            return true;
        }
    }
    false
}

fn ago(now: SystemTime, d: Duration) -> SystemTime {
    now.checked_sub(d).unwrap_or(SystemTime::UNIX_EPOCH)
}

/// Delete a tree without following links (a junction or symlink is unlinked,
/// never entered). Returns the bytes removed and what could not be removed.
///
/// The last line of defence for [`RECORDED`] folders: a file in one is stepped over (and the
/// folders above it stay), so a planning mistake can never lose a round's record. The
/// planners refuse such a folder first; this only says so if one got through.
fn remove_tree(p: &Path) -> (u64, Vec<String>) {
    let mut freed = 0;
    let mut errs = Vec::new();
    let mut kept = Some(0usize);
    remove_rec(p, &mut freed, &mut errs, &mut kept, Under::of_root(p));
    if let Some(n) = kept.filter(|n| *n > 0) {
        errs.push(format!("{}: {n} recorded round artefact file(s) left in place: {RECORDED_WORDS}", p.display()));
    }
    (freed, errs)
}

/// [`remove_tree`] with nothing stepped over: for the tests' own throwaway folders only.
#[cfg(test)]
fn remove_tree_all(p: &Path) -> (u64, Vec<String>) {
    let mut freed = 0;
    let mut errs = Vec::new();
    remove_rec(p, &mut freed, &mut errs, &mut None, Under::Plain);
    (freed, errs)
}

/// Where a path sits below the folder being removed, for [`find_recorded`]'s one
/// exception: a test fixture's round inside an engine test folder in a temp folder.
#[derive(Clone, Copy, PartialEq)]
enum Under {
    Plain,
    Temp,
    TestFolder,
}

impl Under {
    fn of_root(p: &Path) -> Self {
        if temp_named(&name_of(p)) { Under::Temp } else { Under::Plain }
    }
    fn child(self, name: &str, is_dir: bool) -> Self {
        match self {
            Under::TestFolder => Under::TestFolder,
            Under::Temp if is_dir && tool_temp_dir(name) => Under::TestFolder,
            _ if is_dir && temp_named(name) => Under::Temp,
            s => s,
        }
    }
}

/// `kept`: `Some(count)` steps over files in a [`RECORDED`] folder and counts them
/// (not in an engine test folder inside a temp folder: [`find_recorded`]).
fn remove_rec(p: &Path, freed: &mut u64, errs: &mut Vec<String>, kept: &mut Option<usize>, under: Under) {
    let md = match fs::symlink_metadata(p) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
        Err(e) => {
            errs.push(format!("{}: {e}", p.display()));
            return;
        }
    };
    if is_link(&md) {
        if fs::remove_file(p).or_else(|_| fs::remove_dir(p)).is_err() {
            errs.push(format!("{}: could not unlink", p.display()));
        }
        return;
    }
    if md.is_dir() {
        let before = *kept;
        if let Ok(rd) = fs::read_dir(p) {
            for e in rd.flatten() {
                let c = under.child(&name_of(&e.path()), e.file_type().is_ok_and(|t| t.is_dir()));
                remove_rec(&e.path(), freed, errs, kept, c);
            }
        }
        // A folder that still holds a kept file stays, without a second complaint.
        if *kept != before {
            return;
        }
        if let Err(e) = fs::remove_dir(p) {
            errs.push(format!("{}: {e}", p.display()));
        }
        return;
    }
    if let Some(n) = kept.as_mut()
        && under != Under::TestFolder
        && in_recorded(p)
    {
        *n += 1;
        return;
    }
    let len = md.len();
    let mut r = fs::remove_file(p);
    if r.is_err() {
        // A read-only file (git objects) blocks deletion on Windows.
        let mut perm = md.permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        perm.set_readonly(false);
        let _ = fs::set_permissions(p, perm);
        r = fs::remove_file(p);
    }
    match r {
        Ok(()) => *freed += len,
        Err(e) => errs.push(format!("{}: {e}", p.display())),
    }
}

// ---------------------------------------------------------------- git

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let o = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "core.quotepath=false"])
        .args(args)
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !o.status.success() {
        return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&o.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&o.stdout).trim_end().to_string())
}

fn git_code(dir: &Path, args: &[&str]) -> Option<i32> {
    Command::new("git").arg("-C").arg(dir).args(args).output().ok().and_then(|o| o.status.code())
}

#[derive(Clone, Debug)]
pub struct Wt {
    pub path: PathBuf,
    pub head: String,
    pub branch: Option<String>,
    pub locked: bool,
    pub bare: bool,
}

fn list_worktrees(dir: &Path) -> Result<Vec<Wt>, String> {
    let out = git(dir, &["worktree", "list", "--porcelain"])?;
    let mut v: Vec<Wt> = Vec::new();
    for line in out.lines() {
        if let Some(p) = line.strip_prefix("worktree ") {
            v.push(Wt { path: PathBuf::from(p), head: String::new(), branch: None, locked: false, bare: false });
        } else if let Some(w) = v.last_mut() {
            if let Some(h) = line.strip_prefix("HEAD ") {
                w.head = h.to_string();
            } else if let Some(b) = line.strip_prefix("branch ") {
                w.branch = Some(b.strip_prefix("refs/heads/").unwrap_or(b).to_string());
            } else if line == "locked" || line.starts_with("locked ") {
                w.locked = true;
            } else if line == "bare" {
                w.bare = true;
            }
        }
    }
    Ok(v)
}

fn is_ancestor(repo: &Path, a: &str, b: &str) -> Result<bool, String> {
    match git_code(repo, &["merge-base", "--is-ancestor", a, b]) {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(format!("git could not compare {a} with {b}")),
    }
}

fn is_tracked(repo: &Path, rel: &Path) -> bool {
    let rel = rel.to_string_lossy().replace('\\', "/");
    match git(repo, &["ls-files", "--", &rel]) {
        Ok(o) => !o.trim().is_empty(),
        // Unsure: treat as tracked, so nothing is deleted.
        Err(_) => true,
    }
}

impl Ctx {
    pub fn new(cwd: &Path, o: &PublicOpts) -> Result<Ctx, Fail> {
        let start = o.repo.as_deref().unwrap_or(cwd);
        let wts = list_worktrees(start).map_err(|e| Fail::Error(format!("not in a git repository ({e})")))?;
        let main = wts.first().ok_or_else(|| Fail::Error("git lists no worktree".into()))?;
        let repo = canon(&main.path);
        let main_ref = match (&o.main, &main.branch) {
            (Some(m), _) => format!("refs/heads/{m}"),
            (None, Some(b)) => format!("refs/heads/{b}"),
            (None, None) => "HEAD".to_string(),
        };
        if main_ref != "HEAD" && git_code(&repo, &["rev-parse", "--verify", "--quiet", &main_ref]) != Some(0) {
            return Err(Fail::Error(format!("the main branch {main_ref} does not exist")));
        }
        let mut roots: Vec<PathBuf> = vec![repo.join(".evani").join("worktrees")];
        // The sibling convention: a folder named `evani-wt` next to the main folder.
        if let Some(par) = repo.parent() {
            roots.push(par.join("evani-wt"));
        }
        roots.extend(o.roots.iter().cloned());
        if let Some(env) = std::env::var_os(ROOTS_ENV) {
            roots.extend(std::env::split_paths(&env));
        }
        roots.extend(read_lines(&repo.join(ROOTS_FILE)).into_iter().map(PathBuf::from));
        let mut canon_roots: Vec<PathBuf> = Vec::new();
        for r in roots {
            let c = canon(&r);
            // A root that holds the main folder (or is a drive root) would allow anything.
            if inside(&repo, &c) && !same(&repo, &c) || c.components().count() < 3 || same(&c, &repo) {
                return Err(Fail::Error(format!("--root {}: a side folder must not be the main folder, hold it, or be a drive root", c.display())));
            }
            if !canon_roots.iter().any(|x| same(x, &c)) {
                canon_roots.push(c);
            }
        }
        Ok(Ctx { repo, roots: canon_roots, now: SystemTime::now(), main_ref, days: o.days.unwrap_or(DEFAULT_DAYS) })
    }

    fn recent_cutoff(&self) -> SystemTime {
        ago(self.now, Duration::from_secs(RECENT_HOURS * 3600))
    }

    fn age_cutoff(&self) -> SystemTime {
        ago(self.now, Duration::from_secs(self.days * 86400))
    }
}

/// What [`Ctx::new`] needs from the command line.
#[derive(Default, Clone)]
pub struct PublicOpts {
    pub repo: Option<PathBuf>,
    pub main: Option<String>,
    pub roots: Vec<PathBuf>,
    pub days: Option<u64>,
}

fn read_lines(p: &Path) -> Vec<String> {
    fs::read_to_string(p)
        .map(|s| s.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(String::from).collect())
        .unwrap_or_default()
}

// ---------------------------------------------------------------- the safety rules

/// May this path be deleted at all? Returns its canonical form.
/// Refuses: links, `.vibedeck`, `.git`, the main folder or a side folder
/// itself, anything git tracks, anything in the main folder outside
/// `.evani/` and `target/`, anything outside the main folder and the side
/// folders. Used for every path a command is about to delete.
pub fn guard(ctx: &Ctx, p: &Path) -> Result<PathBuf, Fail> {
    if fs::symlink_metadata(p).is_ok_and(|md| is_link(&md)) {
        return refuse(format!("{} is a link (a junction or symlink); it is never followed or deleted here", p.display()));
    }
    let c = canon(p);
    for bad in [".vibedeck", ".git"] {
        if has_component(p, bad) || has_component(&c, bad) {
            return refuse(format!("{}: {bad} is never touched", p.display()));
        }
    }
    if same(&c, &ctx.repo) || inside(&ctx.repo, &c) {
        return refuse(format!("{} is, or holds, the main folder", c.display()));
    }
    if ctx.roots.iter().any(|r| same(r, &c) || inside(r, &c)) {
        return refuse(format!("{} is a side folder itself (or holds one); only what is inside it can be removed", c.display()));
    }
    if inside(&c, &ctx.repo) {
        let rel = c.strip_prefix(&ctx.repo).map(Path::to_path_buf).unwrap_or_else(|_| {
            // Case differences on Windows: strip by length.
            let n = ctx.repo.components().count();
            c.components().skip(n).collect()
        });
        let first = rel.components().next().map(|x| x.as_os_str().to_string_lossy().to_lowercase()).unwrap_or_default();
        if !(first == ".evani" || first == "target") || rel.components().count() < 2 {
            return refuse(format!("{} is inside the main folder but not inside its .evani or target folder", c.display()));
        }
        if is_tracked(&ctx.repo, &rel) {
            return refuse(format!("{} holds git-tracked files", c.display()));
        }
        if first == ".evani" {
            if rel.components().any(|x| matches!(x, std::path::Component::ParentDir)) {
                return refuse(format!("{} has a `..` in it", c.display()));
            }
            // Evidence and deliverables live in `.evani/` too (round pictures, milestone
            // shots, commons work, publish packs, registries). Only scratch and side
            // worktrees may be removed there; everything else is kept, whatever
            // `tidy-keep.txt` says.
            let second = rel.components().nth(1).map(|x| x.as_os_str().to_string_lossy().to_lowercase()).unwrap_or_default();
            if !REMOVABLE_IN_EVANI.contains(&second.as_str()) {
                return refuse(format!(
                    "{} is protected: `.evani/{second}` holds saved evidence or deliverables (pictures, shots, packs, registries), not scratch; tidy only removes `.evani/tmp` and `.evani/worktrees`",
                    c.display()
                ));
            }
        }
        return Ok(c);
    }
    if ctx.roots.iter().any(|r| inside(&c, r)) {
        return Ok(c);
    }
    refuse(format!("{} is outside the main folder and the side worktree folders ({})", c.display(), ctx.roots.iter().map(|r| r.display().to_string()).collect::<Vec<_>>().join(", ")))
}

/// Files that are source in the widest sense: code, shaders, build scripts, recipes,
/// models, documents and packages. Never deleted, wherever they are (outside build output).
const SOURCE_EXT: &[&str] = &[
    "rs", "toml", "js", "mjs", "cjs", "ts", "tsx", "jsx", "py", "rb", "go", "java", "c", "h", "cpp", "hpp", "cs", "sh", "ps1", "bat", "cmd", "wgsl", "glsl", "hlsl", "html", "htm",
    "css", "scss", "vue", "sql", "yaml", "yml", "ron", "xml", "md", "rst", "docx", "pdf", "glb", "gltf", "fbx", "obj", "blend", "zip", "evanipack", "ttf", "otf", "woff", "woff2",
    "ktx2", "hdr", "exr",
];
/// Pictures, recorded data and sound: evidence when they are kept somewhere that is not
/// scratch, test output when they sit in a `tmp` or build folder (see `plain_output`).
const EVIDENCE_EXT: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "svg", "json", "jsonl", "csv", "mp4", "webm"];
/// Folders whose whole content a build, install or tool makes again.
fn build_output_dir(n: &str) -> bool {
    let l = n.to_lowercase();
    l == "target" || l.starts_with("target-") || l == "node_modules" || l == "dist" || l == "build" || l == ".cache" || l == "__pycache__" || l == ".git" || l == ".gradle"
}

/// A folder named like a build output folder (`target`, `target-x`, `x-target`, `dist`, ...): its content is the build's.
fn target_named(p: &Path) -> bool {
    let n = name_of(p);
    build_output_dir(&n) || n.to_lowercase().ends_with("-target")
}

/// The stamp `cargo xtask commons fly` writes beside a scene's generated
/// fly-around page (commons_fly.rs `SITE_FORMAT`).
pub const FLY_SITE_STAMP: (&str, &str) = ("evani-fly.json", "evani-fly-site/1");

/// A scene's generated fly-around page (2026-12-08): a folder `commons fly`
/// built (its `evani-fly.json` stamp says `evani-fly-site/1`). Its page,
/// scripts and wasm are the web build's output, made again by the same
/// command, never source, wherever the folder sits.
pub fn is_fly_site(dir: &Path) -> bool {
    let stamp = dir.join(FLY_SITE_STAMP.0);
    fs::symlink_metadata(&stamp).is_ok_and(|m| m.is_file() && m.len() < 1 << 20)
        && fs::read(&stamp).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).is_some_and(|v| v["format"].as_str() == Some(FLY_SITE_STAMP.1))
}

/// Name prefixes of the throwaway folders the engine's own tests and tools
/// make in the system temp folder (`std::env::temp_dir()`, `os.tmpdir()`):
/// every Rust test's begins `evani-`; the studio scripts' are
/// tools/studio's `mkdtemp` prefixes. Inside a temp folder they are test
/// output (fixture copies of the engine, review specs), not anyone's source.
pub const TOOL_TEMP_PREFIXES: &[&str] = &["evani-", "visual-review-", "review-backup-", "scene-setup-dist-"];

/// A folder the engine's tests or tools made in a temp folder.
fn tool_temp_dir(name: &str) -> bool {
    let l = name.to_lowercase();
    TOOL_TEMP_PREFIXES.iter().any(|p| l.starts_with(p) && l.len() > p.len())
}

/// Script kinds a job writes to drive its commands (its `env.sh`, `run.sh`).
const WRAPPER_EXT: &[&str] = &["sh", "ps1", "cmd", "bat"];

/// A job's own wrapper script at the top of its temp folder `root`: a shell
/// or PowerShell script there whose text names `root` itself (it sets the
/// job's TEMP to it, or runs a sibling script from it). Job scratch, like the
/// temp folder it drives.
fn job_wrapper(root: &Path, file: &Path) -> bool {
    let ext = file.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
    if !WRAPPER_EXT.contains(&ext.as_str()) || fs::metadata(file).map_or(true, |m| m.len() > 64 * 1024) {
        return false;
    }
    let Ok(text) = fs::read_to_string(file) else { return false };
    let text = text.replace('\\', "/").to_lowercase();
    let full = root.to_string_lossy().replace('\\', "/").to_lowercase();
    let full = full.trim_start_matches("//?/").trim_end_matches('/');
    let name = name_of(root).to_lowercase();
    // The full path, or (from Git Bash) `/e/...` for `E:/...`, or a path
    // ending in the folder's own name (a short or differently cased spelling
    // of its parents).
    let posix = full.split_once(":/").map(|(d, rest)| format!("/{d}/{rest}"));
    let needle = format!("/{name}");
    let names_it = !name.is_empty()
        && text.match_indices(&needle).any(|(i, _)| text[i + needle.len()..].chars().next().is_none_or(|c| !(c.is_alphanumeric() || matches!(c, '.' | '-' | '_'))));
    text.contains(full) || posix.is_some_and(|p| text.contains(&p)) || names_it
}

/// A temp folder's own name: `tmp`, `temp`, `tmp-x`, `x-tmp`, `x.tmp`.
fn temp_named(n: &str) -> bool {
    let l = n.to_lowercase();
    l == "tmp" || l == "temp" || l.starts_with("tmp-") || l.ends_with("-tmp") || l.ends_with(".tmp")
}

/// First file in `dir` that must not be deleted: a source file (`SOURCE_EXT`), or a
/// picture or data file outside scratch (`tmp`) folders, or any file under `.evani/shots`.
/// Build output is skipped; links are never followed. With `tracked` (a worktree: the
/// files git has), a file git holds is safe and skipped. `scratch`: `dir` is itself a
/// scratch folder (`.evani/tmp/<x>`, `tmp-*`). Not configurable.
fn find_unsaved_source(dir: &Path, tracked: Option<&BTreeSet<String>>, scratch: bool) -> Option<PathBuf> {
    if fs::symlink_metadata(dir).is_ok_and(|md| md.is_file()) {
        let ext = dir.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
        return (SOURCE_EXT.contains(&ext.as_str()) || (!scratch && EVIDENCE_EXT.contains(&ext.as_str()))).then(|| dir.to_path_buf());
    }
    // A generated fly-around page is build output as a whole.
    if is_fly_site(dir) {
        return None;
    }
    let mut stack: Vec<(PathBuf, String, bool, bool)> = vec![(dir.to_path_buf(), String::new(), scratch, false)];
    while let Some((d, rel, in_tmp, in_shots)) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let Ok(md) = fs::symlink_metadata(&p) else { continue };
            if is_link(&md) {
                continue;
            }
            let n = name_of(&p);
            let nl = n.to_lowercase();
            let r = if rel.is_empty() { n.clone() } else { format!("{rel}/{n}") };
            if md.is_dir() {
                if build_output_dir(&n) {
                    continue;
                }
                // A generated fly-around page anywhere, and the engine's own
                // test and tool folders in a temp folder: output, not source.
                if !in_shots && (is_fly_site(&p) || (in_tmp && tool_temp_dir(&n))) {
                    continue;
                }
                let shots = in_shots || (r.to_lowercase().ends_with(".evani/shots") || r.eq_ignore_ascii_case(".evani/shots"));
                let tmp = in_tmp || temp_named(&nl);
                stack.push((p, r, tmp, shots));
                continue;
            }
            if tracked.is_some_and(|t| t.contains(&r)) {
                continue;
            }
            // A job's own wrapper scripts at the top of its temp folder.
            if in_tmp && !in_shots && d.as_path() == dir && job_wrapper(dir, &p) {
                continue;
            }
            let ext = p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
            if in_shots || SOURCE_EXT.contains(&ext.as_str()) || (!in_tmp && EVIDENCE_EXT.contains(&ext.as_str())) {
                return Some(p);
            }
        }
    }
    None
}

fn tracked_files(dir: &Path) -> BTreeSet<String> {
    git(dir, &["ls-files", "-z"]).map(|s| s.split('\0').filter(|x| !x.is_empty()).map(|x| x.replace('\\', "/")).collect()).unwrap_or_default()
}

/// Is a running helper or thread holding this folder? (`.in-use` file in it,
/// or its name, path or branch in `.evani/tmp/tidy-in-use.txt`.)
pub fn in_use(ctx: &Ctx, c: &Path, branch: Option<&str>) -> Option<String> {
    if c.join(IN_USE_MARKER).exists() {
        return Some(format!("it has a {IN_USE_MARKER} marker"));
    }
    for line in read_lines(&ctx.repo.join(IN_USE_FILE)) {
        let l = line.replace('\\', "/");
        let name = name_of(c);
        if l.eq_ignore_ascii_case(&name) || branch.is_some_and(|b| l == b) || same(&canon(Path::new(&line)), c) {
            return Some(format!("it is listed in {IN_USE_FILE} ({line})"));
        }
    }
    None
}

fn kept(ctx: &Ctx, rel: &str, name: &str) -> bool {
    read_lines(&ctx.repo.join(KEEP_FILE)).iter().any(|l| {
        let l = l.replace('\\', "/");
        l.eq_ignore_ascii_case(rel) || l.eq_ignore_ascii_case(name)
    })
}

fn tokens(s: &str) -> BTreeSet<String> {
    s.split(|c: char| !c.is_alphanumeric()).filter(|t| !t.is_empty()).map(str::to_lowercase).collect()
}

// ---------------------------------------------------------------- tidy worktree

#[derive(Clone, Debug)]
pub struct Item {
    pub path: PathBuf,
    pub bytes: u64,
}

#[derive(Clone, Debug)]
pub struct WtPlan {
    pub path: PathBuf,
    pub missing: bool,
    pub branch: Option<String>,
    pub delete_branch: bool,
    /// Build and temp folders of this worktree outside it, with the folder itself last.
    pub extras: Vec<Item>,
    pub bytes: u64,
    pub merged: bool,
    /// Only the build and temp folders go; the worktree and its branch stay.
    pub builds_only: bool,
}

/// `col<digits>`: the column number word in a build folder's name.
fn col_word(t: &BTreeSet<String>) -> Option<String> {
    t.iter().find(|w| w.strip_prefix("col").is_some_and(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()))).cloned()
}

/// Build and temp folders that belong to a worktree: `target-<name>`,
/// `tmp-<name>` (and `<name>-target`, `<name>-tmp`, `<name>.tmp`) beside it, plus any
/// `target-`/`tmp-` folder whose words (two or more) all occur in this
/// worktree's name or branch and in no other worktree's.
fn sibling_extras(ctx: &Ctx, wt: &Wt, all: &[Wt]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let Some(parent) = wt.path.parent() else { return out };
    let name = name_of(&wt.path);
    for c in [format!("target-{name}"), format!("tmp-{name}"), format!("{name}-target"), format!("{name}-tmp"), format!("{name}.tmp")] {
        let p = parent.join(c);
        if p.exists() {
            out.push(p);
        }
    }
    let Ok(rd) = fs::read_dir(parent) else { return out };
    let names_of = |w: &Wt| {
        let mut t = tokens(&name_of(&w.path));
        if let Some(b) = &w.branch {
            t.extend(tokens(b));
        }
        t
    };
    let mine = names_of(wt);
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        let Some(rest) = n.strip_prefix("target-").or_else(|| n.strip_prefix("tmp-")) else { continue };
        let t = tokens(rest);
        // `target-col<N>-<run>` / `tmp-col<N>-<run>` (docs/ASSET_STUDIO_GUIDE.md 1.1): the run word
        // is not in the worktree's name, so the column number alone claims it, when exactly one
        // worktree carries that number.
        let col = col_word(&t).filter(|c| mine.contains(c));
        if ((t.len() < 2 || !t.is_subset(&mine)) && col.is_none()) || out.iter().any(|x| same(x, &e.path())) {
            continue;
        }
        let claims = |o: &Wt| match &col {
            Some(c) => names_of(o).contains(c),
            None => t.is_subset(&names_of(o)),
        };
        let others = all.iter().filter(|o| !same(&canon(&o.path), &canon(&wt.path))).filter(|o| claims(o)).count();
        if others == 0 && e.file_type().is_ok_and(|ft| ft.is_dir()) {
            out.push(e.path());
        }
    }
    let _ = ctx;
    out
}

fn status_dirty(path: &Path) -> bool {
    match git(path, &["status", "--porcelain"]) {
        Ok(s) => s.lines().any(|l| l[l.len().min(3)..].trim_matches('"') != IN_USE_MARKER),
        Err(_) => true,
    }
}

fn find_wt<'a>(ctx: &Ctx, all: &'a [Wt], target: &str) -> Result<&'a Wt, Fail> {
    let p = Path::new(target);
    let as_path = canon(p);
    if let Some(w) = all.iter().find(|w| same(&canon(&w.path), &as_path)) {
        return Ok(w);
    }
    if let Some(w) = all.iter().find(|w| w.branch.as_deref() == Some(target)) {
        return Ok(w);
    }
    if p.exists() {
        // A real folder that is not a worktree of this repository.
        guard(ctx, p)?;
        return refuse(format!("{} is not a worktree of this repository (it is a plain folder: `tidy sweep` handles leftovers)", as_path.display()));
    }
    Err(Fail::Error(format!("no worktree or branch `{target}` in this repository")))
}

/// Check everything and say what removing this worktree would delete.
/// Refuses (nothing deleted) when a safety rule says no.
pub fn plan_worktree(ctx: &Ctx, target: &str, pol: Policy, also: &[PathBuf]) -> Result<WtPlan, Fail> {
    let all = list_worktrees(&ctx.repo)?;
    let wt = find_wt(ctx, &all, target)?.clone();
    plan_for(ctx, &all, &wt, pol, also)
}

fn plan_for(ctx: &Ctx, all: &[Wt], wt: &Wt, pol: Policy, also: &[PathBuf]) -> Result<WtPlan, Fail> {
    let cpath = canon(&wt.path);
    if same(&cpath, &ctx.repo) || all.first().is_some_and(|m| same(&canon(&m.path), &cpath)) {
        return refuse("that is the main checkout, never removed");
    }
    if wt.bare {
        return refuse("a bare repository entry is never removed");
    }
    let exists = wt.path.exists();
    let c = guard(ctx, &wt.path)?;
    if !exists && !wt.path.parent().is_some_and(Path::is_dir) {
        return refuse(format!("{} is missing and so is the folder that held it (an unplugged drive?); its git entry is left alone", c.display()));
    }
    if wt.locked {
        return refuse(format!("{} is locked (git worktree lock); unlock it first if it is really finished", c.display()));
    }
    if let Some(why) = in_use(ctx, &c, wt.branch.as_deref()) {
        return refuse(format!("{} is in use: {why}", c.display()));
    }
    // Merged into the main branch (or, with no branch, its commit is).
    let tip = wt.branch.as_ref().map_or_else(|| wt.head.clone(), |b| format!("refs/heads/{b}"));
    // `--builds-only` never touches the worktree or its branch, so what it holds is not at risk.
    let bo = pol.builds_only;
    let merged = !bo && is_ancestor(&ctx.repo, &tip, &ctx.main_ref)?;
    // A missing folder holds no work: forgetting its git entry loses nothing (the branch stays unless merged).
    if exists && !bo && !merged && !pol.abandoned {
        return refuse(format!(
            "{} is not merged into {}: its work would be lost. Merge it, or pass --abandoned to throw that work away",
            wt.branch.as_deref().unwrap_or("this detached worktree"),
            ctx.main_ref.trim_start_matches("refs/heads/")
        ));
    }
    if exists && !bo && !pol.abandoned && status_dirty(&c) {
        return refuse(format!("{} has uncommitted or untracked files; commit or discard them, or pass --abandoned", c.display()));
    }
    // A round's record is never thrown away with the copy that made it, `--abandoned` or not.
    if exists && !bo && let Some(hit) = find_recorded(&c) {
        return refuse(format!(
            "{} holds a recorded round artefact ({}): {RECORDED_WORDS}. Move it into the main folder's `.evani` first, then run this again",
            c.display(),
            hit.display()
        ));
    }
    // Source files git does not hold (git-ignored code, recipes, packages, round pictures
    // under `.evani/shots`) would be lost with the folder: kept, unless thrown away on purpose.
    if exists
        && !bo
        && !pol.abandoned
        && let Some(hit) = find_unsaved_source(&c, Some(&tracked_files(&c)), false)
    {
        return refuse(format!(
            "{} holds a source or evidence file git does not have ({}): source files are never deleted. Copy or commit it first, or pass --abandoned if it is truly thrown away",
            c.display(),
            hit.display()
        ));
    }
    let cutoff = ctx.recent_cutoff();
    if exists && !bo && !pol.force_recent && any_newer(&c, cutoff) {
        return refuse(format!("{} was changed in the last {RECENT_HOURS} hours (a job may still be using it); pass --force-recent if it is yours and finished", c.display()));
    }
    let admin_recent = |w: &Wt| -> bool {
        // git's own bookkeeping for this worktree: HEAD, index and logs change when it is used.
        let name = name_of(&w.path);
        let dir = ctx.repo.join(".git").join("worktrees").join(name);
        dir.is_dir() && any_newer(&dir, cutoff)
    };
    if exists && !bo && !pol.force_recent && admin_recent(wt) {
        return refuse(format!("git used {} in the last {RECENT_HOURS} hours; pass --force-recent if it is yours and finished", c.display()));
    }

    let mut cands = sibling_extras(ctx, wt, all);
    for a in also {
        cands.push(a.clone());
    }
    let mut extras: Vec<Item> = Vec::new();
    for e in cands {
        let ce = guard(ctx, &e)?;
        if extras.iter().any(|x| same(&x.path, &ce)) || inside(&ce, &c) || inside(&c, &ce) {
            continue;
        }
        if let Some(why) = in_use(ctx, &ce, None) {
            return refuse(format!("{} is in use: {why}", ce.display()));
        }
        if let Some(hit) = find_recorded(&ce) {
            return refuse(format!("{} holds a recorded round artefact ({}): {RECORDED_WORDS}", ce.display(), hit.display()));
        }
        if let Some(hit) = (!target_named(&ce)).then(|| find_unsaved_source(&ce, None, true)).flatten() {
            return refuse(format!("{} holds a source file ({}): source files are never deleted", ce.display(), hit.display()));
        }
        if !pol.force_recent && any_newer(&ce, cutoff) {
            return refuse(format!("{} was changed in the last {RECENT_HOURS} hours; pass --force-recent if it is yours and finished", ce.display()));
        }
        extras.push(Item { bytes: dir_size(&ce), path: ce });
    }
    let bytes = if exists && !bo { dir_size(&c) } else { 0 };
    // The branch goes only when merged (or abandoned), and never the main branch or one in use elsewhere.
    let delete_branch = !bo
        && (merged || pol.abandoned)
        && wt.branch.as_ref().is_some_and(|b| {
            format!("refs/heads/{b}") != ctx.main_ref && !all.iter().any(|o| !same(&canon(&o.path), &cpath) && o.branch.as_deref() == Some(b))
        });
    Ok(WtPlan { path: c, missing: !exists, branch: wt.branch.clone(), delete_branch, extras, bytes, merged, builds_only: bo })
}

#[derive(Default, Debug)]
pub struct Outcome {
    pub lines: Vec<String>,
    pub freed: u64,
    pub errors: Vec<String>,
}

/// Do a [`WtPlan`]. Deletes the folder (never following links), forgets the
/// worktree in git, deletes the branch if the plan says so, then the
/// build/temp folders. A folder that could not be fully deleted keeps its
/// git entry and branch, so a later run can finish it.
pub fn apply_worktree(ctx: &Ctx, plan: &WtPlan, out: &mut Outcome) {
    // A folder cannot be deleted while it is the working directory.
    if std::env::current_dir().is_ok_and(|d| inside(&canon(&d), &plan.path)) {
        let _ = std::env::set_current_dir(&ctx.repo);
    }
    let mut folder_gone = true;
    if plan.builds_only {
        out.lines.push(format!("kept worktree {} and its branch (builds only)", plan.path.display()));
    } else if !plan.missing {
        let (f, errs) = remove_tree(&plan.path);
        out.freed += f;
        folder_gone = !plan.path.exists();
        if folder_gone {
            out.lines.push(format!("removed worktree {} ({})", plan.path.display(), human(f)));
        }
        out.errors.extend(errs);
    }
    if plan.builds_only {
        // Nothing more to say: the worktree and its branch were never in play.
    } else if folder_gone {
        // `--force --force` also forgets a missing or locked entry.
        let _ = git(&ctx.repo, &["worktree", "remove", "--force", "--force", &plan.path.to_string_lossy()]);
        if let (true, Some(b)) = (plan.delete_branch, &plan.branch) {
            match git(&ctx.repo, &["branch", "-D", b]) {
                Ok(_) => out.lines.push(format!("deleted branch {b} ({})", if plan.merged { "merged" } else { "abandoned" })),
                Err(e) => out.errors.push(e),
            }
        } else if let Some(b) = &plan.branch {
            out.lines.push(format!("kept branch {b}"));
        }
    } else {
        out.lines.push("worktree folder not fully removed: its git entry and branch stay for the next run".into());
    }
    for x in &plan.extras {
        let (f, errs) = remove_tree(&x.path);
        out.freed += f;
        out.errors.extend(errs);
        if !x.path.exists() {
            out.lines.push(format!("removed {} ({})", x.path.display(), human(f)));
        }
    }
}

// ---------------------------------------------------------------- tidy sweep

#[derive(Clone, Debug)]
pub struct SweepItem {
    pub kind: &'static str,
    pub path: PathBuf,
    pub bytes: u64,
    /// `None`: would be removed. `Some(why)`: kept, and why.
    pub kept: Option<String>,
    pub wt: Option<WtPlan>,
}

#[derive(Clone)]
enum Spec {
    Worktree(Wt),
    Orphan(PathBuf),
    Leftover(PathBuf),
    Stale(PathBuf, String),
    Junk(PathBuf, bool),
}

fn item(kind: &'static str, path: &Path, kept: Option<String>) -> SweepItem {
    SweepItem { kind, bytes: if path.exists() { dir_size(path) } else { 0 }, path: path.to_path_buf(), kept, wt: None }
}

/// A leftover that holds only what a build or install makes again.
fn only_regenerable(p: &Path) -> bool {
    const OK: [&str; 7] = ["target", "node_modules", "dist", ".evani", "tmp", "temp", "build"];
    match fs::read_dir(p) {
        Ok(rd) => rd.flatten().all(|e| OK.contains(&e.file_name().to_string_lossy().to_lowercase().as_str())),
        Err(_) => false,
    }
}

fn plan_spec(ctx: &Ctx, all: &[Wt], spec: &Spec, pol: Policy) -> SweepItem {
    let guarded = |p: &Path| -> Result<PathBuf, String> {
        guard(ctx, p).map_err(|f| match f {
            Fail::Refused(m) | Fail::Error(m) => m,
        })
    };
    match spec {
        Spec::Worktree(wt) => {
            // A worktree with no commits of its own may have just been made: wait the full age.
            let tip = wt.branch.as_ref().map_or_else(|| wt.head.clone(), |b| format!("refs/heads/{b}"));
            let empty = git(&ctx.repo, &["rev-parse", &tip]).ok() == git(&ctx.repo, &["rev-parse", &ctx.main_ref]).ok();
            let mut it = SweepItem { kind: "worktree", path: wt.path.clone(), bytes: 0, kept: None, wt: None };
            match plan_for(ctx, all, wt, pol, &[]) {
                Err(Fail::Refused(m) | Fail::Error(m)) => it.kept = Some(m),
                Ok(plan) => {
                    if empty && !pol.force_recent && plan.bytes > 0 && any_newer(&plan.path, ctx.age_cutoff()) {
                        it.kept = Some(format!("no commits of its own and used in the last {} days (it may be just started)", ctx.days));
                    } else {
                        it.bytes = plan.bytes + plan.extras.iter().map(|x| x.bytes).sum::<u64>();
                        it.wt = Some(plan);
                    }
                }
            }
            if it.kept.is_some() && wt.path.exists() {
                it.bytes = dir_size(&wt.path);
            }
            it
        }
        Spec::Orphan(p) | Spec::Leftover(p) => {
            let kind = if matches!(spec, Spec::Orphan(_)) { "orphan build/temp folder" } else { "leftover folder" };
            let mut it = item(kind, p, None);
            it.kept = guarded(p).err();
            if it.kept.is_none() {
                let c = canon(p);
                if let Some(hit) = find_recorded(&c) {
                    it.kept = Some(format!("holds a recorded round artefact ({}): {RECORDED_WORDS}", hit.display()));
                } else if let Some(why) = in_use(ctx, &c, None) {
                    it.kept = Some(format!("in use: {why}"));
                } else if !pol.force_recent && any_newer(&c, ctx.age_cutoff()) {
                    it.kept = Some(format!("changed in the last {} days", ctx.days));
                } else if c.join(".git").exists() {
                    it.kept = Some("holds a git working copy: use `tidy worktree`".into());
                } else if let Some(hit) = (!target_named(&c))
                    .then(|| find_unsaved_source(&c, None, true))
                    .flatten()
                {
                    it.kept = Some(format!("holds a source file ({}): source files are never deleted", hit.display()));
                }
            }
            it
        }
        Spec::Stale(p, rel) => {
            let mut it = item("scratch/screenshots", p, None);
            it.kept = guarded(p).err();
            if it.kept.is_none() {
                let c = canon(p);
                if let Some(hit) = find_recorded(&c) {
                    it.kept = Some(format!("holds a recorded round artefact ({}): {RECORDED_WORDS}", hit.display()));
                } else if kept(ctx, rel, &name_of(p)) {
                    it.kept = Some(format!("named in {KEEP_FILE}"));
                } else if let Some(why) = in_use(ctx, &c, None) {
                    it.kept = Some(format!("in use: {why}"));
                } else if c.join(".git").exists() {
                    it.kept = Some("holds a git working copy: use `tidy worktree`".into());
                } else if any_newer(&c, ctx.age_cutoff()) {
                    it.kept = Some(format!("changed in the last {} days", ctx.days));
                } else if let Some(hit) = find_unsaved_source(&c, None, true) {
                    it.kept = Some(format!("holds a source file ({}): source files are never deleted", hit.display()));
                }
            }
            it
        }
        Spec::Junk(p, allowed) => {
            let mut it = item("root junk", p, None);
            if !allowed {
                it.kept = Some("removed only with --junk".into());
            } else if kept(ctx, &name_of(p), &name_of(p)) {
                it.kept = Some(format!("named in {KEEP_FILE}"));
            } else if is_tracked(&ctx.repo, Path::new(&name_of(p))) {
                it.kept = Some("git-tracked".into());
            } else if any_newer(p, ctx.age_cutoff()) {
                it.kept = Some(format!("changed in the last {} days", ctx.days));
            }
            it
        }
    }
}

fn junk_name(n: &str) -> bool {
    let l = n.to_lowercase();
    n.starts_with('-') || l == "nul" || l.ends_with(".tmp") || l.ends_with(".orig") || l.ends_with(".rej") || l.ends_with(".log")
}

fn specs(ctx: &Ctx, all: &[Wt], junk: bool) -> Vec<Spec> {
    let mut v: Vec<Spec> = Vec::new();
    let registered: Vec<PathBuf> = all.iter().map(|w| canon(&w.path)).collect();
    let is_reg = |p: &Path| registered.iter().any(|r| same(r, &canon(p)));
    // 1. Worktrees git lists (those outside the allowed folders come out as "kept").
    for w in all.iter().skip(1) {
        v.push(Spec::Worktree(w.clone()));
    }
    // 2. Orphan build/temp folders and leftover shells in the side folders.
    for r in &ctx.roots {
        let Ok(rd) = fs::read_dir(r) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let Ok(md) = fs::symlink_metadata(&p) else { continue };
            if is_link(&md) || !md.is_dir() || is_reg(&p) {
                continue;
            }
            let n = name_of(&p).to_lowercase();
            // (`<name>.tmp`: a job's TEMP folder named after its worktree, 2026-12-08.)
            let buildish = n.starts_with("target") || n.starts_with("tmp") || n.ends_with("-target") || n.ends_with("-tmp") || n.ends_with(".tmp");
            if buildish {
                let rest = n.strip_prefix("target-").or_else(|| n.strip_prefix("tmp-")).unwrap_or(&n);
                let t = tokens(rest);
                let matches_wt = !t.is_empty()
                    && all.iter().any(|w| {
                        let mut wt = tokens(&name_of(&w.path));
                        if let Some(b) = &w.branch {
                            wt.extend(tokens(b));
                        }
                        // A worktree named in the folder name, or all of the folder's words in the worktree's.
                        n.contains(&name_of(&w.path).to_lowercase()) || t.is_subset(&wt)
                    });
                if !matches_wt {
                    v.push(Spec::Orphan(p));
                }
            } else if only_regenerable(&p) || fs::read_dir(&p).is_ok_and(|mut d| d.next().is_none()) {
                v.push(Spec::Leftover(p));
            }
        }
    }
    // 3. Old scratch and screenshots of the main folder.
    let evani = ctx.repo.join(".evani");
    // `.evani/shots` is saved evidence (Asset Studio round pictures, milestone shots):
    // never a candidate. It is listed once, as one `keep` line, so the dry run shows it.
    let shots = evani.join("shots");
    if shots.is_dir() {
        v.push(Spec::Stale(shots, "shots".into()));
    }
    if let Ok(rd) = fs::read_dir(evani.join("tmp")) {
        for e in rd.flatten() {
            let p = e.path();
            let n = name_of(&p);
            let nl = n.to_lowercase();
            if nl == "tidy-keep.txt" || nl == "tidy-in-use.txt" || nl.ends_with(".lock") || is_reg(&p) {
                continue;
            }
            v.push(Spec::Stale(p, format!("tmp/{n}")));
        }
    }
    // 4. Junk files in the main folder's root.
    if let Ok(rd) = fs::read_dir(&ctx.repo) {
        for e in rd.flatten() {
            let n = name_of(&e.path());
            if e.file_type().is_ok_and(|t| t.is_file()) && junk_name(&n) {
                v.push(Spec::Junk(e.path(), junk));
            }
        }
    }
    v
}

pub fn sweep_plan(ctx: &Ctx, pol: Policy, junk: bool) -> Result<Vec<SweepItem>, Fail> {
    let all = list_worktrees(&ctx.repo)?;
    Ok(specs(ctx, &all, junk).iter().map(|s| plan_spec(ctx, &all, s, pol)).collect())
}

/// Plan, then delete each item that is still eligible when its turn comes.
pub fn sweep_apply(ctx: &Ctx, pol: Policy, junk: bool, out: &mut Outcome) -> Result<Vec<SweepItem>, Fail> {
    let all = list_worktrees(&ctx.repo)?;
    let list = specs(ctx, &all, junk);
    let mut done = Vec::new();
    for s in &list {
        // Everything is asked again as it stands now, just before the removal.
        let mut it = plan_spec(ctx, &all, s, pol);
        if it.kept.is_none() {
            match (s, &it.wt) {
                (_, Some(plan)) => apply_worktree(ctx, plan, out),
                (_, None) => {
                    let (f, errs) = remove_tree(&it.path);
                    out.freed += f;
                    out.errors.extend(errs);
                    if !it.path.exists() {
                        out.lines.push(format!("removed {} ({})", it.path.display(), human(f)));
                    }
                }
            }
        }
        if it.kept.is_some() {
            it.wt = None;
        }
        done.push(it);
    }
    Ok(done)
}

// ---------------------------------------------------------------- tidy report

#[derive(Debug, Clone)]
pub struct Group {
    pub name: String,
    pub bytes: u64,
    pub count: usize,
}

pub fn report_groups(ctx: &Ctx) -> Result<Vec<Group>, Fail> {
    let all = list_worktrees(&ctx.repo)?;
    let mut g: Vec<Group> = Vec::new();
    let mut add = |name: String, bytes: u64, count: usize| {
        if bytes > 0 || count > 0 {
            g.push(Group { name, bytes, count });
        }
    };
    let (mut other, mut n_other) = (0u64, 0usize);
    let skip = [".git", "target", ".vibedeck", ".evani"];
    if let Ok(rd) = fs::read_dir(&ctx.repo) {
        for e in rd.flatten() {
            let n = name_of(&e.path());
            if skip.contains(&n.as_str()) {
                continue;
            }
            other += dir_size(&e.path());
            n_other += 1;
        }
    }
    add("main folder: files and folders".into(), other, n_other);
    for n in [".git", "target", ".vibedeck"] {
        add(format!("main folder: {n}"), dir_size(&ctx.repo.join(n)), 1);
    }
    for n in ["tmp", "shots"] {
        add(format!("main folder: .evani/{n}"), dir_size(&ctx.repo.join(".evani").join(n)), 1);
    }
    let regs: Vec<PathBuf> = all.iter().skip(1).map(|w| canon(&w.path)).collect();
    for r in &ctx.roots {
        let (mut wb, mut wn, mut ob, mut on) = (0u64, 0usize, 0u64, 0usize);
        if let Ok(rd) = fs::read_dir(r) {
            for e in rd.flatten() {
                let p = e.path();
                if fs::symlink_metadata(&p).is_ok_and(|m| is_link(&m)) {
                    continue;
                }
                let s = dir_size(&p);
                if regs.iter().any(|x| same(x, &canon(&p))) {
                    wb += s;
                    wn += 1;
                } else {
                    ob += s;
                    on += 1;
                }
            }
        }
        add(format!("worktrees in {}", r.display()), wb, wn);
        add(format!("other folders in {} (build, temp, leftovers)", r.display()), ob, on);
    }
    let (mut eb, mut en) = (0u64, 0usize);
    for w in all.iter().skip(1) {
        let c = canon(&w.path);
        if !ctx.roots.iter().any(|r| inside(&c, r)) && !inside(&c, &ctx.repo) && c.exists() {
            eb += dir_size(&c);
            en += 1;
        }
    }
    add("worktrees elsewhere (not managed here, never removed by sweep)".into(), eb, en);
    Ok(g)
}

// ---------------------------------------------------------------- the command

#[derive(Default)]
pub struct Report {
    pub lines: Vec<String>,
    pub json: Value,
    pub code: i32,
}

fn items_json(items: &[SweepItem]) -> Value {
    Value::Array(
        items
            .iter()
            .map(|i| json!({"kind": i.kind, "path": i.path.to_string_lossy(), "bytes": i.bytes, "action": if i.kept.is_none() { "remove" } else { "keep" }, "why": i.kept}))
            .collect(),
    )
}

/// Run `tidy <args>` in `cwd` (tests pass their own `now` through `ctx_hook`).
pub fn run(args: &[String], cwd: &Path, ctx_hook: &dyn Fn(&mut Ctx)) -> Report {
    match run_inner(args, cwd, ctx_hook) {
        Ok(r) => r,
        Err(Fail::Refused(m)) => Report { lines: vec![format!("tidy: refused: {m}")], json: json!({"ok": false, "refused": m}), code: EXIT_REFUSED },
        Err(Fail::Error(m)) => Report { lines: vec![format!("tidy: {m}")], json: json!({"ok": false, "error": m}), code: EXIT_ERROR },
    }
}

fn run_inner(args: &[String], cwd: &Path, ctx_hook: &dyn Fn(&mut Ctx)) -> Result<Report, Fail> {
    let sub = args.first().map(String::as_str).ok_or_else(|| Fail::Error(format!("tidy needs worktree, sweep or report\n{}", usage())))?;
    let o = parse(&args[1..])?;
    let pub_o = PublicOpts { repo: o.repo.clone(), main: o.main.clone(), roots: o.roots.clone(), days: o.days };
    let mut ctx = Ctx::new(cwd, &pub_o)?;
    ctx_hook(&mut ctx);
    let pol = Policy { abandoned: o.abandoned, force_recent: o.force_recent, builds_only: o.builds_only };
    let mut r = Report { code: EXIT_OK, ..Report::default() };
    match sub {
        "worktree" => {
            let target = o.positional.first().ok_or_else(|| Fail::Error(format!("tidy worktree needs a path or branch\n{}", usage())))?;
            let target = &if cwd.join(target).exists() { cwd.join(target).to_string_lossy().into_owned() } else { target.clone() };
            let plan = plan_worktree(&ctx, target, pol, &o.also.iter().map(|p| if p.is_absolute() { p.clone() } else { cwd.join(p) }).collect::<Vec<_>>())?;
            let total = plan.bytes + plan.extras.iter().map(|x| x.bytes).sum::<u64>();
            if o.dry_run {
                if plan.builds_only {
                    r.lines.push(format!("would keep worktree {} and its branch (builds only)", plan.path.display()));
                } else {
                    r.lines.push(format!("would remove worktree {} ({})", plan.path.display(), human(plan.bytes)));
                }
                for x in &plan.extras {
                    r.lines.push(format!("would remove {} ({})", x.path.display(), human(x.bytes)));
                }
                match (&plan.branch, plan.delete_branch) {
                    (Some(b), true) => r.lines.push(format!("would delete branch {b}")),
                    (Some(b), false) => r.lines.push(format!("would keep branch {b}")),
                    _ => {}
                }
                r.lines.push(format!("would free {total} bytes ({})", human(total)));
                r.json = json!({"ok": true, "dry_run": true, "would_free_bytes": total, "worktree": plan.path.to_string_lossy()});
            } else {
                let mut out = Outcome::default();
                apply_worktree(&ctx, &plan, &mut out);
                r.lines.extend(out.lines.iter().map(|l| format!("tidy: {l}")));
                r.lines.extend(out.errors.iter().map(|e| format!("tidy: could not remove {e}")));
                r.lines.push(format!("tidy: freed {} bytes ({})", out.freed, human(out.freed)));
                if !out.errors.is_empty() {
                    r.code = EXIT_PARTIAL;
                }
                r.json = json!({"ok": out.errors.is_empty(), "freed_bytes": out.freed, "worktree": plan.path.to_string_lossy(), "errors": out.errors});
            }
        }
        "sweep" => {
            if !o.positional.is_empty() {
                return Err(Fail::Error(format!("tidy sweep takes no arguments, got {}\n{}", o.positional[0], usage())));
            }
            if o.apply {
                let mut out = Outcome::default();
                let items = sweep_apply(&ctx, pol, o.junk, &mut out)?;
                r.lines.extend(out.lines.iter().map(|l| format!("tidy: {l}")));
                r.lines.extend(out.errors.iter().map(|e| format!("tidy: could not remove {e}")));
                let kept_n = items.iter().filter(|i| i.kept.is_some()).count();
                r.lines.push(format!("tidy: freed {} bytes ({}); {kept_n} item(s) kept", out.freed, human(out.freed)));
                if !out.errors.is_empty() {
                    r.code = EXIT_PARTIAL;
                }
                r.json = json!({"ok": out.errors.is_empty(), "applied": true, "freed_bytes": out.freed, "items": items_json(&items), "errors": out.errors});
            } else {
                let items = sweep_plan(&ctx, pol, o.junk)?;
                let mut would = 0u64;
                r.lines.push("tidy sweep (dry run: nothing is deleted; add --apply to delete the REMOVE lines)".into());
                for i in &items {
                    match &i.kept {
                        None => {
                            would += i.bytes;
                            r.lines.push(format!("  REMOVE {:>10}  {}: {}", human(i.bytes), i.kind, i.path.display()));
                        }
                        Some(w) => r.lines.push(format!("  keep   {:>10}  {}: {} ({w})", human(i.bytes), i.kind, i.path.display())),
                    }
                }
                r.lines.push(format!("tidy: would free {would} bytes ({})", human(would)));
                r.json = json!({"ok": true, "applied": false, "would_free_bytes": would, "items": items_json(&items)});
            }
        }
        "report" => {
            let limit = o.threshold_gb.or_else(|| std::env::var(THRESHOLD_ENV).ok().and_then(|v| v.parse().ok())).unwrap_or(DEFAULT_THRESHOLD_GB);
            let mut groups = report_groups(&ctx)?;
            groups.sort_by_key(|g| std::cmp::Reverse(g.bytes));
            let total: u64 = groups.iter().map(|g| g.bytes).sum();
            r.lines.push("tidy report: size by group (largest first)".into());
            for g in &groups {
                r.lines.push(format!("  {:>10}  {} ({} folders)", human(g.bytes), g.name, g.count));
            }
            r.lines.push(format!("  {:>10}  total", human(total)));
            let over = total as f64 > limit * 1024.0 * 1024.0 * 1024.0;
            if over {
                r.lines.push(format!("WARN: the project and its side copies use {} which is over the {limit} GB limit. Run `cargo xtask tidy sweep` to see what can go.", human(total)));
                if o.fail_over {
                    r.code = EXIT_OVER;
                }
            }
            r.json = json!({"ok": true, "total_bytes": total, "threshold_gb": limit, "over": over,
                "groups": groups.iter().map(|g| json!({"name": g.name, "bytes": g.bytes, "count": g.count})).collect::<Vec<_>>()});
        }
        other => return Err(Fail::Error(format!("tidy {other}: unknown; use worktree, sweep or report\n{}", usage()))),
    }
    if o.json {
        r.lines = vec![r.json.to_string()];
    }
    Ok(r)
}

/// The command: prints, and returns the exit code.
pub fn cmd_tidy(args: &[String]) -> i32 {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let r = run(args, &cwd, &|_| {});
    for l in &r.lines {
        if r.code == EXIT_ERROR || r.code == EXIT_REFUSED {
            eprintln!("{l}");
        } else {
            println!("{l}");
        }
    }
    r.code
}

#[cfg(test)]
#[path = "tidy_tests.rs"]
mod tests;
