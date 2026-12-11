# Automatic clean-up: `cargo xtask tidy`

Why: every helper builds in its own side worktree, each with its own multi-GB build and temp folders. Clean-up used to be a line in a brief, so helpers that were stopped, restarted, handed over or failed never did it, and the project plus its side copies reached 224 GB. `tidy` is the one tested command that removes what a finished job left behind, and refuses everything else.

It runs **only when someone calls it** (a helper, the orchestrator or Evani.App). No hook, scheduled task or background run starts it. It removes only regenerable output and merged side worktrees; sweep is a dry run unless told `--apply`. **Saved evidence is never removed**: `.evani/shots/**` (Asset Studio round pictures, milestone shots) is protected in code (see "What is never deleted"). On 2026-11-21 a `sweep --apply` treated `.evani/shots/asset-studio` as scratch and deleted 101.7 MB of round pictures; that cannot happen any more.

Source: `tools/xtask/src/tidy.rs`, tests: `tools/xtask/src/tidy_tests.rs` (every refusal below has a test, run on throwaway repositories in the system temp folder).

## The block every brief carries

> **Clean up (always, even on failure).** Your last milestone is `cargo xtask tidy worktree <your worktree>` (add `--also <dir>` for a build or temp folder you set outside it). Run it when you finish, when you fail, when you are stopped and when you hand over. If it says `refused`, read why: an unmerged branch means merge it first, or pass `--abandoned` only if the work is truly thrown away. Never delete worktrees, branches or build folders by hand.

Evani.App orchestrator contract, one line: *when a thread ends for any reason (done, failed, stopped, archived), run `cargo xtask tidy worktree <that thread's worktree> --json` in the project folder and treat exit 0 as clean, 2 as "kept on purpose", 4 as "try again later"; run `tidy sweep --apply` for what no thread owns.*

## Commands

```
cargo xtask tidy worktree <path-or-branch> [--abandoned] [--force-recent] [--builds-only] [--also <dir>].. [--dry-run]
cargo xtask tidy sweep    [--dry-run | --apply] [--junk] [--older-than-days N] [--force-recent]
cargo xtask tidy report   [--threshold-gb N] [--fail-over]
common:  [--root <dir>].. [--main <branch>] [--repo <dir>] [--json]
```

Run it inside the main project folder (or any of its worktrees); `--repo <dir>` names the project explicitly.

### `tidy worktree`
Removes one side worktree: its folder, git's entry for it, its build folders (`target-<name>`, `tmp-<name>`, `<name>-target`, `<name>-tmp`, `<name>.tmp` beside it, and any `target-`/`tmp-` folder whose words all belong to this worktree's name or branch and to no other's), plus every `--also <dir>`. The branch is deleted only if it is merged into the main branch (the branch the main folder is on, or `--main`), or `--abandoned` was given. Prints `tidy: freed <bytes> bytes (<human>)`. A worktree whose folder is already gone is simply forgotten. A build folder named `target-col<N>-<run>` or `tmp-col<N>-<run>` (docs/ASSET_STUDIO_GUIDE.md 1.1) belongs to the one worktree whose name carries `col<N>`; if two worktrees carry it, neither owns it (name it with `--also`).

With `--builds-only` the worktree and its branch are never touched: only its build and temp folders (the beside-it ones and every `--also`) are removed, so a round that is not merged yet can still be cleaned up. The merged, uncommitted-files and unsaved-source checks on the worktree itself are skipped (nothing in it is deleted); a locked or in-use worktree is still refused, and every build folder still keeps all its guards (in use, changed in the last 6 hours, recorded round artefacts, source files). It cannot be combined with `--abandoned`.

### `tidy sweep`
Looks for leftovers and lists each as `REMOVE` or `keep` with the reason. **Dry run unless `--apply`.** It examines:
- every other worktree git lists: removed only if it passes all the `worktree` rules; a worktree with no commits of its own is also kept until it is `--older-than-days` (default 7) idle, so a copy that was just started is never taken;
- orphan build/temp folders (`target*`, `tmp*`) in the side folders that belong to no worktree, and empty or build-only leftover shells there;
- `.evani/tmp/<name>` in the main folder idle longer than the threshold and not named in `.evani/tmp/tidy-keep.txt`. `.evani/shots` is listed as one `keep` line (protected) and never entered;
- stray junk files in the main folder root (a name starting with `-`, `*.tmp`, `*.orig`, `*.rej`, `*.log`, `nul`), only with `--junk`, never if git tracks them.

### `tidy report`
Sizes by group, largest first (main folder files, `.git`, `target`, `.vibedeck`, `.evani/tmp`, `.evani/shots`, the worktrees and other folders in each side folder, worktrees kept elsewhere) and a `WARN` line past the limit (default 60 GB; `--threshold-gb` or `EVANI_TIDY_THRESHOLD_GB`). With `--fail-over` the exit code is 3 when over.

## Where the side folders are

No drive letter is built in. Side folders are, in order: `<project>/.evani/worktrees`, a folder named `evani-wt` next to the project folder (the sibling convention), every `--root <dir>`, every folder in the `EVANI_TIDY_ROOTS` environment variable (path-separated), and every line of `<project>/.evani/tidy-roots.txt`. A side folder may not be the project folder, hold it, or be a drive root. Worker worktrees kept in another folder (for example `E:\evani-wt`) are managed by listing that folder, one line in `.evani/tidy-roots.txt` (or `--root`, or `EVANI_TIDY_ROOTS`); tidy deliberately does not take every folder `git worktree list` names, because the folder list is what stops it touching a copy it was never told about. All the refusals (unmerged, unsaved, in use, recent, source files) apply there too. Test: `a_worktree_elsewhere_is_managed_once_its_folder_is_a_listed_side_folder`.

## What is never deleted

Each rule is a test.

| Rule | Where it is enforced |
|---|---|
| Nothing git tracks, in the main folder or a side folder (a tracked file under `.evani/` or `target/` blocks the folder) | `guard` |
| Nothing in the main folder except below `.evani/` or `target/`; the owner's uncommitted and untracked files stay | `guard` |
| Never anything with `.vibedeck` or `.git` in its path | `guard` |
| Never anything outside the project, its `.evani`/`target` folders and the side folders; the side folders themselves, the project folder and drive roots are never removed | `guard`, `Ctx::new` |
| Links and junctions are never followed or entered: a link is unlinked, never its target; a link as the thing to remove is refused | `guard`, `remove_tree` |
| A worktree whose branch is not merged into the main branch, unless `--abandoned` | `plan_for` |
| A worktree with uncommitted or untracked files, unless `--abandoned` | `plan_for` |
| A worktree, build folder or scratch folder changed in the last 6 hours (git's own record of the worktree too), unless `--force-recent` | `plan_for`, `any_newer` |
| A locked worktree (`git worktree lock`), the main checkout, a bare entry | `plan_for` |
| A folder holding a file named `.in-use`, or named (folder name, branch, or path) in `.evani/tmp/tidy-in-use.txt` | `in_use` |
| **Anything in the main folder's `.evani/` except `tmp/` and `worktrees/`**: `shots` (Asset Studio rounds, `progress/`), `commons` (incl. `local`), `publish`, `registry`, `refs`, `gate-calibration`, `look-guard`, `model`, `tabs`, `check`, `live`, `serve`, `bin`, `tools`, `files.jsonl`. Not configurable: `tidy-keep.txt` is not needed for these and cannot lift the protection. Also refused as an `--also` folder | `guard` (`REMOVABLE_IN_EVANI`), tests `sweep_never_removes_evani_shots_*`, `guard_protects_evani_evidence_*` |
| **A round's record, anywhere** (2026-11-23): no file in a folder named `.evani/commons` or `.evani/shots/asset-studio` is deleted by any tidy command, wherever that folder sits: the main folder, a side worktree, a leftover or orphan build or temp folder, an `--also` folder, a copy inside `.evani/tmp`. Any file type, with or without `tidy-keep.txt`, and no flag lifts it, `--abandoned` and `--force-recent` included. The plan refuses the folder that holds one (`holds a recorded round artefact (...)`), and the delete itself steps over such a file if a plan ever let one through | `find_recorded` in `plan_for` and `plan_spec`, `remove_tree` (`RECORDED`); test `sweep_cannot_remove_a_recorded_artefact` |
| Scratch named in `.evani/tmp/tidy-keep.txt`, `*.lock` files, the two list files | `kept` |
| A missing folder whose parent is also missing (an unplugged drive) | `plan_for` |

Every item is checked again just before it is removed in a sweep. An unreadable folder counts as "recent". Anything unclear is kept.

`.in-use` / `tidy-in-use.txt`: a running helper (or Evani.App for a running thread) writes an empty `.in-use` file in its worktree, or adds its folder name or branch to `.evani/tmp/tidy-in-use.txt`, and removes it when it ends. The folders and the file are plain text; one entry per line, `#` starts a comment.

## The owner's rule: source files are never deleted

Chris, 2026-11-21: **"Source files of any kind should never be deleted, but all the test junk and the examples that can go."** So tidy removes only build output, caches, test junk and merged, clean side worktrees. It is rule-based, not a folder list (`find_unsaved_source`, `SOURCE_EXT`, `EVIDENCE_EXT`):

- A scratch folder (`.evani/tmp/<name>`), an orphan or leftover folder in a side folder, a sibling build folder or an `--also <dir>` that holds **any source file** (code, shaders, scripts, recipes `toml/yaml/ron`, models, docs `md/pdf/docx`, fonts, packages `zip`) is kept, with the reason `holds a source file (...): source files are never deleted`. Pictures and data (`png jpg svg json jsonl csv mp4 webm`) inside scratch folders are test output and may go; outside scratch they count as evidence and are kept.
- A side worktree is removed only when it holds nothing git does not have: a git-ignored source file, a package under `evani/commons/out`, or any file under `.evani/shots` makes `tidy worktree` refuse (exit 2). Only `--abandoned` (the owner's word that the work is thrown away) lifts it, and never for a round's record: a side worktree that holds a file under `.evani/commons` or `.evani/shots/asset-studio` is refused with `--abandoned` too. Move those files into the main folder's `.evani` first (Evani.App's rebuilt flow keeps every round's files in its own store and writes its working copy into the main folder's `.evani/commons/rounds/`, never into a column's worktree, so a column's worktree normally holds none).
- Folders named like build output (`target`, `target-*`, `*-target`, `node_modules`, `dist`, `build`, `.cache`, `__pycache__`) are build output whatever they hold; `.git` and `.vibedeck` are never entered.
- **Generated pages and test junk** (2026-12-08: `tidy worktree` refused a scene job's copy because its temp folder held the fly pages it had built, and a sweep never saw a temp folder named `<job>.tmp`). Recognised by what they are, never by a list of folders (`is_fly_site`, `tool_temp_dir`, `job_wrapper`; test `generated_fly_pages_and_a_jobs_test_junk_are_cleared_and_source_still_kept`):
  - a scene's fly-around page that `cargo xtask commons fly` built (its `evani-fly.json` stamp says `evani-fly-site/1`) is build output as a whole, wherever it is: its page, scripts and wasm are made again by the same command. A page folder without that stamp is still source;
  - inside a temp folder (`tmp`, `temp`, `tmp-*`, `*-tmp`, `*.tmp`), a folder the engine's own tests or tools made there (`TOOL_TEMP_PREFIXES`: every Rust test's `evani-*`, and the studio scripts' `visual-review-*`, `review-backup-*`, `scene-setup-dist-*`; a test checks the studio ones are really their `mkdtemp` names) is test output: fixture copies of the engine, review specs, and a commons test's fixture round in it (`evani-recipe-test-*/.evani/commons/rounds/r_test`), which the round-record guard (`find_recorded`) skips there too; a round's record anywhere else in a temp folder still refuses, whatever the flags;
  - a job's own wrapper script at the top of its temp folder (`.sh`, `.ps1`, `.cmd`, `.bat`) whose text names that folder itself (it sets the job's TEMP to it, or runs a sibling script from it) is job scratch. Any other script there is still source.
- A worktree's temp folder may also be named `<name>.tmp` (beside it, like `<name>-tmp`), and a sweep lists a `*.tmp` folder whose worktree is gone as an orphan.
- Untracked source files in the main folder are never touched: the main-folder rule (only `.evani/` and `target/`) is unchanged.
- Judgment call: `json` and pictures are *not* counted as source inside a `tmp` folder (reports and screenshots made by tests are what `.evani/tmp` is for). Anything worth keeping goes outside `.evani/tmp`.

## What is protected, and why (2026-11-21 review)

| Place | Holds | Protected by |
|---|---|---|
| `.evani/shots/**` | Asset Studio round pictures (`asset-studio/col<N>/round<M>.png`), milestone shots (`progress/`), review screenshots | `guard`: refused in sweep and as `--also` |
| `.evani/commons/**` and `.evani/shots/asset-studio/**` in any other folder tidy may delete from (a side worktree, a leftover, an orphan build or temp folder, scratch) | A round's bundle, picture, views and stats: what its score rests on (the 89 pictures lost on 2026-11-21) | `find_recorded` (the plan refuses) and `remove_tree` (the delete steps over them); no flag lifts it |
| `.evani/commons/**` (`local` etc.), `.evani/publish`, `.evani/registry`, `.evani/refs`, `.evani/model`, `.evani/gate-calibration`, `.evani/look-guard`, `.evani/tabs` | Commons work, publish packs, registries, baselines | `guard` (allow-list: only `tmp` and `worktrees` are removable) |
| `evani/commons/out/**` (packages), `.vibedeck/**` (review captures), everything outside `.evani/` and `target/` | Deliverables, review evidence, sources | `guard` (main-folder rule, `.vibedeck` rule; unchanged) |
| Still removable (scratch, with all the age and in-use rules): `.evani/tmp/<name>`, merged side worktrees, orphan build folders, `target/` content | Regenerable output | |

A tool that writes something worth keeping must not put it in `.evani/tmp`: sweep treats that as scratch after the idle days. Evidence goes in `.evani/shots/<name>`, or in the project proper.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | done (or the dry run listed everything); the last `tidy: freed ...` line has the bytes |
| 1 | bad arguments, not in a git repository, git or the disk failed |
| 2 | **refused** by a safety rule; nothing was deleted; the reason is on stderr (`tidy: refused: ...`) |
| 3 | `report --fail-over`: total is over the limit |
| 4 | some was deleted and some could not be (a program holds a file): the git entry and branch stay, run again later |

`--json` prints one JSON object (`ok`, `freed_bytes` or `would_free_bytes`, `items` with `kind`, `path`, `bytes`, `action`, `why`, and `error` / `refused` when it failed).

## How Evani.App calls it after a thread ends

From the project folder, with the thread's worktree path (or its branch name):

```
cargo xtask tidy worktree <path-or-branch> --json
```

- exit 0: the copy, its build and temp folders are gone; read `freed_bytes`.
- exit 2: kept on purpose (unmerged work, unsaved files, in use, recent). The `refused` text says why. Evani.App may show it to the owner, or retry after the 6 hours; it must not add `--abandoned` or `--force-recent` by itself: only the owner's word (or the thread's own "abandon" decision) does.
- exit 4: try again later.

For things no thread owns, run `cargo xtask tidy sweep --json` first (a dry run), then `--apply`. This is Evani.App's gate: the tool never schedules itself.
