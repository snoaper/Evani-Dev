# Evani.commons: sharing better asset versions

Evani.commons is Asset Studio as it ships inside Evani.App: anyone improves a procedural library asset in rounds (an author helper and its own independent reviewer, scored against a stored reference), then **shares** the better version to Evani.app, where other Evani users browse, download and adopt it. The **server decides** what is published: it rebuilds every upload from its code, renders it with its own cameras and hidden angles, scores it with its own reviewer and takes it only when that score beats the published version for the same asset and art style.

This file is the Evani.Dev side: the package, the commands, the tab. The website, the server check and the bridge the tab calls are Evani.App's (its `docs/evani-commons.md`, the shared contract). The release plan is `.vibedeck/plans/evani-commons-release.md`.

| Part | Where |
|---|---|
| Package format `evani-commons/1`, exporter, verifier, importer, share hint | `tools/xtask/src/commons.rs` (`cargo xtask commons ...`), tests in `commons_tests.rs` |
| The tab: rounds, Share, Browse, Adopt, settings | `tools/evani-commons-tab/` (the bundle: Evani.commons is a core tab of Evani.App, id `evani-commons`, manifest `builtin.tab.json`; Evani.App takes it in at build time with its `scripts/builtin-tabs-vendor.mjs --take=<version> --commit=<commit>` once the owner approves the version. A project's development install, the custom tab `asset-studio`, runs the same code) |
| The tab's Evani.commons tests (a mock of the bridge) | `tools/studio/commons-tab-test/commons.mjs` |
| The server's render app: the asset alone in the realism studio, with its own cameras (orbit, player, two-view), sun, mask, stats, test scenes and measures | `examples/proc-field/apps/commons-render`, the kit's `commons` feature (`src/commons.rs`, `src/scenes.rs`), `tools/studio/asset-shoot.mjs --stats --measure` |
| Upload, list, download, the server check, the Share card | Evani.App (not this repo) |
| The generator registry: each catalogue entry as a manifest; discover, configure, execute, validate, reproduce; the version lifecycle and its records | docs/COMMONS_REGISTRY.md (`cargo xtask commons registry ...`) |
| The registry's website side (live since 2026-11-22): per-version state, lineage, records (`send.registry`), the generator manifest, owner rollback | Evani.App; what runs: docs/COMMONS_REGISTRY.md section 8. Nothing is sent automatically yet: `evani_commons_submit` attaches no manifest or records |

## 1. An asset version

One asset (its library key, the `basic!` key in `crates/evani-procedural-lib`) in one art style (`photoreal`, ...), as a column round left it: its code change against the engine commit it was built on, the live params of its scored picture, its independent score, the reference and the round pictures. No meshes, textures or wasm: code and params only, so a version is small and anyone can rebuild it (engine lightness).

## 2. The package (`evani-commons/1`)

A folder `<asset>@<style>-<hash12>/`:

```
commons.json            the manifest
patch.diff              unified git diff (-U3, LF, --full-index) against engine.commit, allowed paths only
code/base/<path>        each touched file as it is at engine.commit, for a 3-way merge when the adopter's copy differs
params.json             {"kit.<id>.<name>": number}: live param overrides of the scored capture ({} when none)
reference.jpg           the reference as the maker saw it (<= 1600 px; shown, never trusted)
reference-original.png  the image generator's untouched file (C2PA credentials kept): a new Community item's provenance
rounds/round<N>.jpg     view 0 of round N (<= 1024 px); rounds/round<N>-v<V>.jpg the other views (at most 6 pictures)
LICENSE                 MIT, "Copyright (c) <year> <author>"
README.md               what it is, its score, how to adopt it
```

`commons.json` (written by the exporter; every field is there, `null` when unknown):

- `format` `"evani-commons/1"`; `asset` {`key`, `category`, `name`, `style`, `feature` = `evani-procedural-lib/<key>`}; `area` `official` (the asset is in the base's catalogue) or `community`; `based_on` the hash12 of the published version it improves.
- `version` {`column`, `round`, `branch`, `commit`, `made` = the round commit's own date}; `score` {`value` 0-5 in half stars, `scale`, `independent: true`, `reviewer_model`, `reviewer_account`, `reviewed_at`, `author_model`, `summary`}.
- `score.categories` (Asset Studio v1.5.36; **present only for a round scored in categories**, absent from a classic round's package): {`scale` `"0-20 per category; total out of 100"`, `weights` {`silhouette` 25, `structure` 25, `material` 20, `colour` 15, `lighting` 15}, `scores` {each category: a whole number 0-20}, `reasons` {category: the reviewer's reason, up to 240 characters; empty ones left out}, `total` 0-100}. The exporter takes it with `--categories <file.json>` (`{scores, reasons, total}`, as the tab stores the round), works the total out again from the scores and refuses the export when the total's half-star value (total / 20 to the nearest half) differs from `--score`. `score.value` stays the half-star number. This is the radar chart's data: `tools/evani-commons-tab/radar.js` (one standalone file, no dependencies) draws it the same way on the website as in the tab.
- `reference` {`file`, `sha256`, `source_sha256` (the stored picture it was made from), `generator`, `prompt`, `made`, `original`, `original_sha256`}.
- `engine` {`version` (the workspace version at the base), `commit` (the base, 40 hex), `base_blobs` {path: git blob sha}}.
- `code` {`patch`, `paths`, `sha256`, `bytes`, `base_dir`, `files` [{`path`, `status` added|modified|deleted, `base_sha256`, `after_sha256`}]}; `params` {`file`}.
- `render` {`app` `examples/proc-field/apps/proc-field`, `scene_feature` (the round's dev scene, or null), `asset_feature`, `view_param`, `views`, `size`}: how the maker shot it. The server builds the generic field (no scene feature, only the asset's library feature) for its own cameras.
- `licence` {`spdx` `MIT`, `author`, `year`}; `pictures` [{`file`, `round`, `view`, `sha256`, `width`, `height`}]; `content_hash`.

**Content hash.** `"sha256:"` + SHA-256 of the sorted lines `<sha256 hex>  <relative path>\n` (two spaces, `/` separators, byte order) for every file except `commons.json`, then one last line `<sha256 of commons.json as written with "content_hash": "">  commons.json\n`. The exporter writes the manifest with that placeholder, hashes it, then fills the value in place; a reader puts the placeholder back (the one `"content_hash": "sha256:<64 hex>"`, exactly one space after the colon) before hashing. Any change to code, params, pictures or manifest changes it.

**What may travel** (the exporter, the importer and the server all enforce it):

- Paths: `crates/evani-procedural-lib/**`, `crates/evani-procedural/**`, `crates/evani-material-recipes/**`, `crates/evani-material-nature/**`, `crates/evani-material-proc/**`, `crates/evani-material-layers/**`, `crates/evani-grass/**`, `examples/proc-field/**` (the dev scene; the server drops it from its build), `catalog/procedural/library.json`. Text files only (`.rs`, `.wgsl`, `.toml`, `.json`, `.md`), plain ASCII paths, no `..`, no links, no renames, no binaries. Never a `Cargo.lock` or a `build.rs`. `catalog/procedural/references.json` is project data: the importer writes the adopted score into it itself.
- A changed lock file or crate manifest outside those paths (new dependencies) refuses the export; docs and `DECISIONS.md` lines are just left out (the export lists them).
- Code safety: shared code is built on the adopter's PC and on the server. A `Cargo.toml` may change only its `[features]` table (no new dependencies, no build or proc-macro crates, no new or removed crates). Added Rust lines may not use `std::process`, `Command::new`, `std::net`, `TcpStream`/`UdpSocket`, `std::fs`, `std::env`, `std::os`, `std::ffi`, `unsafe`, `extern "`, `#[link`, `#[no_mangle]`, `include!`, `asm!`, `libc::`/`winapi::`/`windows_sys::`, an `include_str!`/`include_bytes!` path with `..`, or a `use std::{...}` group naming fs, process, net, env, os or ffi. Pure comment lines are not read. A refusal names the file, line and rule.
- Sizes (the bridge's limits): at most 64 files, each at most 2 MB (`reference-original.png` 8 MB), 12 MB in total. Real packages: the clouds' round 5 (4 files of code) is 115 KB of code and 44 KB of pictures, plus the 1.76 MB untouched reference original.
- Licence: MIT only, with its LICENSE file.

## 3. The commands

```text
cargo xtask commons export --asset <key> [--style photoreal] [--commit <ref>|--branch <ref>] [--onto <ref>] [--base <ref>]
        --score <0-5> --independent --reviewer-model <m> [--reviewer-account <a>] [--reviewed-at <iso>] --author-model <m|unknown> [--summary <s>]
        [--column N] [--round N] [--reference <png|jpg>] [--reference-original <png>] [--reference-generator <g>] [--reference-prompt <p>]
        [--picture [r<R>v<V>=]<png|jpg>]... [--params <json>] [--scene <feature> --view-param <p> --views 0,1 --size WxH]
        [--area official|community] [--based-on <hash12>] [--author <name>] [--out <folder>] [--dry-run]
        --stats <asset-shoot stats.json> [--triangle-budget <n> --budget-kind object|landscape|sky-water]
        [--setup <round<N>-setup.json> [--judged-as object|scene|behaviour] [--item <card.json>]]
        --locked-sha256 <hex> --prompt-id <id> --prompt-version <n> --prompt-sha256 <hex> [--reviewer-thread <t>] [--author-thread <t>]   (tab 1.5.89: needed to certify)
cargo xtask commons submission <folder> [--write] [--json]   (tab 1.5.89: the pending-approval record, or the refusal; never uploads)
cargo xtask commons verify <folder>
cargo xtask commons import <folder> [--worktree <checkout>|--root <project>] [--dry-run] [--server-score <x>] [--version-id <hash12>] [--check|--no-check] [--json]
cargo xtask commons locked-ref --asset <key> [--style photoreal] --sha256 <hex> [--site <api>]
cargo xtask commons pack --round <bundle.json> [--out <folder>] [--dry-run] [--json]   (one round, packed from its own record)
cargo xtask commons fold --round <bundle.json> [--main <branch>] [--no-check] [--json]   (one round, folded into the main branch)
cargo xtask commons fold --package <folder> [--server-score <x>] [--version-id <hash12>] [--main <branch>] [--no-check] [--json]   (one downloaded version, imported into the main branch; the same round already folded here, packed again: only its id is recorded, 2026-11-26)
cargo xtask commons fold --package <folder> --explain [--json]   (read only: why it would or wouldn't adopt, file by file; 2026-11-24)
cargo xtask commons fold --package <folder> --over-local [--shared] [--server-score <x>] [--json]   (the version over this project's own differing copy, one commit; 2026-11-24)
cargo xtask commons status [--json]   (the local index: every block the library holds; read only)
cargo xtask commons recorded-from [--block <id>] [--in <folder>]... [--json]   (each re-recorded block's old and new id with both code hashes re-computed and whether they match; read only; 2026-12-07)
cargo xtask commons own-copy <block> --reason <words> [--files <path,path...>] [--main <branch>] [--dry-run] [--json]   (this PC's own copy of a block's own files, recorded with no round and no approved version; 2026-12-01)
```

- **locked-ref** (v1.5.48) puts Evani.app's locked reference for an item into the project at `.evani/commons/locked/<asset>/<style>/locked-<sha12>.<jpg|png|webp>` (under `.evani`: never committed, never in a download): already there, else the catalogue file `apps/material-view/assets/proc-refs/<asset>.jpg` or any version of it in the git history, else read-only from the public API (`--site`, default the live API: `GET <site>/public/commons/<asset>/<style>/reference`). It writes the file only when its SHA-256 is exactly `--sha256`, and never uploads, replaces or changes anything on the website. Asset Studio scores a locked item's column against it (docs/ASSET_STUDIO_GUIDE.md 2.5). Tested: `locked_ref_puts_the_locked_picture_in_the_project` (history, already there, a `file://` copy of the API, a wrong picture refused with nothing written, no answer, bad keys).

- **export** packs one round. The base is `--base`, else the merge base of the round's commit with `--onto` (default: the branch the project's main checkout is on). It refuses a version without an independent review (`--independent` and a reviewer model; never the author's own), rebuilds every file from the diff and its base copy and compares it with the round's commit (so a package always applies to its own base), re-encodes PNG pictures as JPEG (quality 85, box-filtered down), checks the original reference for C2PA credentials, and verifies the finished folder. Output: `<out>/<asset>@<style>-<hash12>/` (default `<project>/.evani/commons/out`; the tab's packer uses `evani/commons/out`, which Evani.App's Share reads). It never uploads.
- **A round already folded into the main branch** (2026-11-11) packs by itself: give its commit with `--commit` and no `--base`. Its merge base with the main branch is the round itself (no change on top), and the engine under it may be older than the server's render app (`ea0dd440`), the two walls folded rounds used to hit. The export finds the fold (the first main-branch first-parent commit that holds the round), takes the round's change as it was on the engine under it (the merge base with the main branch just before the fold: the patch an unfolded package would have had) and runs every rule on it as usual (allowed paths, code safety, Cargo.toml features, the server's patch rules). Then it picks the **engine commit**: the first main-branch commit from the fold on that has the render app and still holds the round's own copy of every file the round changed (the same blob for code and shaders, or, for a file other items share (sky.rs holds every sky asset), exactly the clean three-way merge of the round's copy with the main branch's own copy just before the fold, so another item's change the fold merged in beside the round's still counts (`compared: "merged"`; column 84 round 1, 2026-11-23, was refused for it); the asset's own library entry less its review record, `realism`, `notes`, `status`, which later folds rewrite; the Cargo features the round changed; dev-scene files are noted, the server never builds them). The patch is empty (`code.bytes` 0, `code.paths` []), `code/base/<path>` holds those files as they are at the engine commit, and `code.folded` records `round_commit`, `round_base`, `fold`, `engine` and per file its status, how it was compared, its round and engine blobs and the copy's SHA-256; `version.fold` names the fold. The first such commit is stable, so packing again later gives the same package. A round whose files were changed again on the main branch before any commit with the render app (a later round folded over it) has no such commit and is **refused** ("no main-branch commit with the server's render app still holds what was scored"): it is no longer what the main branch holds, so the latest folded round is the one to pack. The server needs nothing new: an empty patch is allowed, and its worker skipped applying one (Evani.App's `platform/protocol/commons.ts` `patchProblems`, `commonsWorker.ts`). Since 2026-11-17 the server builds, renders and scores nothing for a certified version (section 4). **import** of a folded version writes nothing: a project whose copies are the engine commit's has it already; any other copy is refused (there is no older base to merge with): update the engine to that commit.
- **--dry-run** makes the package in the temp folder, runs every check, prints its report and hash, and keeps nothing.
- **verify** checks a folder: names and sizes, the content hash, the licence, params, the patch (allowed paths, code safety, every file rebuilt to its recorded hash, at least one file changed unless folded: "What packs, imports" below), a folded version's copies (each to its record, and no other `code/base` file), the pictures.
- **import** adopts a version into the project at `--root` (default: this engine): verify, then plan every file first. A file still as the version's base takes the version's file; a file already as the version is left; a file this project changed is merged 3-way with `git merge-file` (the project's copy, the base copy, the version). **Any conflict and nothing is written**: the message names the files and says to update the engine or pick a version made on yours. Writes go through temporary files and are undone if any write fails. Line ends follow the project's copy (CRLF stays CRLF). It records the version in `catalog/procedural/commons.json` (`evani-commons-adopted/1`: version id, content hash, scores, engine commit, author, area, round, files) and writes the adopted score (the server's when given, else the maker's) into `catalog/procedural/references.json` in place. With `--check` it runs the project check before and after; a check that was clean before and isn't after undoes the whole import. Package pictures are never copied into the project, so they can't reach a game's download.
The engine answers no share hint and holds no score bar of its own (2026-11-23; the `gate` subcommand and its floor of 3.0 for a first version are removed, test `engine_has_no_score_bar`): what is good enough to fold or to send is one rule, Evani.app's (a trusted review that beats the version the round started from), and Evani.App asks it, not the engine.

### One answer (2026-11-23)

Evani.App runs the commons commands as hidden child processes and reads one thing: with `--json`, **the last line of
standard output is one JSON object**; everything a person would read goes to standard error. The shapes
(`tools/xtask/src/commons_outcome.rs`):

```text
{ "ok": true,  "proof": {...} }                                    done
{ "ok": true,  "already": true, "proof": {...} }                   done before: running it twice is once
{ "ok": false, "wait":    { "reason", "words", "retry_after_s" } } not now: a wait, never a failed try
{ "ok": false, "refused": { "code", "words", "final" } }           no, with one plain reason
```

Exit codes, as `cargo xtask tidy`'s: 0 done or already, 2 refused, 4 wait (1: the tool itself could not run).
`final: true` means the same call can never succeed, the round itself must change: the caller makes that call no more.
When the round's own author can change it, the refusal says `"next": "author"` (`merge-conflict`, `check-failed`,
`no-closeup`): **the round goes back to that author as its next task and is handed in again; it is never the end of the
round, and a run's last round is no exception** (the owner, 2026-12-04: "anything that's finished ... needs to get
submitted"; columns 165, 198 and 219 stopped at "Done ... it could not be folded" because this rule used to say "stop").
`merge-conflict` also gives `"files"` (the paths changed on both sides) and `"one_time_merge"`: `true` when only the
shared registration files clash (the one-time merge of a round made before blocks registered in their own files,
docs/ASSET_STUDIO_GUIDE.md "Where a new block is registered"). Any other final refusal: the caller stops once, with
that one reason, and offers no retry. `final: false` means something around the call failed (git, cargo, the disk).

```text
{ "ok": false, "refused": { "code": "merge-conflict", "words": "...", "final": true, "next": "author",
                            "files": ["crates/evani-procedural-lib/Cargo.toml"], "one_time_merge": true } }
```

| Code | Kind | Means |
|---|---|---|
| `over-triangle-budget` | refused, final | the round has more triangles than its kind may have |
| `no-stats` | refused, final | the round has no triangle count |
| `path-not-allowed` | refused, final | the round changes a file a version may not carry |
| `new-dependency` | refused, final | the round adds a crate or changes a Cargo.toml beyond its features |
| `unsafe-code` | refused, final | the round's code does something shared code may not |
| `server-rules` | refused, final | the round's change breaks a rule Evani.App and the website check before they take it |
| `no-change` | refused, final | the round changes no code |
| `not-certified` | refused, final | the round was not reviewed by a trusted model against the certified prompt and locked reference |
| `not-independent` | refused, final | the score is not an independent review |
| `picture-hash-mismatch` | refused, final | a picture, stats or reference file is not the one the round recorded |
| `reference-mismatch` | refused, final | the round was scored against another picture than the locked reference |
| `bad-picture` | refused, final | a picture can't be read as PNG or JPEG |
| `bad-setup` | refused, final | the round's scene set-up record is not one the website accepts |
| `engine-too-old` | refused, final | the round's engine base is older than the website can build |
| `folded-changed-since` | refused, final | the main branch no longer holds what was scored (legacy folded rounds) |
| `would-not-import` | refused, final | the package made would not import at its own engine commit |
| `local-only` | refused, final | a local pack is never a hand-in |
| `bad-bundle` | refused, final | the round bundle can't be read or lacks a field |
| `kept-local` | refused, final | `pack`, `submission`: a kept-local version is this PC's copy kept over live, not a reviewed round; it is never packed or sent |
| `no-closeup` | refused, final, next author | `pack`: a new round (`closeup_required`, or `--require-closeup`) has no close-up match evidence, or its evidence is refused; it goes back to its author (docs/ASSET_STUDIO_GUIDE.md "Close-up match before hand-in") |
| `own-copy` | refused, final | `pack`, `submission`: an own-copy version is this PC's own copy of a block's files, not a reviewed round; it is never packed or sent |
| `fly-module-undrawn` | refused, final | `commons fly`: a part of the scene an engine module draws (grass, a sea, a lake) whose module the fly build can't include: its feature isn't in the plan, or no fly build installs its module (evani-procedural-lib hosts.rs `FLY_HOSTS`; docs/SCENES.md "Free-fly") |
| `voxel-size` | refused, final, next author | `pack`: a voxel round has a cube other than 1 m, 25 cm, 6.25 cm or 3.125 cm, or a scaled one: its block file is not a plain block record of one of the four sizes (`evani_voxel::record`), or it changes the engine's voxel drawing (`voxel_blocks.rs`); docs/VOXEL_STYLE.md "Only the four sizes, never scaled" |
| `voxel-unregistered` | refused, final | `pack`: a voxel round's block is not in `catalog/voxel-registry.json`; a new voxel block or material id comes in only through Evani.App's `block.needed` call (`commons block-needed`); docs/VOXEL_STYLE.md "The voxel registry" |
| `no-free-fly` | refused, final, back to the author | `pack`: a scene round's engine can't load it into the free-fly camera (an engine from before free-fly, or a round that takes it out); the author merges the main branch in (docs/SCENES.md "Free-fly") |
| `merge-conflict` | refused, final, next author | the round does not merge into the main branch; it goes back to its author (`files`, `one_time_merge`) |
| `check-failed` | refused, final, next author | the project's check is not clean with the round merged in; it goes back to its author |
| `main-checkout-overlap` | wait | the fold would change a file the owner has uncommitted in the main checkout |
| `lock-held` | wait | another fold is running |
| `main-moved` | wait | the main branch moved while the fold ran |
| `conflict` | refused, final | the version does not merge into this project's files |
| `not-a-package` | refused, final | the folder is not a usable Evani.commons package |
| `changes-no-code` | refused, final | the package changes no code, so importing it would change nothing |
| `local-uncommitted` | refused, may pass later | `--over-local`: a file of the version has uncommitted changes in the main checkout |
| `shared-file` | refused, final | `--over-local` would replace a copy of a file other blocks or crates use; `--shared` allows it |
| `not-own-file` | refused, final | `own-copy`: a file is not the block's own (a shared file, a crate root or manifest, another block's file, a file no fold or import of the block changed) |
| `known-version` | refused, final | `own-copy`: the copy's id is one the block already has (the live version downloaded here, a recorded round, an import, a package, a round bundle) |
| `same-as-recorded` | refused, final | `own-copy`: a file the record's round changed is still as that round left it (or all are, when it changed none): a recorded, turned-down round is never relabelled an own copy |
| `own-copy-recorded` | refused, final | `fold --round`: the block's record is this PC's own copy, and the round is already in the main history: it is never recorded over the own copy; fold a new round |
| `invalid-scene` | refused, final | `scene`: the definition is broken (`refused.problems` lists each: format, certified, unknown-block, not-placeable, bad-placement, bad-setting, duplicate-ref, unknown-style, custom-style, bad-reference, bad-light). The scene's optional fields `references` (its pictures: `[{path, sha256, source, note?, added?}]`, a local record that uploads nothing), `custom_style` (`{id, name, description, references}`) and `light` (`{time, sun_elevation?, sun_azimuth?}`, noon when absent), and `scene styles`: docs/SCENES.md "Community scenes" |
| `scene-exists` | refused, final | `scene new`: a file is already there and `--force` was not given |
| `built-in` | refused, final | `scene`: the built-in Evani scenes and the catalogue are read only |
| `bad-op` | refused, final | `scene edit`: an op the engine doesn't know, or a ref the scene doesn't have; `scene new`/`edit`: a reference picture that isn't there or whose SHA-256 doesn't match the one given |
| `build-failed` | refused, may pass later | `scene compose`: the web build (or `--verify`'s native run) failed |
| `build-busy` | wait | `scene compose`: another compose of the same scene is running |
| `recipe-not-live` | refused, may pass later | `recipe apply --strict`: a pinned block has no approved version yet (without `--strict` it is left out and named under `not_used`) |
| `recipe-unknown-block` | refused, final | the recipe names an id that is no block id, or a block this engine doesn't hold |
| `recipe-engine-differs` | refused, may pass later | this engine holds another version of a pinned block (a newer local fold, a kept-local copy, a turned-down round still folded, none), or a composite was built with another part version; fold the approved one first |
| `recipe-hash-mismatch` | refused, final | a pinned version's hashes disagree: its ref names another block, or the full content hash is not that version's |
| `recipe-unversioned-part` | refused, may pass later | a pinned composite's block has no recorded version |
| `recipe-part-conflict` | refused, final | the recipe pins a composite's part at another version than the composite was built with |
| `recipe-bad-format` | refused, final | the recipe is not an `evani-recipe/1` file this engine can read (format, a kind word, an approved ref) |
| `recipe-app-not-ready` | refused, may pass later | the game's crate has no `procedural` feature (or kit) to switch the blocks on in |
| `lock-mismatch` | refused, may pass later | `recipe check`: the game, its `evani-commons.lock` and its recipe disagree, or the lock does not parse |
| `bad-arguments` | refused, final | the command was called with arguments it can't use |
| `unknown-flag` | refused, final | `fold`, `keep-local`, `own-copy`: an option the command doesn't know (an older engine, or a typo: a mistyped `--over-local` is never a plain adopt) |
| `no-library` | refused, final | this folder is not an Evani.Dev checkout with a procedural library |
| `count-failed` | refused, may pass later | the triangle count could not be made (the build or the counter failed) |
| `error` | refused, may pass later | git, cargo or the disk failed; the same call may work later |

Every sentence the older `export`, `verify` and `import` can refuse with has one of these codes (`classify`; the test
`every_refusal_of_export_and_import_has_a_code` scans the sources, so a new refusal without a code fails).

- **status** (`cargo xtask commons status [--json]`) is the local index Evani.App's heartbeat compares with Evani.app.
  Read only. Proof: `{ format: "evani-commons-status/1", engine: { commit, branch }, counts: { blocks, with_version },
  blocks: [...] }`, one row per block: `{ block: "<asset>@<style>", asset, style, name, category, kind, needs,
  in_library, version, content_hash, commit, round, round_commit, source: "library"|"import"|"fold"|"kept-local"|"local", at, score }`
  (`"local"`: an own copy, "This PC's own copy" below).
  Timing (2026-12-03): status starts three git processes in all, whatever the number of blocks; it reads the main
  line's history once (`git rev-list --parents HEAD`, `MainLine` in `commons.rs`) to find the commit that holds each
  round. Before, it ran a binary search of `git merge-base --is-ancestor` per recorded block (~11 each, ~600 for 54
  blocks), and since each git start costs 1-5 s on a busy Windows PC a call took ~10-12 minutes on ~10 s of CPU.
  The test `status_git_calls_do_not_grow_with_recorded_blocks` keeps it so. Measured on this PC under load (417
  blocks, 59 recorded): the status program itself took 65 s to ~10 min before, 2-3 s after, with the same output.
  `cargo xtask` also no longer waits on other builds: Cargo locks a build folder while it builds, and `--quiet` hid
  "Blocking waiting for file lock", so a status sat behind a fold's whole build. The alias builds the launcher in
  `target/xtask-launch`, and in a main checkout the launcher builds evani-xtask in `<target>/xtask`, which only other
  `cargo xtask` launches lock, for seconds (`EVANI_XTASK_OWN_TARGET=1|0` forces it on or off; a linked worktree
  defaults to the shared folder). The first call after a change to the tool builds it there once.
  A block with a recorded local version comes from `catalog/procedural/commons.json`: its map `local` (the current
  local version of each block, written by `commons fold` and `commons import`) and, older, the importer's `adopted`.
  `commit` is the main-branch commit that holds the round. A library asset with no recorded version is one row in the
  library's base style (`photoreal`) with `version: null` and the library's own score. Tested:
  `an_answer_has_one_shape_and_its_exit_code`, `status_lists_every_block_the_library_holds`.

### Pack a round (2026-11-23)

`cargo xtask commons pack --round <bundle.json> [--out <folder>] [--dry-run] [--json]` packs one round from its own
record and nothing else (`tools/xtask/src/commons_pack.rs`). Evani.App runs it; helpers don't. The **bundle** is the
round record Evani.App keeps, written beside the round's files in `<project>/.evani/commons/rounds/<round id>/`:

```json
{ "v": 1, "round": "r_01J...", "block": "rocks-pebbles@photoreal", "n": 4, "column": "<project id>:7",
  "base": { "kind": "live|local|none", "version": "<hash12>" },
  "build": { "commit": "<the round's commit>", "merge_base": "<the main-branch commit it was built on>",
             "picture_sha256": "...", "views_sha256": ["..."], "stats": { "triangles": 20640, "tier": "high" },
             "author": { "seat": "...", "model": "...", "provider": "...", "attested": true } },
  "review": { "stars": 3.5, "total": 70.0, "cats": { "silhouette": 14, "structure": 14, "material": 14, "colour": 14, "lighting": 14 },
              "against": { "picture_sha256": "...", "reference_sha256": "...", "prompt_id": "...", "prompt_version": 1, "prompt_sha256": "..." },
              "reviewer": { "seat": "...", "model": "...", "provider": "...", "attested": true }, "at": "<iso>" },
  "render": { "scene": "pebbles", "view_param": "kit.proc_field.pebbles_view", "views": [0, 1], "size": "1536x1024" },
  "reference": { "generator": "...", "made": "<iso>" },
  "paths": { "picture": "picture.png", "views": ["view1.png"], "stats": "stats.json", "reference": "reference.png",
             "prompt": "prompt.txt", "params": "params.json", "setup": "setup.json", "item": "item.json" } }
```

`paths` are plain file names beside the bundle. Also read when present: `budget { triangles, kind }` and `judged_as`
(the item card's), `leave_out` (dev-scene files), `area`, `author` (the licence name), `verdict.why` (the summary),
`paths.reference_original`. Unknown fields are ignored.

- **The close-up match evidence (2026-12-03)** is `paths.closeup` (the author's `round<N>-closeup.json`,
  `evani-closeup/1`, made by `tools/studio/closeup-crops.mjs`) with its crop pictures beside it under the plain names
  it gives (`commons_closeup.rs`; the rules: docs/ASSET_STUDIO_GUIDE.md "Close-up match before hand-in"). A bundle with
  `closeup_required: true` (Evani.App sets it for rounds started under the rule), or a run with `--require-closeup`,
  without it or with evidence that breaks a rule is refused `no-closeup` (final: the round goes back to its author),
  the build's preflight included. A bundle without the flag packs exactly as before (rounds queued before the rule);
  evidence that is present is checked either way. The evidence is never packed, so the content hash is the same with
  or without it; the proof names it: `closeup { format, outcome, crops, verdicts, evidence_sha256,
  remaining_differences }`. Test: `a_new_round_without_closeup_evidence_goes_back_and_old_rounds_pack_as_before`.

- **The code is the change from the round's engine to `build.commit`.** The engine is `build.merge_base`, moved
  forward to the newest commit of the main branch's first-parent line that `build.commit` holds (answered as
  `engine_base`): a round that merged a newer main branch since it started carries only its own change, and the
  server-rules and new-dependency checks read only that (the fault of 2026-11-25, column 95: main's own
  `apps/material-view/Cargo.toml`, merged in, was refused as the round's new dependency). A side branch the round
  merged is not that line, so its change stays the round's and every guard reads it. A fold merges the round
  `--no-ff`, which never puts it on that line, so the same bundle packs to the same package, byte for byte, before and
  after its fold (the fault of 2026-11-22, column 84: `export` found a folded round and refused it). The recorded base
  is used as it is when it is not on that line. The manifest's `version.branch` is the round's commit.
- **The triangle count is `build.stats.triangles`.** A round without one is refused (`no-stats`); pack never counts.
  A `paths.stats` file that says another number is refused (`picture-hash-mismatch`).
- **Every picture, and the reference, is the file whose SHA-256 the record names** (`build.picture_sha256`,
  `build.views_sha256`, `review.against.reference_sha256`). Another file: `picture-hash-mismatch`, final. A file that
  can't be read: `error` (Evani.App writes the round's files out again and packs again).
- **The review is the record's receipt**: `review.reviewer.model` with `attested: true` (Evani.App confirmed the model
  from its own session), a reviewer seat that is not the author's, `review.against.picture_sha256` equal to the
  build's, and the certified prompt (`prompt_id`, `prompt_version`, `prompt_sha256`, with its words in
  `paths.prompt`). The engine's own trusted list (section 4) still has the last word on the reviewer's model.
- **`--dry-run` on a bundle with `review: null` is the build's preflight**: the triangle budget, the allowed paths, the
  code rules, the server's patch rules, the params, the scene set-up and the pictures, with nothing kept. It answers
  `{ preflight: true, code_sha256, triangles, files }` and names no version (the package's own hash covers the score,
  which doesn't exist yet). Without `--dry-run`, a round with no review is refused (`not-certified`).
- **A reviewed round** answers `{ round, block, commit, merge_base, engine_base, triangles, code_sha256, files, version,
  content_hash, bytes, dir, dry_run }`. `code_sha256` is the same as the preflight's. The folder is
  `<out>/<asset>@<style>-<hash12>/` (default `<project>/.evani/commons/out`), verified and proved importable as
  `export`'s. Packing it again answers `already` with the same proof and leaves the one folder.
- **There is no local mode.** `commons pack --local-only` is refused (`local-only`): a pack for Load in Evani.dev is
  `commons export --local-only`, another command's output, which the submission check refuses.

- **A round folded before the rebuild** has no round record, so it has no bundle. `cargo xtask commons pack
  --legacy-folded <commons export's arguments> [--json]` packs it as `export` does ("A round already folded into the
  main branch" above: the main-branch commit that still holds what was scored, an empty patch) and answers as every
  commons command does: `{ legacy_folded: true, block, fold, version, content_hash, bytes, code_sha256, files, dir,
  dry_run }`, `already` on a second run, and `export`'s own sentence with its code when it is refused
  (`folded-changed-since`, `bad-arguments`, ...). `--round` here is `export`'s round number. It is for those old
  rounds only: a round built by the new flow always packs from its bundle, and nothing new is ever folded first.
- **The bundle may hold more than this command reads.** Evani.App's `bundle.json` also carries the record's other
  fields (`install`, `built_from`, `build.files`, `build.preflight`, `verdict`, `fold`, `pack`, `send`, `base.commit`):
  pack and fold ignore every field they don't name, and the package is the same with or without them.
- **The preflight keeps the website's static rules** (BUGS F-46: rounds were sent that the website refuses for good).
  What a package's own files decide is decided here first, by a copy of each of Evani.app's rules:
  - the triangle budget of the asset's kind at the High tier (`TRIANGLE_BUDGETS`, `budget_kind`; the bundle's
    `budget.triangles` is the item card's own number and stands in for the table);
  - the params (`paths.params`): at most 200, each named `kit.<id>.<name>` (three parts of lower-case letters,
    digits and `_`), each a number, and none of the render app's params the server sets itself: any
    `kit.proc_field.` name beginning `cam_`, `sun_`, `subject_off`, `stats`, `test_scene`, `time_`, `pose`,
    `measure`, `staging`, `sweep_`, `view_preset` or `studio_`. A library param (`procedural.<...>`) is not a name
    the website takes, so a round shot with one is refused here, at the build, not at the send;
  - the scene set-up (`paths.setup`): version 1, every range, the four backdrops, the view names and the shot
    sizes ("The scene set-up" below).
  A painted-on light is not a rule on a package's files: it is measured on rendered pairs (the pair check,
  `tools/studio/asset-pair-check.mjs`), and its floor (0.03) is the website's.
  The rules live as data in `tools/studio/commons-static-rules.json`, every number and verdict written by
  Evani.App's own code. `preflight_equals_server_static_rules` holds the packer's copy to it case by case and runs
  the preflight on one case of each rule; `tools/studio/commons-static-rules.test.mjs` holds the file to Evani.App's
  real code whenever that checkout is on the PC (`EVANI_APP_DIR`, or `../claude-code-desktop`), and says so when it
  is skipped. A rule changed on the website is changed in the file and the copy in one step.

Tested on temporary repositories: `pack_is_the_same_before_and_after_fold`, `build_proof_includes_stats_and_preflight`,
`local_pack_is_never_a_handin`, `a_bundle_with_the_records_other_fields_packs_the_same` (and `fold_twice_is_one_fold`
folds such a bundle), `legacy_folded_is_the_old_export_under_packs_name`,
`a_folded_round_in_a_file_other_items_share_packs_when_the_fold_merged_it_cleanly`,
`preflight_equals_server_static_rules`.

### Fold a round (2026-11-23)

`cargo xtask commons fold --round <bundle.json> [--main <branch>] [--no-check] [--json]` folds one round into the
main branch (`tools/xtask/src/commons_fold.rs`). It takes the same bundle as `pack`. Evani.App runs it; helpers
don't. It is the recipe helpers used to follow by hand (DECISIONS.md, 2026-11-04) as one command, and it **decides
nothing about quality**: whether a round is good enough to fold is Evani.App's one bar. In order:

1. **The proof first.** The round's commit is in the main branch and `catalog/procedural/commons.json` names the
   round under `local["<asset>@<style>"]`: the answer is `already`, with the same proof, and nothing is touched.
   Running it twice is once.
2. **The round as a hand-in.** `commons pack --dry-run` on the same bundle: a round that could not be packed is not
   folded (the pack's own refusal is the answer), and a round with no review is `not-certified`. The fold records the
   version and content hash that pack will give.
3. **One lock**, `.evani/commons/fold.lock` in the main checkout: a lease `{token, pid, round, heartbeat}` the running
   fold renews every 15 seconds. While it is renewed, another fold answers the wait `lock-held`. A fold that died
   stops renewing it, so after 120 seconds the next fold takes it over. **Nobody removes a lock by hand**, and no
   process id is ever probed. A fold that refuses, or whose own code fails, gives the lock back as it ends.
4. **The merge, in a worktree of its own** (`<main checkout>/.evani/worktrees/commons-fold`, made new each time; a
   dead fold's leftover is cleared first): `git merge --no-ff --no-commit <round commit>`. A file changed on both
   sides is `merge-conflict`, final, `next: author`, with the files named (`files`, `one_time_merge`): the round goes back to its author. One exception:
   `DECISIONS.md` is an add-only log, so when it is the conflict, both sides' lines are kept.
5. **The record.** `catalog/procedural/commons.json` `local["<asset>@<style>"] = { version, content_hash, source:
   "fold", round, round_commit, score: { stars, total, cats }, at }` (what `commons status` reads), and one generated
   section at the end of `DECISIONS.md`: `## Fold: <block> round <n>, <stars> stars (<date>)`.
6. **The project's check** on the merged tree (`--no-check` leaves it out). Not clean with the round and clean on the
   main branch as it is: `check-failed`, final. Not clean on the main branch either: `error`, not the round's fault.
7. **The move.** The files the fold changes are compared with the main checkout's uncommitted ones (`git status`,
   untracked folders too): any in both is the wait `main-checkout-overlap`, with the files named, and nothing moves.
   Otherwise the main checkout's files are brought to the fold's commit (`git read-tree -m -u`, which refuses rather
   than overwrite) and the branch moves by compare-and-swap (`git update-ref <branch> <new> <old>`). A branch that
   moved meanwhile is the wait `main-moved`: the files are put back and the other commit stays. Between the two
   steps a note of the move lies in `.evani/commons/fold.pending`; a fold that died there is undone by the next
   one (the files go back to where the branch is) before it folds. A main checkout on another branch is left as it
   is, and only the branch moves.

Whatever the answer, the fold leaves no lock and no worktree behind, and the owner's uncommitted files are as they
were. Proof: `{ round, block, round_commit, main, commit, recorded, version, content_hash, merged, files, checked,
main_checkout }`: `commit` is the main-branch commit that holds the round, `recorded` the commit that wrote its
record (the same one, unless the round was merged by hand before and is only recorded now: `merged: false`).

The served Material library is not rebuilt by the fold: that is Evani.App's follow-up job.

Tested on temporary repositories: `fold_twice_is_one_fold`, `fold_crash_leaves_no_lock`,
`a_fold_that_cannot_go_through_says_why_and_changes_nothing`.

### Import a version (2026-11-23)

`cargo xtask commons import <folder> ... --json` answers as every commons command does ("One answer"):

- **done**: `{ block, version, content_hash, source: "import", written: [files], already: <n>, merged: [files],
  recorded, dry_run, root }`.
- **already**: every file is the version's already and the project's record names this very adoption (the same
  content hash, version id and, when given, server score). **Nothing is written, not one byte.** A project that
  adopted the version before `local` existed is not `already`: the next import writes its `local` entry.
- **refused**: `conflict` (this project's copy differs where the version changes things; the files are named and
  nothing is written), `not-a-package`, `changes-no-code`, `check-failed` (with `--check`), `bad-arguments`. All final.
- `--worktree <checkout>` is the checkout it imports into (the same as the older `--root`).
- An import also records the block's current local version, `local["<asset>@<style>"] = { version, content_hash,
  source: "import", round: null, round_commit, score: { stars, total, cats }, at }`, beside the importer's own
  `adopted` and `versions`, so `commons status` lists a folded round and an imported version the same way.

**A downloaded version into the main branch: `cargo xtask commons fold --package <folder>`.** The main checkout
holds the owner's uncommitted files, so nothing imports straight into it. This one command is the import and its
fold together: the proof first (`already` when the catalogue at the main branch names this version for the block),
the folds' one lock, `commons import` in the fold's own worktree at the main branch's tip (a `conflict` leaves
nothing behind), one generated `## Import: <block> version <id>, <stars> stars (<date>)` section in `DECISIONS.md`,
the project's check (`check-failed` when it is clean without the version and not with it), one commit on top of
the main branch (no merge), then the same move as a round's fold (`main-checkout-overlap`, `main-moved`, the note
in `fold.pending`). The earlier copy of each changed file is kept in the main checkout's
`.evani/commons/registry/<block>/<version>/before/` for `registry version rollback --restore`. Proof: `{ block,
version, content_hash, source: "import", main, commit, recorded, written, merged, files, checked, main_checkout }`.
Evani.App's heartbeat runs it when the live version is ahead of the local one; it never runs git itself.

**Already adopted** (2026-11-24, E-12 fault A): the `already` proof is `{ block, version, content_hash, source, main,
commit, recorded, already_adopted: true }`, and `commit` is never null: a folded round's own fold when its round
commit is in this history, else the main-line commit that wrote the block's record (`record_holder`: the oldest of the
unbroken run of catalogue commits whose `local[block]` names this content hash and version), else the tip. Before, it
looked up the record's `round_commit`, which for an import is the maker's round commit on another PC, never in this
history, so it answered `commit: null` and Evani.App's online check refused it (column 71, pebbles).

Tested: `import_answers_with_its_code_and_twice_is_already`, `a_downloaded_version_is_folded_in_by_one_command`
(also: the already answer names the import's commit, and still does after later commits touch the catalogue).

### A live version over this project's own copy (2026-11-24)

The owner's rules: Evani.app is the source of truth, a round starts from the better version, and nothing is faked or
silently lost. When a live version doesn't adopt because this project has its own different copy of a file the
version changes (`conflict`: "this project's copy differs where it changes things"), Evani.App builds on the local
copy first and has it reviewed; only when live wins does it take live over the local copy. These two options of
`commons fold --package` are the engine's half (`tools/xtask/src/commons_fold.rs`). `commons import <folder>` refuses
both (`bad-arguments`): they belong to the main branch, where the replaced copy stays in git. A plain adopt's
`conflict` now ends by naming both options.

**`--explain`** is read only: no lock, no worktree, no check, nothing written. It weighs the version against the main
branch's tip with the importer's own planner (`file_states_at`), so what it says is what the import does. Proof:

```text
{ explain: true, block, version, content_hash, main, at: <tip>, already_adopted, adoptable,
  engine: { package_commit, known_here, on_main_line },
  files: [ { path, state: "as-version"|"as-base"|"merges"|"conflict", why, committed, uncommitted,
             last_commit: { commit, at, subject } | null, owned, shared_with: [ { kind, name, why } ] } ],
  conflicts: [paths], merges: [paths], shared: [paths], uncommitted: [paths],
  over_local: { replaces: [paths], needs_shared, blocked_by_uncommitted, possible, replaced_commit: <tip> },
  words }
```

`as-base`: the project's copy is the version's base, so it takes the version's file. `merges`: changed here elsewhere
in the file; a plain import merges it, `--over-local` replaces it. `conflict`: changed here where the version changes
it, missing, or a different file already there (`why` says which). `committed`: the file is in the main branch's
history (`last_commit` is the last main-line commit that touched it); `uncommitted`: the main checkout has unsaved
changes in it. `engine.known_here`: the commit the version was made on is in this history; `on_main_line`: the main
branch holds it.

**Shared files.** A file is a block's own (`owned: true`, `shared_with: []`) only when it is a `.rs` file directly in
the procedural library's sources or the dev scene's (`crates/evani-procedural-lib/src/`,
`examples/proc-field/kits/evani-kit-proc-field/src/`), is not `Cargo.toml`, `lib.rs`, `mod.rs`, `main.rs` or
`build.rs`, no other file of that folder calls into it (`<stem>::`), and no other block's record or Fold/Import commit
names it. Everything else is shared, and `shared_with` says with whom (at most 20): `structural` (a crate manifest, a
crate root, the library's catalogue), `block` (another block's record in `commons.json`, its version history, or a
main-line `Fold:`/`Import:` commit that changed the file), `file` (a library file that calls into it: flat terrain's
`flat.rs` is used by `terrain.rs`), `crate` (an engine crate's file, a shader: the crates whose `Cargo.toml` depend on
that crate, so evani-grass's `grass_common.wgsl` is shared with everything that uses evani-grass).

**`--over-local`** takes the version over the main branch's own copy of the version's files in **one commit on the
main branch**: every file of the package becomes the version's own file (never merged); nothing else changes. In
order: the `already` proof (as above); refused `local-uncommitted` when any file of the package has uncommitted
changes in the main checkout (so the copy it replaces can always come back from git; not final); refused
`shared-file` (final) when a copy it would replace is shared, unless `--shared` is given; then the folds' lock, the
import in the fold's worktree, the generated `## Import over the local copy: <block> version <id>, <stars> stars
(<date>)` section in `DECISIONS.md` (it names the replaced files and `git checkout <replaced> -- <file>`), **the
project's check** (always: `--over-local --no-check` is `bad-arguments`, so a version that can't build on this engine
is `check-failed`, final, and never forced), the commit `Import over the local copy: ...`, and the same move as every
fold (`main-checkout-overlap`, `main-moved`). The replaced copies are also kept in
`.evani/commons/registry/<block>/<version>/before/`. Proof: the import's, plus `over_local: true`, `replaced` (the
main commit before, which holds the replaced copy), `engine` (the package's engine commit) and `taken: [{ path, state,
why, last_commit, shared_with }]`. Running it again answers `already` with the new commit.

It never runs by itself: Evani.App calls it only after its own review says live beats the local copy. It was not run
on any live column when it was built (flat terrain's column 80 holds newer local work than live).

Tested: `a_live_version_is_explained_then_taken_over_the_local_copy` (column 80's case on a fixture: the plain adopt
refused and pointing at both options; `--explain` file by file with nothing changed; the arguments; an uncommitted
file refused; a failing check refused; one commit with the version's files and the replaced copy still in git; twice
is `already`; a shared shader refused without `--shared` and taken with it).

### The same round, packed again (2026-11-26)

A round folded here can go live under **another version id** than the fold recorded: Evani.App packs a folded round
again before it sends it when the first package can't go as it is (a first version goes to the Community area with
its untouched reference, `area` and `reference.original` in `commons.json`; Evani.App `handin.ts`, 25 Nov), and the
content hash covers the manifest. The code is the same, byte for byte. The engine's record kept the fold's id, so
`commons stats` labelled every composite's linked block with it and Evani.app's hand-in check refused the composite
(`blocks-mismatch`; column 119, Mountains: Shrubs `c56c14a1a9c7` recorded, `65d520ac7ca3` live). The plain adopt of the
live package refused it too (`conflict`): later folds had changed the round's shared files (crate roots, feature
lists) beside its own lines, and `--over-local` would have rolled those back.

**`commons fold --package <live package>`** now records such a package's id and writes no file, when all three hold:
the block's current record (`local`, a fold or an import, never kept-local) names the package's round commit
(`version.commit`); that commit is in the main branch's history; and every file of the package, read at that commit
with the importer's own planner, is already the version's. Then `local[<block>]` keeps its round, round commit,
source and score, takes the package's `version` and `content_hash` (and Evani.app's stars with `--server-score`), and
gets `repacked: { from, last, at }` (`from` the first id the round was recorded under, kept through every later
re-pack; `last` the id just before; each `{ version, content_hash }`); nothing else changes (no code file, no `adopted`, no version
history). One commit `Record: <block> round <round> is version <id> (the same round packed again; was <old>; ...)` and
a `## Record: ...` section in `DECISIONS.md`, through the folds' lock, worktree, check and compare-and-swap. Proof: the
import's shape with `same_round: true`, `round`, `round_commit`, `was`, `written: 0`. Again: `already`; the round's own
`fold --round` stays `already`. Any other package (another round, a newer local round, a kept copy, a package whose
files differ from the round's) is weighed exactly as before, so a real difference still refuses. `--explain` says
`same_round: {round, round_commit, was}` and `adoptable: true`. `--over-local` is unchanged.

**Packed before the round was merged again (2026-12-07).** A round can also go live from an *earlier* commit of its
own branch than the fold recorded: Evani.App packed and sent it first, then its fold clashed with blocks folded
meanwhile, the author merged the main branch into the round again (once or several times), and the fold took the round
at that last merge. Same round, same code, two ids (Gothic flower beds: live `13d4be481936` packed at `6b04257`, fold
`49193c3ce82a` at `ff9b3ec`; Gothic leaf litter: live `3510e1d8e600` at `f79b22c`, fold `2ffb47ce3ea5` at `3e57c42`;
column 153's hand-in refused `blocks-mismatch`). The record's round commit then is not the package's `version.commit`,
and the plain adopt refuses it (`conflict` in the shared crate roots and feature lists). `fold --package` records it
the same way when, besides the record and the package being its commit's code: every commit after the package's
commit on the recorded round commit's first-parent line is a merge (the author only merged); the round's change at the
recorded commit, measured from the newest main-branch commit it merged in (the pack's own engine base), touches no
other file a package carries; and that change is the package's, line for line, with comments, blank lines and spacing
set aside, moved lines (a registration line in another place) cancelling out, and every `any(feature = ...)` list read
as one (a scene-precedence list grows with every other block's scene merged in); every file the package adds is the
same code in the same order. An edit commit after the pack, or a merge that changed the block's code, is weighed as
before and still refuses. The proof and `same_round` also carry `packed_at` and `merges`, and the `DECISIONS.md` line
says where it was packed.

Tested: `the_same_round_packed_again_adopts_the_live_id_and_writes_no_file` (the explain, the record, no code file,
`already` twice, the round's fold still `already`, a third pack keeping the first id; still refused: another
round's package, a package naming the round's commit whose code differs, a kept-local record).

### Recorded from: the code proof (2026-12-07)

A re-recorded block has two ids for one round (above), and a composite built from the earlier id is labelled "built
from an older version" until Evani.App reads the two as one. It may do so **only on the engine's proof that the code
is the same**, never on `repacked.from` alone. The proof is a hash of each id's code, normalised exactly as the fold
weighs it (`commons_fold::same_code_lines`: comments, blank lines and spacing dropped, moved lines cancelling out,
`#![cfg(` read as `#[cfg(`, every `any(...)` list of only `feature = "..."` items read as `any(...)`), named
`code_norm: "same-code-lines/1"`. The hash is `sha256:` of one line per normalised code line the change adds or
removes, `<count>\t<line>\n`, in byte order (`count` +n added, -n removed; lines that cancel are left out).

- **Each id's code.** The new id: its package (`<block>-<id>` under `.evani/commons/out` or `evani/commons/out`,
  sealed with the record's content hash), every file from the package's base to its version. An earlier id: its own
  package when it is still there (`from: "package"`), else the round's code at the record's `round_commit`, the code
  the fold recorded that id for, measured from the same engine base `fold --package` measured it from (the newest
  main-branch commit the round holds, from the package's engine commit), every file a package may carry
  (`from: "round_commit"`).
- **Stored by `fold --package`.** The record it writes carries `repacked.code_hash` (the new id),
  `repacked.from.code_hash`, `repacked.last.code_hash` and `repacked.code_norm`; its proof carries
  `code: { norm, new, last, from, match }`. Records written before 2026-12-07 (Gothic leaf litter
  `2ffb47ce3ea5` → `3510e1d8e600`, flower beds `49193c3ce82a` → `13d4be481936`, and the earlier five) have no stored
  hash: the command below derives them; nobody edits the record by hand.
- **`cargo xtask commons recorded-from [--block <id>] [--in <folder>]... [--json]`**, read only. For every block whose
  local record has `repacked` (or the one `--block` names; a block with none is refused `bad-arguments`), it
  re-computes both hashes from the packages (`--in` adds a folder to look in, first), compares them, and checks any
  stored hash against the re-computed one. With `--json` the last line of standard output is the one answer
  ("One answer"); `proof` is:

```json
{
  "format": "evani-commons-recorded-from/1",
  "code_norm": "same-code-lines/1",
  "all_match": true,
  "blocks": [{
    "block": "material-land-grass-ground-leaf-litter-autumn@gothic",
    "round": "r_01M8V7MV2FJYCBKB8RTYNCTA0Z", "round_commit": "<40 hex>", "at": "<iso: when it was recorded again>",
    "old":  { "version": "2ffb47ce3ea5", "content_hash": "sha256:...", "code_hash": "sha256:..." | null,
              "from": "package" | "round_commit" | null, "package": "<folder>" | null },
    "last": null | { ...as old: the id just before the current one, when it is not `old` },
    "new":  { "version": "3510e1d8e600", "content_hash": "sha256:...", "code_hash": "sha256:..." | null,
              "package": "<folder>" | null },
    "match": true,
    "stored": { "old": "sha256:..." | null, "last": "sha256:..." | null, "new": "sha256:..." | null },
    "stored_agrees": true | false | null,
    "problems": []
  }]
}
```

  `match` is true only when the new id's package was found and re-hashed and every earlier id's re-computed hash equals
  it. Read it this way: **treat `old.version` (and `last.version`) as `new.version` only when `match` is true**; a
  missing package or an unreadable round commit is `match: false` with a sentence in `problems`, never a guess.
  `stored_agrees` is null when the record stored no hash, else whether every stored hash equals the re-computed one
  (false means the record was changed by hand: do not alias). `all_match` is true when there is at least one block and
  every one matches. Exit code 0 when it ran, whatever it found.

Tested: `recorded_from_proves_the_same_code_and_refuses_different_code` (the stored hashes, the JSON shape, `--block`,
no package means no match, a forged stored hash is caught, an old package of other code never matches, read only) and
`code_hash_follows_the_folds_normalisation` (`commons_tests.rs`).

### Keep local when live can't be taken (2026-11-25)

The rule (Evani.App's flow): when a block's round did not beat Evani.app's live version, and taking the live version
over this PC's copy would break the build or change other blocks, the flow keeps this PC's copy and builds on it
without asking the owner. Live stays the bar for sending: a kept copy is never sent. The evidence: columns 113
(clouds: the live clouds.rs has no voxel code) and 114 (sun and moon: the live library root drops five modules and
13 other library entries roll back), `.evani/tmp/clouds-live/` and `.evani/tmp/sunmoon-live/`. Code:
`tools/xtask/src/commons_breaks.rs`, `commons_trial.rs`, `commons_keep.rs`.

**`over_local.breaks`** (in `--explain`'s `over_local`, beside the fields above; read only, nothing built):

```text
over_local: { ..., breaks: [ { kind: "build"|"catalogue"|"other-block", block?: <canonical>, asset?: <asset>,
                               words: <one plain sentence, at most 300 characters>, files?: [paths],
                               entries?: [<category>/<id> or a catalogue path], source: "static"|"trial" } ],
              clean: <breaks is empty>, checked: "static"|"static+trial",
              words: <one plain sentence over all of them; says plainly when static detection found nothing and
                      that nothing was built>,
              history: [ { path, state, base: "exact"|"nearest"|"unknown"|"added", base_commit,
                           newer: [ { commit, subject, block|null } ] } ],
              trial: null | { ran, passed, exit_code, command, at, written, failures: [lines], seconds,
                              worktree, removed, target } }
```

An empty `breaks` means static detection found nothing: it never says the build passes (`--trial` does that). The
most serious come first (build, other-block, catalogue). `block` is canonical (`commons_ids`): `<asset>@<style>`,
or the asset alone for a catalogue entry every style shares; `asset` is always its asset part. `possible` and the
other fields above keep their meaning. What is weighed: every file `--over-local` would write, at the main branch's
tip, read from git:

- **catalogue**: `catalog/procedural/library.json` entry by entry (`<category>/<id>`), with the version's base to
  tell this PC's newer change from the live round's: an entry the live file has none of ("drops"), an entry whose
  fields it would roll back to the base ("rolls back this PC's newer staging"), an entry the live round changes, an
  entry it adds. The block's own entry counts only when another style of it shares it. Every other catalogue file
  the version carries: its entries two levels deep.
- **other-block**: (1) the main line's folds and imports since the version's base that changed a replaced file
  (`history`: the base found by its blob id, else the nearest copy line by line), named from their commit subjects
  (`Fold: <block>`, `Fold: <name>, <Style> style`, `Join asset-studio/col<N>-<slug>-...: fold: <name> (<style>)`)
  or from the records' round commits; (2) the blocks a replaced module file is built for (its own feature gate in
  the crate root, in every style this project knows); (3) blocks whose module (`mod x;`) or gated lines
  (`feature = "<block>"`) the live copy leaves out.
- **build** (static): a module a crate root leaves out that other code still names (`crate::x`, `<crate>::x`), a
  public item a replaced file drops that other code still calls (`x::item`), a Cargo feature a replaced `Cargo.toml`
  drops that code or another manifest still names. Test-only modules (`#[cfg(test)]`) don't count.

**`--trial`** (with `--explain`; `--trial-target <dir>` names cargo's target folder, default `CARGO_TARGET_DIR`, else
the aimed checkout's `target`): the slower proof. A throwaway worktree of the tip under
`<checkout>/.evani/tmp/commons-trial/`, the version written over it exactly as `--over-local` would (the importer),
this program's own `check --quick` there (static checks, then build, clippy and tests of the touched crates and their
dependents), every line echoed to stderr as it comes (stdout keeps the one answer). What failed joins `breaks` as
kind `build`, `source: "trial"`; a failed trial always adds at least one. The worktree is removed on every path
(`trial.removed`). The owner's checkout is never touched.

**A side copy acts on itself only.** `fold --package` (plain, `--explain`, `--over-local [--shared]`, `--trial`) and
`keep-local` act on the checkout they are aimed at (the one they run in, or `EVANI_ENGINE_ROOT`): the project's main
checkout as before, or a side copy (a worktree of its own), with its own lock, fold worktree and branch. From a side
copy, `--main` may not name a branch another checkout has (`bad-arguments`). The answers carry `checkout`.
(`fold --round` and `ids migrate` still fold into the main checkout's branch.)

**`cargo xtask commons keep-local <block> (--package <live package folder> | --over <live version>) --reason <words>
[--files <path,path...>] [--main <branch>] [--no-check] [--json]`** records this PC's current copy of a block as its
local version:

- its files: `--files`, else the live package's code files (not the catalogue), else every file the main line's
  folds and imports of the block changed; refused `local-uncommitted` when one has uncommitted changes;
- its version id: 12 hex from the block and each file's git blob at the tip (the same copy is the same id);
- written like a fold (the folds' lock, their worktree, the project's check, one commit `Keep local: <block> version
  <id> over live <live> (cargo xtask commons keep-local)`, a DECISIONS line, compare-and-swap): `local[<block>]` =
  `{ version, content_hash, source: "kept-local", kept_local: true, round: null, round_commit: null, score: null,
  commit: <40 hex: the tip, which holds the kept copy>, files: [{ path, blob }], over_live: { version, content_hash },
  reason, at, local_before: <the record it sat on, whole> }`. No other file changes; the round history is untouched
  (`local_before` keeps the record; a fold of that round still answers `already`);
- proof: `{ block, block_id, version_id, version, content_hash, commit, recorded, kept_local: true, over_live, reason,
  files, main, checkout, ... }`; the same copy kept over the same live version again: `already`, nothing written.

`commons status` shows the row as the block's version (`version`, `commit`, `source: "kept-local"`, `round: null`,
plus `kept_local: true`, `kept: { over_live, reason, local_before }`); the composite's part lookup
(`commons stats`' `linked`) and the scene's block versions read it like any local version. `commons pack` refuses a
bundle that says `kept_local: true` or names a kept-local version (`kept-local`, final); `commons submission`
refuses a package that says so or whose version is one.

Tested (`tools/xtask/src/commons_keep_tests.rs`): `explain_names_what_taking_live_over_local_would_break` (a
dropped library entry, a shared file holding another style's fold, a crate root leaving out a module the sky dome
uses, a clean take; nothing changed), `the_trial_builds_in_a_throwaway_copy_and_adds_what_failed`,
`a_side_copy_is_its_own_target_and_the_main_checkout_is_untouched`,
`a_kept_copy_is_a_local_version_composites_use_and_is_never_sent` (keep, again `already`, status, the composite's
lookup, pack and submission refused, a changed copy a new id, an uncommitted file refused),
`keep_local_takes_a_short_id_and_records_the_long_one` (and `unknown-flag`). Real data, read only:
`.evani/tmp/commons-keep-local/` (both live packages).

### This PC's own copy (2026-12-01)

The case (Stony scar, column 147): the owner turned down rounds 2 to 5 after they were folded, and their code was
reverted, so the block's own files are again the approved round 1's; but round 1's live package can no longer be
folded back (a later block's fold changed the shared crate root beside its lines: `fold --package --explain` says
`conflict`, correctly), and the record still named round 5. Nothing recorded the truth: these files are this PC's own
copy. Code: `tools/xtask/src/commons_own.rs`.

**`cargo xtask commons own-copy <block> --reason <words> [--files <path,path...>] [--main <branch>] [--dry-run]
[--json]`** records it, one block per run, with no force flag of any kind. **It asserts only that the block's own
files, as they stand at the main branch's tip, are this PC's copy. It says nothing about approval**: it names no
round and no approved version, is never packed or sent, and Evani.app's live version stays the bar. **Run it only
when the owner asks for it**, never on a timer or as an automatic way to unstick a column: its guard compares exact
files with the recorded round only, so after any committed edit a turned-down round's files could be recorded as an
own copy.

- **Its files**: the block's own files by the engine's rule for them, the one explain's `owned` uses (a `.rs` file
  directly in `crates/evani-procedural-lib/src/` or `examples/proc-field/kits/evani-kit-proc-field/src/`, not a
  crate root or manifest, that no other block's fold or import names and no other library file calls into), judged
  both ways from the main line: **this block's** when a main-line commit that changed it is a fold, import or join of
  this block (its subject starts `Fold: `, `Import: `, `Import over the local copy: `, `Keep local: ` or `Join
  asset-studio/col` and names the block, never a `Revert`), or brought in a round commit a record of this block ever
  named; **not this block's alone** when any main-line commit that changed it, or any commit such a merge brought in
  that changed it, names another block in its subject (anywhere, so a column's join counts), or brought in another
  block's recorded round commit. Records are read at every commit that changed `catalog/procedural/commons.json`.
  `--files` must name exactly that whole set (an own copy never leaves one of the block's own files out); anything
  else is refused `not-own-file`. An own file with uncommitted changes in the checkout it is aimed at:
  `local-uncommitted`.
- **Never a recorded round relabelled**: when a file the round in the block's current record changed (at that
  round's fold, or the commit that wrote an import's record) is still as the round left it, or every own file is when
  the round changed none, it is refused `same-as-recorded`: a turned-down round's files become an own copy only once
  they are reverted or changed. (Stony scar: refused on round 5's files; recorded once its files are round 1's.)
- **One branch**: it writes only on the branch of the checkout it runs in; `--main` naming any other branch (one
  checked out elsewhere, a column branch, none) is refused `bad-arguments`. The files are judged at the tip it
  starts from; if the branch moves before the lock is taken, it answers `main-moved` (run it again).
- **Its version id**: keep-local's content id (12 hex of the block and each file's git blob at the tip): the same
  copy is the same id. It may **never** equal an id the block has had: any id the block's records named at any
  commit that changed `catalog/procedural/commons.json` (each row and the rows it sat on, the importer's `adopted`
  and `versions`, merged records and the rows they sat on; earlier own copies excepted, as the same files are the
  same copy), a live version downloaded here (`.evani/commons/registry/<block>/<id>`), a package (`<block>-<id>`
  under `.evani/commons/out` or `evani/commons/out`) or a round bundle's ids (`.evani/commons/rounds/*/bundle.json`:
  its base, fold, pack and send); otherwise `known-version`, nothing written. So it can never pose as the live
  version, a round or a package. (The id is made in keep-local's own hash domain, so this check is defence in depth.)
- **Written like a fold**: the folds' one lock, their worktree at the main branch, the project's check, one commit
  `Record: <block> is this PC's own copy <id> (cargo xtask commons own-copy)` with a DECISIONS section, the branch
  moved by compare-and-swap; only `catalog/procedural/commons.json` and `DECISIONS.md` change. `--dry-run` runs every
  refusal and prints the row it would write; nothing is locked or written.
- **The row**, `local[<block>]`: `{ version, content_hash: "sha256:<of the block and the path/blob list>", source:
  "local", round: null, round_commit: null, score: null, commit: <40 hex: the tip, which holds the copy>, files: [{
  path, blob }], reason, at, local_before: <the row it replaced, whole> }`. Never `kept_local`, never source
  `kept-local` or `import`.
- **Proof**: `{ block, block_id, version_id, version, content_hash, source: "local", commit, recorded, reason, files,
  row, main, checkout, dry_run, ... }`; the same copy again: `already`, nothing written.

`commons status` shows the row as the block's version with `source: "local"` (`kept_local: false`, `kept: null`, the
shape of every other row). `commons pack` refuses a bundle that says it is an own copy (`own_copy: true` or
`source: "local"`) or names an own-copy row's version, and `commons submission` a package that says so or whose
version is one (`own-copy`, final); a round that only starts from the own copy (its `base`) is an ordinary round.
What really keeps an own copy from being sent is the chain before it: a send needs a certified review of a round.
A composite's linked blocks (`commons stats`' `linked`) carry `own_copy: true` for a part recorded as an own copy
(no other row changes). Explain and the plain fold are unchanged: the plain fold of the live package still refuses
with `conflict` (Evani.App builds on the own copy only when it sees that code). Over an own copy (also with
`keep-local` rows recorded on top of it), `commons fold --round` refuses a round already in the main history (`own-copy-recorded`: a turned-down round, or the live round,
is never written back over it without a content check); a new round folds as always, and the owner's next approved
round replaces the row by that ordinary fold.

Tested (`tools/xtask/src/commons_own_tests.rs`, a repository shaped like Stony scar's history):
`own_copy_records_this_pcs_copy_and_nothing_else` (the dry run's row, the written row exactly, one commit with only
the record and the log, `already`, the status row and its shape, `conflict` before and after, explain unchanged for
this block and another, pack refused by id and by the bundle's fields, a round based on it not refused, submission
refused, the composite's marker, a changed copy, an earlier own copy's id coming back),
`own_copy_refuses_known_ids_shared_files_and_unsaved_work` (a package id in both out folders, a live download, a
round recorded once, a shared file, a crate root, a manifest, another block's file, a file the block never changed,
an uncommitted file, `unknown-flag` for `--force` and `--over-local`, one block per run, a reason),
`own_copy_never_relabels_a_recorded_round` (round 2 unreverted, half reverted, `--files` naming a subset, then
fully reverted), `fold_round_never_records_over_an_own_copy` (round 2 and round 1 re-folded after one and after two
own copies), `fold_round_never_records_over_an_own_copy_kept_local` (keep-local over the own copy, then round 2
re-folded), `own_files_are_judged_by_records_and_joins_both_ways` (another column's join, another block's recorded
round brought in by a plain merge, a hand commit and a revert that only mention the block's column) and
`own_copy_writes_only_on_this_checkouts_branch` (a branch checked out elsewhere, a column branch, none). Each of
the four after the first (not counting the kept-local one), and the hand-in and composite parts of the first, fail
on the first version of the command (99f99a221); the kept-local one fails on the reviewed version (11ff86f1b).

### One name per block (2026-11-25)

A catalogue material has two ids: the long catalogue key `material-<category>-<subcategory>-<name>`
(`material-land-snow-ice-ground-snow-fresh-powder`, what Evani.app's live items use) and the short library
feature `material-<name>` (`material-snow-fresh-powder`). The long one is the block's one name; the short one is
an alias every command accepts. Every other block (rocks, sky, terrain, vegetation, trees, buildings, mechanics)
has one name and is unchanged. One resolver (`tools/xtask/src/commons_ids.rs`, from the checkout's
`catalog/materials/materials.json`) serves pack, export, fold, import, stats, status, the registry's `--item` and
the composite's block versions:

- **pack / export**: the package's `asset.key` is the long id; `asset.feature` and `render.asset_feature` are
  `evani-procedural-lib/<short>`, the library's real Cargo feature. A material round packed now gets another version
  id than before this change; non-material packages are byte for byte the same. Packages already made still verify
  and import (their key is read through the resolver).
- **fold / import**: recorded under `local`, `adopted` and `versions` by the long id. A record of the same block still
  under its short id is moved, whole, into the record's `merged` list (`{ block, into, table, record, at, why }`);
  nothing is dropped. "Already" finds a round or version under either name.
- **answers**: pack, fold and import `--json` carry `block_id: { given, canonical, feature, aliased }`; their `block`
  is the long one. `commons status` has one row per block, with `aliases` and, when records were merged into it,
  `merged: [{ block, table, version, round, score, migrated }]`. `commons stats` writes `asset_id`.
- **a block recorded under both names**: the current record is the one with the higher trusted score
  (`score.total`, then stars, then the later time); readers (status, stats) already see it so.
- `cargo xtask commons ids --resolve <asset or block> [--json]`: every name of it (read only).
- `cargo xtask commons ids migrate [--dry-run] [--main <branch>] [--no-check] [--json]`: the main branch's record
  brought to one name per block, by the folds' own lock, worktree and compare-and-swap, in one commit
  ("Records: one name per block"). `--dry-run` says what it would change; run twice it answers `already`.

Tested: `commons_ids::tests` (both ways, every catalogue material, pass-through, the double record, idempotent),
`a_material_packs_under_its_long_id_with_the_real_library_feature`,
`a_fold_under_either_id_leaves_one_record_and_status_shows_one_block`,
`a_live_long_id_version_imports_over_a_short_id_record_and_old_short_packages_still_read`,
`the_records_migration_merges_a_double_record_once`, `a_composites_linked_material_gets_its_one_current_version`.

### Using an asset in another project: a recipe (2026-12-04)

An Evani.commons asset is a **recipe**: generator code and parameters, plus the reference it was judged against. A project that uses one (downloaded, adopted, or pinned into a game) starts from the recipe and may tune its parameters and adapt or extend its geometry and materials to make the geometry and look it wants. It is a reference that makes that work easier, not a fixed output to copy vertex- or pixel-exact, and nobody expects the shipped result to equal the block's own output. The owner's words and the one rule: DECISIONS.md "Evani.commons assets are recipes, not exact copies".

- **Rounds are unchanged.** A Commons round is still judged against its *own* stored reference by the same author and reviewer checks (close-up crops, hand-in checks, scores), and the fold, pack and publish steps below are as they were. The recipe rule is about what a *consuming* project may do, not about how a round is judged.
- **A pinned game recipe is a different thing.** "Pinned recipes" below fixes *which version* of each block a game starts from (the approved one, never a newer local block or a stand-in). It fixes the starting point, not the shipped output: the game may still tune and adapt each pinned block toward its own target (docs/AI_GUIDANCE.md "Close-up match" is the matching rule against that target).
- **A block is built to a seed and can be re-seeded (2026-12-07).** Every round, reference and folded version is built at the block's default seed, so it stays reproducible; a game that uses the block may set its own seed (`{"procedural.rocks.pebbles.seed": 7}` in its kit's `params.json`) for its own variation in the same style, or keep the default. A pinned recipe fixes the version, not the seed. The fold refuses a block that ignores its seed. How: docs/PROCEDURAL.md "Seeds"; the rule: DECISIONS.md "Blocks are built to a seed and can be re-seeded".

### Pinned recipes (2026-11-28)

The owner pins blocks to the chat in Evani.App ("Pin to chat" on a block) and asks for a game; the game must start from exactly
those blocks, each at the version approved on evani.app, never a newer local one or a stand-in (the version is pinned, the
output is not: see "Using an asset in another project: a recipe" above). Evani.App writes the
list as `<project>/.evani/recipes/current.json` (`evani-recipe/1`: `blocks: [{ id, name, kind, category, approved,
engine? }]`, `approved` = `<asset>@<style>#<hash12>` or `null` for not live yet, `engine: true` for a code mechanic) and
appends readable `BEGIN GAME RECIPE` lines to the message; the tools read only the file. The model is Cargo's
`--locked` and Go's `go.sum` (ideas only): the recipe is the manifest, `evani-commons.lock` is the lock, and the check
never writes. Code: `tools/xtask/src/commons_recipe.rs` (apply), `tools/evani-guide/src/recipe.rs` (formats, the one
lock serialiser, the engine's record of each block, the check).

```text
cargo xtask commons recipe apply <recipe.json> [<game id> | --app-dir <app folder>] [--strict] [--prune] [--offline] [--dry-run] [--json]
cargo xtask commons recipe check [<game id> | --app-dir <app folder>] [--json]
```

A game kept outside the engine (not under `apps/`) gives its app folder instead of an id, e.g. `cargo xtask commons recipe apply
<recipe.json> --app-dir <game>/apps/<id>`; its `evani-commons.lock` is written in that game's own workspace folder, never in the
engine checkout. `--app-dir` is accepted by `commons recipe apply|check` only; every other `commons` command works on the
engine's own checkout and refuses it. Test: `tools/xtask/tests/recipe_app_dir.rs`.

- **apply** resolves and verifies every block before writing anything: the id rule (`^[a-z0-9][a-z0-9-]{1,60}@[a-z0-9][a-z0-9-]{1,30}$`), the
  kind word (one table, `KINDS`: `model`, `material`, `mix`, `mechanic`, `""`; the engine's kind is the truth), the
  approved hash12 equal to this checkout's recorded version (`catalog/procedural/commons.json` `local`, then `adopted`;
  a material by its long id or short alias), a kept-local record refused, the record's full `content_hash` starting
  with that version, and any package folder this PC holds for it (`.evani/commons/out|cache/<asset>@<style>-<hash12>`)
  verified to the same full hash. A composite brings its blocks (`blocks.json` `needs` for a library asset, as `commons
  stats` links them; the library feature for a mix), each at the version its round's stats say it was built with
  (`.evani/commons/rounds/<round>/`), else the engine's record; none is `recipe-unversioned-part`. A block not live yet
  is left out and named (`not_used`), never replaced; `--strict` refuses the whole recipe for it. Any other refusal
  writes nothing.
- **What it writes**: `[modules] procedural` of the game's `evani.toml` becomes exactly the pinned blocks' own
  asset-level parts (and `compose` plus the parts of a composite); parts no pinned block or other lock entry needs,
  and whole categories, are taken out (`removed`). The app crate gets a `procedural-<part>` feature per part and its
  `default` mirrors the list. A pinned mechanic becomes a feature of the kit's `evani-mechanics` dependency (a kit
  mechanic nothing pins is reported, never taken out: kit code uses it). Each file through a temporary file, all put
  back if one write fails. Run twice it answers `already` and writes nothing, also on a later engine commit.
- **The lock** `evani-commons.lock` (`evani-commons-lock/1`) beside the game's `evani.toml` (a game outside this
  repository: its project folder). Evani.App's register writes the same file, so apply re-reads it just before its
  write and upserts only its own entries: every other entry (`mine:`/`lib:` ids, `auto`, `via: scene|download|...`)
  and every unknown field is kept; on one id the same ref keeps its `since`, a newer `since` wins a changed revision,
  `used_in` lists are joined. Layout (byte for byte Evani.App's `formatCommonsLock`, held by a fixture test): `format`,
  `note`, `items`, one compact entry per line sorted by id, keys `id, ref, name, kind, source, approved, since, via,
  used_in, recipe, auto, content_hash, engine_commit`, then others by name. Apply writes `via: "recipe"` for a pin and
  `via: "part-of:<composite id>"` for a pulled-in part, `used_in: ["evani.toml"]`, the full `content_hash` and the
  `engine_commit` it was verified at. A mechanic is an engine block: `source: "engine"`, `approved: null`, ref
  `<id>#<commit12>`, `spec_hash` (`sha256:` + the catalogue's spec hash) and `content_hash` (its source file).
  Entries the recipe no longer pins stay (`stale`) until `--prune`.
- **check** (also part of `cargo xtask check` for every game with a lock or a recipe; a game with neither costs two
  file looks) never writes and needs no network or build. ERRORs, each with a `fix:` line and a code: the lock does
  not parse, is unsorted or names an id twice; a ref differs from the engine's record or the recipe's approved hash;
  a full content hash differs (`recipe-hash-mismatch`); the game switches on a part, mechanic or `[materials]` recipe
  family no lock entry pins, or a whole category (`unlisted-block`); a locked block is not switched on; a `used_in`
  path is missing; a recipe pin is not in the lock or a recipe entry is no longer pinned; a mechanic's spec or code
  changed since it was locked; a not-live block switched on anyway. Not-live pins are notes. A `via: "download"`
  entry (a later slice: Evani.App fetches the package into `evani/commons/<asset>/<style>/<hash12>`) satisfies the
  list; when this engine doesn't hold that version it is a warning, `recipe-engine-lacks-version` ("build against an
  engine that holds it"): listed and locked is one fact, drawable is another. `--json` answers `{ games, problems,
  notes, listed: [{ game, lock, items: [{ id, ref, kind, source, via, on }] }] }` (for Evani.App's reconcile).
- **Offline**: slice 1 downloads nothing (`--offline` is accepted and is the only mode); it uses what this engine
  checkout holds. A game outside this repository works today when it builds against this checkout.

Tested (`cargo test -p evani-xtask commons_recipe`, `cargo test -p evani-guide recipe`): a five-block recipe applied,
checked clean and `already` twice; the five real blocks (distance fog, pebbles, shrubs, oak bark and the pine trees
with their bark and needles) on a copy of this engine's records, and the kept-local sky dome refused; one refusal per
code, each writing nothing; a composite's parts; the check on an unlisted block, a category, a switched-off block and
each hand edit of the lock; not live; a mechanic; the two writers; Evani.App's lock and recipe samples.

### What packs, imports (2026-11-19)

One rule, held by the packer, the submission check, the tab and the importer alike: **a package `commons export` keeps can always be imported, and a package the importer can't take in is never kept or sent.**

- **A version is a code change.** Its `patch.diff` changes at least one file (the files it names are exactly `code.paths`), or it is a round already folded into the main branch (`code.folded`, empty patch). `params.json` holds only the live overrides of the scored picture: neither `commons import` nor `library build` applies them, so **settings alone are never a version**. The packer refuses such a round ("nothing in the procedural library or material crates changed"); `verify` refuses a package with an empty patch and no `code.folded` as "it changes no code" (before 2026-11-19 it said "the files in patch.diff don't match code.paths", which was misleading: both lists were empty). To share a tuned look, put the values into the code's defaults in the round's commit.
- **`commons importable <folder> [--at <commit>] [--json]`** proves it, cheaply: the package is verified, then the importer's own planner (the same function `import` uses) runs against the files of `<commit>` read from git (default: the package's own engine commit). No checkout and no build. At its own engine commit it must adopt with nothing merged (its base copies are that commit's files) and change at least one file (a folded round: find every file already as the version). Proves: `commons import` into a clean checkout of that commit writes exactly the round's files and refuses nothing. Doesn't prove: that the result builds (the round's own build and `library build` do), or how it sits on a later engine with other versions (`--at <later>` answers that for one version; the library builder holds back a clash).
- **export** runs it on the finished package before keeping it (a refusal leaves nothing in the out folder: "commons export refused (it would not import): ..."); **submission** runs it before printing a record (a refusal is "commons submission refused: it would not import (...)", one line), and the record carries `import: { importable, at, files }`.
- **The tab** (1.5.100, `importcheck.js`) holds a package posted to `commons_packaged` to the importer's shape rule and says a refusal of this kind as **"Can't be packed: <plain reason>"**, with no Retry (packing it again gives the same package).
- Tested: `what_packs_imports_a_normal_round_at_its_own_engine_commit` (the check and a real import into a clean checkout of the engine commit plan the same files, each byte-equal to the round's), `a_settings_only_round_is_never_packed`, `a_package_that_changes_no_code_is_refused_by_every_check` (the test site's cube, rebuilt: verify, importable, submission and import all refuse it; nothing written), `importable_proves_the_package_matches_its_engine_commit` (a wrong engine, an unknown one, a clash and a clean merge on a later engine), the folded round's test (the check agrees with the import at and before its engine; an 11 Nov folded package listing no files passes both); tab: `node tools/studio/commons-tab-test/import-check.mjs`.

Tested (`cargo test -p evani-xtask commons`, 17 tests): the round trip (export, verify, import into a CRLF copy of the base, every file equal to the round's, adopting again changes nothing, no pictures in the project), a local change elsewhere in a file merged, a conflict that changes nothing, a check that turns unclean undoing the import, a changed patch, manifest or params refused, a stray file refused, unsafe code, a new dependency, a build script and a lock file refused, the author's own score refused, the path, line and Cargo.toml rules, the gate table, the content hash definition, the pictures, the in-place score, hand-made patches. And by hand on this repo: the clouds' round 5 exported from its column commit, adopted into a fresh worktree at its base with `--check` ("evani check: clean" before and after, every file byte-equal to the round's commit).

### The scene set-up (tab 1.5.84)

The owner, 2026-11-14: the server "has a different background and different camera angle. this information should come from the submission so the server knows how to setup the scene". A package may carry `commons.json` `staging.setup` (version 1, Evani.App's contract): the camera (`rig` orbit or player, yaw, pitch, distance or eye height and field of view, aim, lens), the backdrop (`kind`, studio greys), the light (sun direction and height) and the picture size the round's own view 0 was shot with. The server then shoots its view 0 the same way, inside the limits of the item's reference.

- **Trusted rounds need no set-up (2026-11-21).** The server no longer shoots anything (section 4), so a round's picture is the author's own studio shot and is packed without `staging.setup`: that is the normal case (docs/ASSET_STUDIO_GUIDE.md "The round's picture is your own studio shot"). The rest of this section describes the optional record for anyone who still shoots in the render app.
- **Shooting (optional, no round needs it).** `node tools/studio/scene-setup.mjs shoot --asset <key> --judged-as <framing> [--item <card.json>] --dist <commons-render build> --out <round folder> --name round<N>`. It writes `round<N>.png`, `round<N>-stats.json` and `round<N>-setup.json` (`evani-scene-setup-record/1`: the asset, the app, the picture's SHA-256, the parameters view 0 used and the set-up). The values come from the item card's `shot` (Evani.app's reference camera, studio, size and scene) when Evani.App gives it, else from the catalogue (`references.json` for objects, `ref_classes.json` for scenes). Exit 6: the set-up is outside what the website allows; 7: the build can't draw it; 8: the render app refused the asset (`refused by the render app: <reason>`, also `refused.json`). `from-setup --setup <commons.json | record>` shoots view 0 again from a package or a record; `plan` and `check` print and check a set-up without shooting.
- **Packing.** `--setup` hands the record to the export, which writes it as `staging.setup` and sets `staging.framing` to the kind the round was shot as (orbit: `object`, player: `scene`). It refuses, naming the field, everything the server would refuse: a record for another picture than the view-0 `--picture` (SHA-256), a record from another app than the render app, an invalid set-up (the server's `readSceneSetup`), a framing other than the website's `judged_as` (`--judged-as`, else the card's), a value outside the reference's allowance (`setupProblemForItem`), and a set-up the render app at the engine commit can't draw (the parameter words its kit has). The rules and their 96 cases are shared with Evani.App's code: `tools/studio/scene-setup-cases.json`.
- **No record.** A round with no record is packed without `staging.setup` (never with invented values); its own pictures travel as they are and the server renders nothing. Every new refusal applies only to packages that carry a set-up.
- **The tab** keeps the website's `shot` with the item read, gives each round job a `shoot` object (the command, the record path and the rule), adds `--setup`, `--judged-as` and `--item` to the packer's brief (step 1d writes the card file), and shows a plain "Scene set-up" line on the card for a set-up refusal and for a package shot the old way (`setup.js`). An Evani.App without `shot` on its item cards falls back to the catalogue.
- **Not covered by version 1:** two-view scene items (the set-up describes view 0 only).
- Tests: `node --test tools/studio/scene-setup.test.mjs`, `cargo test -p evani-xtask commons_setup`, `tools/studio/commons-tab-test/scene-setup.mjs`.

### Over the limit (tab 1.5.75)

The server refuses a round whose mesh at the High tier is over its kind's triangle budget (an object 100,000, a landscape 500,000, a sky, atmosphere or water surface 250,000) **for good**, and the package uses one of the day's three checks. Townhouses round 5 (249,356 triangles against 100,000; its generator test allowed 260,000), Canyons round 7 (367,652) and Shorelines round 10 (344,282) were refused that way. Now no round the server would refuse on a limit we can measure is packed or sent:

- **The packer refuses** (`cargo xtask commons export`, non-zero exit, nothing written) a round **over** the limit, and a round it can't count at all. With no `--stats` it counts by itself (next section: the same native count as `commons stats`, on the round's code); `--stats <stats.json>` (what `commons stats --asset <key> --out <file>` writes) is only a count made earlier. Over the limit: `commons export refused (server preflight): 249,356 triangles; the limit for an object is 100,000.` Exactly at the limit packs. `--triangle-budget <n> --budget-kind <kind>` are the item card's own numbers (below); without them the built-in table is used. The other limits it can measure (file size, package size, picture count) were already hard refusals.
- **The tab reads the round's stats** (`round<N>-stats.json` beside the round picture) and the limit from the website's item card (`triangle_budget`, `triangle_budget_kind`, `triangle_budget_tier` on the card; the tab keeps them with the item's listing), falling back to its built-in table (`preflight.js`, `COMMONS_BUDGETS`) when the card has none, or has one for another tier. The kind is the card's, never guessed from the category. A round whose count is over its limit: the send rule (`srFor`, so auto-send, the catch-up, the backlog, the re-score and re-pack routes and the hint) says no, the one send button and Share are off (and refuse a click that gets through), a queued send becomes a skip, and the column shows "Round N is over the server's limit: 249,356 triangles; the limit for an object is 100,000" in full.
- **The author gets it as its next task** (the review's feedback, the resume text and a new author's brief start with it), and the **reviewer's request** makes it a blocker that caps the round below the goal (the column does not stop at the goal on it: `catGoalMet`).
- **The pack brief** always passes `--stats` (the saved file, or a measuring step first when the round has none) and the card's budget and kind.
- **Checks** (`tools/studio/commons-tab-test/`): `over-limit.mjs` (the tab, with and without the card's fields, three kinds, under, exactly at and over, the notice at 700, 1280 and 2560 px), `triangle-budget-copies.mjs` (the tab's table and the packer's agree, and the server's when `EVANI_APP_PROTOCOL` names its `commons.ts`), Rust: `the_triangle_gate_refuses_over_and_missing_and_passes_at_the_limit`, `export_refuses_over_the_limit_and_no_stats_and_obeys_the_card` (a count that can't be made is refused). `node tools/procedural/triangle_ceilings.mjs [--branches]` lists every generator test ceiling above its item's budget (the authors own the fixes).

### Trusted rounds: the author's own picture, a native count, local packs (2026-11-21)

The owner (2026-11-21), on helpers building the render app for an "official shoot" before each round: "why are we doing this we run a trust system we do not need to check anything in the server ? only work submitted by approved Anthropic and OpenAI models are accepted". The server has rendered nothing for a certified version since 2026-11-17 (section 4: it holds the version with the maker's own pictures for the owner's approval), so nothing in our pipeline re-renders either:

- **The picture is the author's own.** `export` packs each `--picture` as the author sent it: a JPEG up to 2048 px a side and 2 MB byte for byte; a PNG (the server shows only JPEG pictures) as one JPEG of the author's own pixels (as before, at most 1024 px). Every `pictures[]` entry records `source_sha256` (the file the author sent) and `as_sent` (true: those exact bytes). The packer never re-shoots; a missing round picture is shot again in the round's own dev scene on the item's grey studio set, never the sky.
- **What the old render app could draw no longer refuses a round.** A module-drawn asset (grass, sky, water) whose module the render app at the engine commit can't draw is packed with a note in the report (commons_staging.rs `render_note`; Short grass, column 82, was blocked so). `staging` is still written.
- **The triangle count, natively:** `cargo xtask commons stats --asset <key> [--style WK24] [--root <checkout>] --out <round<N>-stats.json>` runs the library's example `commons_stats` (`cargo run -p evani-procedural-lib --example commons_stats --features <key> -- <key>`): the same `Registry::generate` the render app's field calls, at the asset's default values and the High tier, printing the render app's own `evani-field-stats` line (plus `"counted": "native"`). A module-drawn asset counts its CPU part and names its module in `hosts`, as the render app did. No render app, browser or GPU; the first run builds the library for a few minutes. Pebbles at m1-foundation: 38,872 triangles. The tab's long material key (`material-land-soil-soil-dark-loam`) is counted under the library feature's short one (`material-soil-dark-loam`) through the checkout's `catalog/materials/materials.json`, as `commons export` counts it (`stats_key`, 2026-11-24, E-12 fault C: before, it passed the long key to cargo, which has no such feature, so every material column's count failed; tested in `a_packs_asset_is_counted_under_the_counters_key`).
- **Export counts by itself (2026-11-22).** The tab's local packs gave no `--stats` and were refused every time ("no triangle count ... pass --stats from the render app": columns 76 Snow and 87 Turf, among others). Now `commons export` with no `--stats` runs that same counter on the round's code: in a checkout of the project already at the round's commit (clean), else in a detached worktree of it under `.evani/tmp/export-count` (removed afterwards; its build folder stays, so the next count builds only what changed). A folded round counts at the main-branch commit that holds it. The key is the pack's asset; a catalogue material's heap counts under `material-<name>` whichever pack key the tab used (`material-soil-dark-loam` and `material-land-soil-soil-dark-loam` are both `ground.soil.loam`), and the `voxel` style counts in WK08 (every other style as before). The limit is exactly as strict: over it is refused (`100,001 triangles; the limit for an object is 100,000`), exactly at it packs, the item card's `--triangle-budget`/`--budget-kind` still stand in for the table, and a count that can't be made is a refusal that says why (`The native count failed: ...`), never a pass. The report says `(counted natively: no --stats was given)`. A mix (`mix-turf`) is no registered asset or heap, so the counter can't count it: give its count with `--stats`. Tests: `export_without_stats_counts_and_packs_a_procedural_asset_and_still_refuses_over_the_limit`, `export_without_stats_counts_a_material_item_under_its_heap_key` (a counter of the test's own: no library build), `a_packs_asset_is_counted_under_the_counters_key`.
- **Local packs: `--local-only`.** A pack for this project's Load in Evani.dev skips only the certification check (every other check runs), writes commons.json `"local_only": true`, goes to `.evani/commons/local` unless `--out` says otherwise, and `commons submission` (the check Evani.App runs before every send) refuses it, so it is never sent.
- **Kept:** the trust checks (a trusted reviewer, an independent score, the certified prompt, the locked reference), the code and path rules, the triangle budget, the content hash and the importer's shape rule.
- Tests: `a_trusted_pack_carries_the_authors_own_picture_byte_for_byte`, `a_local_only_pack_needs_no_certification_and_can_never_be_sent`, `a_module_drawn_asset_the_render_app_cant_draw_is_only_noted`, and in `commons_stats.rs` the line reader, the command and `no_round_step_requires_the_render_app` (the guide's launch summaries and round steps name the render app only to say never).

### A composite's count names its blocks (2026-11-23)

A composite is an asset the tree gives blocks (`catalog/procedural/blocks.json`, `needs`: Flat terrain's Turf mix,
sky dome and distance fog). It is built from its blocks' current library versions and never draws a block's content
itself, so its round has to say which blocks it was built from (the clean rebuild's rule 6, DESIGN 7).

- `cargo xtask commons stats --asset <key> ... --out <stats.json>` counts a composite with its blocks compiled in:
  beside the asset's own feature it asks for `compose` and each linked block's feature (a library asset's key; a
  catalogue material's item key, `material:ground.soil.loam` = `material-soil-dark-loam`). A planned mix
  (`planned:turf`) is a grouping: its own blocks stand in its place.
- The library's counter then assembles the asset against that build (`evani_procedural_lib::linked::assemble`,
  `compose::assemble_in` with a `Build`: docs/PROCEDURAL.md "A scene that draws its own asset") and adds to its line
  the blocks it linked and each one it could not use, with the engine's own reason.
- The stats file gets `"linked": [{ "block": "sky-distance-fog", "key": "sky-distance-fog@photoreal", "version":
  "<hash12>" | null }, ...]` and `"left_out": [{ "block", "why" }]`. A version is the one the checkout's local index
  (`catalog/procedural/commons.json`: `local`, then the importer's older `adopted`) records for that block in the
  round's style (`--for-style <style id>`; left out, `voxel` for `--style WK08`, else `photoreal`); `null` when it
  records none, never another style's. A block left out is never listed as linked.
- **A missing block is reported, never faked.** A block the library has no feature for is not asked for, the engine
  reports it ("not compiled into this build, so it isn't drawn"), and it lands in `left_out`. Evani.App's build proof
  fails when `linked` differs from the round's `built_from` or `left_out` is not empty.
- A leaf's stats are as they always were (no `linked`, no `left_out`), and so is the count of an engine from before
  composing (no `compose` feature, or a counter that reports no blocks).

Tests: `composite_round_lists_every_block_version` and `a_missing_block_is_reported_not_faked` (`commons_stats.rs`);
`flat_terrain_assembles_from_its_three_blocks` and `a_missing_block_is_reported_never_faked` (the library's
`compose_tests`).

### Style references (2026-11-22)

The owner (Chris, 2026-11-22): "In order to stay true to Evani.app/styles we need to make sure that the reverence style image is referenced when making images so that we continue to stay true to the original style and do not drift."

Every Evani.commons item is made in a style (`asset@style`), and each style WK01..WK24 has one official **style reference**: its preview on <https://evani.app/styles#WK01> .. `#WK24`, kept byte for byte in `catalog/styles/refs/<id>.webp` with its SHA-256 in the style's `style_ref` (`kits/evani-kit-material-view/data/styles.json`); `cargo xtask check` errors when one is missing or its hash is off. The full rules are docs/ASSET_STUDIO_GUIDE.md "Style reference"; for Commons:

- **Making pictures.** A picture generated in a style (the item's reference, a reference sheet, a concept, a TMS sheet) is made with the style reference as an **image input** (`generate_image` `reference_images`, Google AI Mode `template`, Evani Cloud `reference_images`), not with the style's name alone. The item's reference still decides the subject; the style reference decides the look.
- **Rounds and reviews.** Authors keep every round's look within the style reference. Reviewers give a separate style-fidelity score (0-20, `Style fidelity <style>: <n>/20` in `summary`) and flag drift (`Style drift (<style>): ...` in `wrong`); it does not change the five category scores.
- **The gallery.** A preview redo uses the current preview as its image reference (`tools/style-previews/README.md`); after the gallery import, `node tools/style-previews/refs.mjs --write --from <web folder>` brings the catalogue copies and hashes into step in the same commit, so the catalogue and evani.app/styles always hold the same bytes.

## 4. Trusted models, the share hint and the owner's approval

**Trusted models replace the server's scoring** (2026-11-17; the owner: "remove the server authentication ... have the app authenticate through trusted helpers, with the AI worker ... Anthropic, OpenAI, they are trusted providers. As long as we're using the frontier models, then we trust the result, and we must use the reference images", "everything from the application gets uploaded towards the website ... as a user upload and it still goes via myself, for approval", and "only people with the trusted models can work on the certified [items]. However, they can still do their own versions with their own button"). DECISIONS.md "Trusted models replace server scoring".

- **The one list** is `tools/evani-commons-tab/trusted-models.js` (edit only its JSON object): Anthropic and OpenAI frontier models only, today Claude Opus 5.5 or newer, Claude Fable 5.1 or newer, OpenAI Sol 6.1 or newer and any OpenAI Astra. The tab (`certify.js`, `autosend.js` `trustOf`), `cargo xtask commons export` (`tools/xtask/src/commons_trust.rs`, read from the workspace when it runs) and the tests read this one file; docs/ASSET_STUDIO_GUIDE.md 2.4 describes how a name is read.
- **Certified** means (tab 1.5.89; the owner, 2026-11-17: "It doesn't matter who builds the model. It's that at least those models are reviewed by these ones that we identify"): the model that **reviewed** the round (the reviewer helper) is on the list, as the tab recorded the helper it started (`round.reviewerRec`: the helper type Evani.App started it on and that type's model; never a name a helper or a page typed), **whoever authored it** (the author's model, `round.authorRec`, is recorded and sent, never required), the score is independent, and the round was scored against the item's **certified reference prompt** (Evani.app's, by id, version and hash; `round.promptRec` records the version the review used) and its **locked reference image** (Evani.app's lock; an item with no lock is not certifiable). A round reviewed before tab 1.5.88 that names its reviewer helper (`reviewerId`) uses the reviewer model it recorded then, marked `reviewer_model_source: "reviewer-thread"`, so Evani.App confirms it from that helper's own session. (Tab 1.5.88 needed the author on the list too and certified an unlocked item against its own reference; both changed in 1.5.89, and the same-model hold of 1.5.72 is gone.)
- **Only a certified round** is ever a candidate (`trustedBest`), passes the send rule, is packed (`commons export` refuses a reviewer model off the list, a round without `--prompt-id`/`--prompt-version`/`--prompt-sha256`, `--reference-prompt`, `--reference` or `--locked-sha256`: "an own version, not certified"; any `--author-model` passes) or is sent (the tab checks again before the packer starts and before the hand-over, the owner's own click included). It goes to Evani.app as a **user upload that waits for the owner's approval on the website**; the send carries its certification (`trust`, below).
- **Certified reference prompts** (tab 1.5.89; the owner: "all blocks must contain the reference prompts that we have identified and the certified prompts cannot be changed by others. They can only be updated by us here. In other words by me"). Every block (item) carries its certified prompt from Evani.app's item card (`prompt`, `prompt_id`, `prompt_version`, `prompt_sha256`; `certprompt.js`, `promptlock.js`) and its locked reference image. A block loaded or created without them is flagged on its column and in `custom_tab_read commons` (`block_flag`, `prompt_certified: false`) and its rounds stay own versions. The certified words are what every job, brief and reference picture uses, read-only: the tree's Edit reference prompt… on a certified item, the agents' `prompt_propose`, `set_reference`/`new_reference` prompts, rounds, imports and packages never change them (the first two store a **proposal** for the owner, `custom_tab_read prompt_proposals`; a package naming another prompt is not taken). Only the owner changes one: his own click on **Update certified prompt (owner)** (or **Certify this prompt (owner)**) in that editor, shown only when Evani.App says the signed-in account is his, through Evani.App's owner-only `commons.updatePrompt`, which bumps the version by one; a round reviewed against an older version is then no longer certified. The website side of all this: docs/EVANI_COMMONS_SUBMIT.md.
- **Local progress is not sending**: the Tree, building blocks, tree runs and Load in Evani.dev count a block done from its best round reviewed by a trusted model with an independent score (trustsend.js `trLocalBest`), with or without Evani.app's certified prompt and locked picture; only sending needs those.
- **Anything else is an own version**: it stays in the project and the column says why ("Own version (not certified): ..."). Nothing is sent for it, automatically or by a click. When the cause is Evani.app itself (it isn't answering, or doesn't list the item, so its certified prompt can't be read), auto-send and the catch-up give that plain reason instead. A catch-up re-run after a fix (`commons_catchup` with `reset_after_fix`) reads the board's items afresh before it picks each item's best certified round. The certified prompt comes only with the full item read, so a column with scored rounds whose item was never read in full gets one full read (instead of the quick read on open), and a queued send whose item wasn't read yet is read before it is certified.
- **The owner's approval on the website is the final gate for every upload.** No tab or xtask code approves, publishes or asks for either; a send always says `approval: "owner"`. The server no longer re-renders, re-scores or signs a version: there is no server score, signed review, key, challenge or trust tier on our side any more (the signed-review helper `tools/studio/review-record.mjs` is deleted; `commons verify` still refuses a package holding a `review_attestation` or a private key, since nothing in a package is signed).

**What every send carries** (beside the fields in section 5; tab 1.5.89): `trust: { v: 2, certified: true, rule: "reviewer-trusted", policy: "trusted-models/1", reviewer_model, reviewer_provider, reviewer_model_source: "tab" | "reviewer-thread", reviewer_thread, author_model, author_provider, author_trusted, author_thread, prompt_id, prompt_version, prompt_sha256, reference_sha256, reference_locked: true, approval: "owner", round }`, with `author_thread` and `reviewer_thread` (`review_agent`) naming the helpers so Evani.App can confirm the reviewer's model from its own session. The package adds `reference.prompt_id`, `prompt_version`, `prompt_sha256`, `reference.locked` and `score.reviewer_thread` / `author_thread` (additive; `staging.setup` v1, `card.shot`, `score.reviewer_model` and `score.author_model` as before). **`cargo xtask commons submission <folder> [--write] [--json]`** verifies a package and prints its pending-approval record (`evani-commons-submission/1` with that trust block) or refuses with the reason; it is the check Evani.App's MCP tool `evani_commons_submit { folder }` runs before it uploads. The full contract for Evani.App and the website (item card fields, the owner-only prompt update, the submit tool, what to check, approval): **docs/EVANI_COMMONS_SUBMIT.md**.

**Hint (the tab only; the engine answers none since 2026-11-23, "One answer" above):** likely to pass when the version's independent score is **higher** than the published version's score for that asset and style. Equal or lower never replaces. The author's own score never counts. The tab says "likely to pass: 4.0 beats the published 3.5 (you approve it on the website)". With none published the tab's hint uses a floor (3.0 unless the site says otherwise; its send rule has none); the engine holds no floor: the one bar is Evani.app's (a trusted review that beats the version the round started from).

**The render app** (`examples/proc-field/apps/commons-render`, dev only, never a game): the proof kit's plain field with the one library asset its build lists, in the engine's realism studio (the Material library's look: soft shadows, AO, image lighting, the studio sky, every recipe a library asset paints with; an object on a grey studio sweep instead of the sky, `staging` below) and the dev hooks. The server builds it from the engine at the version's commit with the patch's engine paths (it drops `examples/proc-field/**`, so a package can't move its own cameras):

```text
cd examples/proc-field/apps/commons-render
trunk build --release --no-default-features --features evani-procedural-lib/<asset key> --public-url ./ --dist <dist>
node tools/studio/asset-shoot.mjs --dist <dist> --out <folder> --shots-file <views.json> --stats <stats.json>
```

**The maker shot the same views** (2026-11-11 to 2026-11-21, while the server re-rendered each version; no longer a step of any round: the round's picture is the author's own studio shot, docs/ASSET_STUDIO_GUIDE.md; Pebbles round 3 scored 76/100 on its dev scene's picture, and the server rendered the same code at 3.0): an object round's scored picture is this app's view0, shot on the maker's PC with `tools/studio/server-views.mjs` (`build`: the command above; `shoot`: the server's six object views from Evani.App's `drawPlan` at 1536x1024, plus a labelled sheet and the mesh stats; docs/ASSET_STUDIO_GUIDE.md 1.3 step 5b). `tools/studio/server-views.test.mjs` pins the plan to the server's (view0: the asset's reference camera, `camera` in `catalog/procedural/references.json`, else yaw 0, pitch 20, the framing distance, sun 135/40; the hidden views' ranges round it); a change to `drawPlan` on Evani.App's side must change both. The package format is unchanged (`render.app` stays `examples/proc-field/apps/proc-field`, as the server requires).

Its params (the kit's `commons` feature, `src/commons.rs`; only this app turns it on, so the proof game and every Asset Studio scene are unchanged), all off or neutral by default:

| Param | Default | What it does |
|---|---|---|
| `kit.proc_field.cam_free` | 0 | 1: the camera orbits the asset, framed on its bounds (the asset fills about the middle of the frame at `cam_dist_scale` 1); 2: the player camera; 3: the overview orbit (both below); 0: the field's fixed camera |
| `kit.proc_field.cam_yaw_deg` | 0 | free camera: the angle round the asset from +z towards +x (180: from behind); the player stands on that side |
| `kit.proc_field.cam_pitch_deg` | 23.81 | orbit: the angle above the asset's centre (the fixed camera's own; -89 to 89); player camera: the look up (+) or down (-) from level, **so set 0 for a level view** |
| `kit.proc_field.cam_dist_scale` | 1 | free camera: the distance as a share of the framing one (0.6: close) |
| `kit.proc_field.sun_free` | 0 | 1: the sun from `sun_yaw_deg` / `sun_pitch_deg`; back to 0 restores the studio's sun |
| `kit.proc_field.sun_yaw_deg`, `sun_pitch_deg` | 135, 35 | the sun's azimuth (from +z towards +x) and elevation; with `sun_free` 1 both are used for every asset, a sky recipe's too. With `sun_free` 0 a sky recipe with a sun of its own (the sun and moon discs: 1.9 degrees) stands it at `sun_yaw_deg` |
| `kit.proc_field.subject_off` | 0 | 1: the field without its asset, same camera (the asset mask is the difference). For a module-drawn asset (the sky dome, the sun and moon discs) the asset is everything its module adds, so its module is left out as if it weren't installed: no dome and no discs, the sky recipe's grade, light, ambient and haze put back to the studio's, and its dusk land and tree line gone (2026-11-14: hiding only placed meshes left the whole sky in both pictures and the server refused every sky round). `node tools/studio/asset-pair-check.mjs shoot` takes both pictures as the server does and fails under its 1% floor |
| `kit.proc_field.stats` | 0 | 1: one console line `evani-field-stats {"triangles", "vertices", "assets", "bbox_min", "bbox_max"}`; `asset-shoot.mjs --stats <file>` sets it and writes the JSON. A module-drawn asset (one an engine module draws: the sky dome, the sun and moon discs) places no mesh: its line has zero counts and adds `"hosts": ["sky"]`, the modules the app installed for it (evani-procedural-lib `hosts.rs`; `cargo xtask commons export` refuses a module-drawn asset whose module the render app at the round's engine commit can't draw: `RENDERABLE_HOSTS`, today only `sky`). A build with a module-drawn asset the app can't draw adds `"refused": "<plain reason>"`, logs the reason on the overlay and writes `evani-field-refused {"reason"}` to the console |
| `kit.proc_field.cam_stand` | 0 | player camera: where the player stands, a share of the asset's **horizontal** bounds radius from its centre (0 the centre, 1 the edge, over 1 outside), on the side `cam_yaw_deg` faces from |
| `kit.proc_field.cam_eye_m` | 1.7 | player camera: eye height above the ground under the player (the asset's highest upward-facing surface there, else the floor) |
| `kit.proc_field.cam_fov_deg` | 60 | player and overview cameras: the **horizontal** field of view (the vertical one follows the picture's shape) |
| `kit.proc_field.view_preset` | 0 | two-view landform panels: 1 the aerial overview, 2 the player inside (below); it sets every other camera param but `cam_yaw_deg`, which turns both round |
| `kit.proc_field.test_scene` | 0 | 1 wind-field, 2 current-channel, 3 pose-set, 4 expression-set (below); 0 the plain field |
| `kit.proc_field.time_free`, `time_s` | 0, 0 | 1: the test scene stands at `time_s` seconds (deterministic frames); 0: it runs with the sim clock |
| `kit.proc_field.pose` | 0 | pose-set and expression-set: the frame's pose 0..3 |
| `kit.proc_field.measure` | 0 | 1: the test scene's probes write one console line `evani-field-measure {"<spec id>": number or null, ...}`; `asset-shoot.mjs --measure <file>` sets it and writes the JSON |
| `kit.proc_field.staging` | 0 | the backdrop: 0 auto, the **grey studio sweep** (a seamless neutral grey floor and backdrop, a soft even white key, the floor fading into the backdrop behind the asset) for an object's views (`cam_free` 1 with no `view_preset` and no `test_scene`, which is how the server shoots class `object`), else the studio sky over the field (scenes, landforms, behaviours); 1 always the sweep; 2 always the sky (the staging before 2026-11-11). The server needs to set nothing for objects |
| `kit.proc_field.cam_lens_deg` | 50 | orbit camera (`cam_free` 1): the **vertical** field of view, 10 to 90; the framing distance follows it, so the asset fills the frame the same at any lens (a longer lens flattens the perspective like a studio photo; the Pebbles reference is about 20) |
| `kit.proc_field.sweep_floor` | 0.257, 0.265, 0.283 | the grey studio sweep's floor colour when the object has no studio (`studio_floor` 0); the backdrop is then `render.clear_color` (0.317, 0.314, 0.314) |
| `kit.proc_field.cam_aim_y` | 0 | orbit camera: where it aims, above (+) or below (-) the asset's centre, in bounds radii (-1 to 1); a reference camera's `cam_aim_y` |
| `kit.proc_field.studio_backdrop` | 0 | grey studio sweep: the backdrop's grey **as the picture shows it** (8-bit sRGB luminance, an object's `studio.backdrop_grey`); 0 the sweep's own |
| `kit.proc_field.studio_floor` | 0 | grey studio sweep: the lit floor's grey in front of the asset as the picture shows it (8-bit, `studio.floor_grey`), whatever the sun's height (the floor's colour is divided by its light gain, `0.47 sin(sun) + 0.975`, measured on renders); 0 `sweep_floor` |
| `kit.proc_field.studio_warmth` | 0 | grey studio sweep: the backdrop's and floor's red minus blue (8-bit, `studio.warmth`), -40 to 40 |
| `kit.proc_field.stage_set` | 0 | a submitted scene set-up's open-air staging (Evani.App `staging.setup` `backdrop.kind`): **1** `isolated`, the air effects' neutral staging: flat featureless grey ground to the horizon (centred under the camera) and plain grey blocks and pillars near, middle and far ahead of the camera, laid out as `fogstage`'s for this build's air effect (else the distance fog's), under its sky colour and haze; **2** `skyfield`, the sky as it is over a thin, flat, featureless dark ground strip to the horizon (a sky recipe with its own land, the sun and moon discs', keeps that land and tree line: the same picture as 0); **0** neither. Wins over `staging`; a test scene keeps its own; the camera and the passed sun are untouched. `sky` is no stage_set (staging auto or 2) and `sweep` is staging auto or 1 |
| `kit.proc_field.exposure` | 1 | a set-up's `light.exposure`: a multiplier (0.25 to 4) on the exposure the look, the staging or the sky recipe set (`render.exposure`); 1 writes nothing |
| `kit.proc_field.style` | 0 | the art style the build's CPU assets are generated in: 0 Cinematic Realism (WK24, as before), k the style `WKk` (10: Cinematic Pixel, the fine-block courtyard scenes' native style, docs/PROCEDURAL.md "Fine blocks"); an asset that does not build that style natively falls back to Realism (2026-11-25) |
| `kit.proc_field.anim_hold`, `anim_time_s` | 1, 24 | 1: effects that drift with time (the sky dome's clouds, the distance fog's wisps) stand still at `anim_time_s` seconds, so the same set-up always gives the same picture, however long the page ran before the shot; a test scene with `time_free` 1 holds them at its `time_s`; 0: they drift with the clock. Nobody needs to set them |

**The same set-up, the same picture** (2026-11-14). A picture from the render app is a pure function of the params it was given: shot twice, it is identical to the last pixel value. Before the held clock the sky dome's clouds and the distance fog's wisps drifted on with the real time the page had run, so two shots of one view differed (the dome by up to 53 of 255 on 3.3% of the pixels, the fog by up to 4 on 41%) and the maker's and the server's pictures could never match. `node tools/studio/asset-pair-check.mjs repeat --dist <dist> --out <folder> --asset <feature>` (or `--shots-file`) shoots the same views again on fresh pages and fails on any difference; `measure-repeat` compares two folders already shot.

**The submitted scene set-up** (2026-11-14, the owner: "this information should come from the submission so the server knows how to setup the scene"; Evani.App docs/evani-commons.md 2.4). The server sets each view up from a package's `staging.setup`: `cam_free` 1 or 2, `cam_yaw_deg`, `cam_pitch_deg`, `cam_dist_scale`, `cam_aim_y`, `cam_lens_deg` (orbit), `cam_fov_deg`, `cam_stand`, `cam_eye_m` (player), `studio_*`, `staging`, `stage_set`, `exposure`, and `sun_free` 1 with `sun_yaw_deg` / `sun_pitch_deg`; the render app honours every one in every view for every recipe, sky recipes included, so the light view (the sun moved) really changes the light. It finds `stage_set` and `exposure` by the words `kit.proc_field.stage_set` and `kit.proc_field.exposure` in the built app; the packer finds them in the kit's `src/*.rs` at the engine commit: keep both literal.

**Per-object studio** (2026-11-11, the owner: "exactly the scene should be exactly the same"). References differ: the cube's backdrop is a warm 171, the oak's a neutral 154, Pebbles' 134, and their key light comes from other sides. An object's entry in `catalog/procedural/references.json` (and its `realism` in library.json; tools/procedural/gen_library.py carries both) holds, beside its `camera`, an optional **`studio`**: `{"backdrop_grey": 40..230, "floor_grey": 40..230, "warmth": -40..40}` (both greys required, warmth 0 when left out), measured on its reference picture with `python tools/studio/studio-measure.py ref <picture>`. The key light's direction is the camera's `sun_yaw_deg` / `sun_pitch_deg`; two camera keys joined: `cam_aim_y` (-1 to 1) and `cam_lens_deg` (10 to 90). `cargo xtask check` refuses a studio or camera key out of range (tools/evani-guide/src/reference_cameras.rs). `server-views.mjs` puts a studio on every view as `kit.proc_field.studio_backdrop`, `studio_floor` and `studio_warmth`, and a camera's aim and lens as `cam_aim_y` and `cam_lens_deg` (only when it sets them, so an asset without them shoots exactly as before), and shoots each object at 1536 wide **in its reference's shape** (the cube's reference is 16:9: 1536x864). The server must do the same: pass these params on every view of an object job and use the reference's shape as the item's size. Every studio-object reference with a picture has its studio (18): geometry-cube-cuboid, -bevelled-box, -uv-sphere, -icosphere, -cylinder, -cone, terrain-flat-terrain, terrain-canyons, trees-oak-trees, rocks-pebbles, -medium-rocks, -jagged-rock-formations, -rounded-river-rocks, -rock-piles, water-shorelines, buildings-office-buildings, buildings-townhouses, humans-full-npc-body-variations (sky-volumetric-looking-clouds has a grey still too, but it is a sky judged on its own staged scene, not an object). Cameras are tuned for Pebbles, the cube and the oak; the other objects take the default camera with their own studio until theirs are measured.

`python tools/studio/studio-measure.py compare <reference> <view0.png> <out>` checks a render against its reference with the owner's tolerances: backdrop and floor grey ±4, cast ≤3 apart, key-side difference (the subject's left half minus its right) ±4, the subject's fill and centre ±2% of the frame (the subject is everything far from its row's backdrop, so its contact shadow counts in both). Results, 2026-11-11 (`.evani/shots/object-staging-exact/`): Pebbles and the cube within every tolerance; the oak within all but its width and horizontal centre, because its reference shows three oaks and the asset is one tree (changing the asset is outside this work).

**Seamless sweep in every build.** The floor fades into the backdrop through the look's studio haze, a shader body (`look.stylizedpbr.haze_*`): a change rebuilds the look's pipelines in the background, tens of seconds on the material recipes' shader. Shots taken before the rebuild landed had no fade at all (the cube's views, 2026-11-11: a hard floor line); the Pebbles build happened to finish in time. Now: `window.__engine.pipelinesBusy()` (dev hooks) says while shaders or pipelines are building, and `asset-shoot.mjs` waits for it before every shot (`--busy-timeout-s`, default 180); a newer slot body supersedes a rebuild of the same slot still in flight (evani-render pipelines.rs; before, an older rebuild finishing last could put the stale body back); and the haze rises evenly **down the picture** (`look.stylizedpbr.haze_curve` 1, by inverse distance), so the floor brightens smoothly from the horizon to the asset like a real sweep instead of in a band under the horizon. **The server's shooter must wait the same way** (`pipelinesBusy()` false for about 20 frames before each capture), or use this `asset-shoot.mjs`.

All the new params are off or neutral by default: with them at their defaults a render is the one it was (the fixed camera and the orbit are unchanged; `cam_free` and `cam_pitch_deg` only gained range).

**Cameras by reference kind** (catalog/procedural/ref_classes.json `viewpoints`):

- *Object* (a): the orbit, `cam_free` 1, as before.
- *Scene* (b): the player camera, `cam_free` 2: the eye `cam_eye_m` (1.7 m) above the ground at `cam_stand` (a share of the asset's horizontal bounds radius from its centre) on the side `cam_yaw_deg` faces from, looking level towards the centre's direction (at the centre itself: the same heading), pitched by `cam_pitch_deg` (**set it to 0**: its default is the orbit's 23.81), `cam_fov_deg` (60) across. "The ground" is the asset's own highest upward-facing surface under that point (a canyon's floor inside it, a plateau's top on it), else the floor at 0. Standing at 0 on a tree puts the eye on its crown: give an object a `cam_stand` over 1.
- *Two views* (a large landform with layout `two-panel`: one 1536x1024 picture, left the aerial overview, right the player inside): shoot each panel at **768x1024** and join them with `node tools/studio/shot-sheet.mjs --bare --cols 2 --width 1536 --out <picture> <aerial.png> <inside.png>` (a 4 px dark line between them). `view_preset` 1 (left): the overview orbit (`cam_free` 3) 45 degrees down, 60 degrees across, 30 degrees off the landform's long axis (the longer side of its bounds: +x when x is longer, else +z), framed so its bounds sphere fits the narrower view with a 10% margin (about 2.2 radii away). `view_preset` 2 (right): the player camera 0.3 of the horizontal radius from the centre on the long axis, eye 1.7 m above the ground there, level, 60 degrees across, facing along the axis towards the far end. `cam_yaw_deg` turns both round together (a hidden angle). The same by hand: overview `cam_free` 3, `cam_pitch_deg` 45, `cam_fov_deg` 60, `cam_yaw_deg` long + 30; inside `cam_free` 2, `cam_stand` 0.3, `cam_pitch_deg` 0, `cam_yaw_deg` long.

```json
[{"view":0,"file":"aerial.png","params":{"kit.proc_field.view_preset":1}},
 {"view":1,"file":"inside.png","params":{"kit.proc_field.view_preset":2}}]
```

(`asset-shoot.mjs --size 768x1024 --shots-file <that file>`, then `shot-sheet.mjs` as above.)

**Test scenes and measures** (a *behaviour* asset, class c: `test_scenes` and each asset's `spec` in ref_classes.json; the kit's `src/scenes.rs`). `test_scene` stages the standard scene round the asset, with its own fixed camera at `cam_free` 0 (the free cameras frame the scene's extent in scenes 1 and 2). The proxies have fixed physics of their own and move only by what the asset gives; the probes measure the proxies' positions (or the generated mesh's vertices), never a value the asset reports about itself. Everything is a pure function of the sim step (1/60 s), so the same `time_s` always draws the same frame: shoot the four behaviour frames with `time_free` 1 and `time_s` t0, t0 + 0.5, t0 + 1.0, t0 + 1.5.

| `test_scene` | Staged | Driven by | Measured (spec ids) |
|---|---|---|---|
| 1 wind-field | a 20 m meadow of knee-high grass (48 x 48 tufts, sway 1.2 Hz), two young 5 m broadleaf trees (crowns 0.35 Hz), a 1 x 0.6 m flag on a 3 m pole; its camera at the meadow's +z edge, eye height | the asset's wind field; the asset's own mesh is not drawn | all 11, from the tips of 36 probe blades on a 3 m grid, both crowns and the flag's free edge over 65 s of sim (the first 5 s settle). Gusts: each blade's 0.5 s sway over 1.35 x its own median (timing, variance and peak pooled over the blades); the front's speed from the lag that best lines up the sway of blades 6 to 15 m apart along the wind; sway frequency about the blade's 1 s moving mean (the gust's swell taken out) |
| 2 current-channel | a 4 m wide stream along +x between grassy banks, one rock (radius 0.35 m) at x = 3.5, 19 floating leaves (each re-released every 14 s); its camera on the bank | the asset's surface flow; the asset's own mesh is not drawn | all 4, from marker paths: mid-channel and 0.5 m from the banks over 5 s, seven paths across the channel for the direction, 30 markers in the rock's lee (a full turn of the heading is the eddy's period) |
| 3 pose-set | the asset itself, front three-quarter | its `pose` param when it has one, else poses 0..3 set `arms` 10, 25, 35, 180 and `knees` 0, 30, 110, 0 (clamped to the asset's ranges) | `volume_kept` (the mesh's volume at each pose over rest, the lowest); `elbow_range_deg`, `knee_range_deg`, `intersection_cm` and `foot_slide_cm` are `null`: they need the rig's joints, which a mesh doesn't name |
| 4 expression-set | the asset itself, front view | its `pose` param, else `smile`, `open` + `brows`, `blink` (neutral, smile, surprise, blink) | `symmetry_err` (each expression's vertex offsets from neutral against their mirror partner's, over the face's width, the worst); `blink_gap_mm`, `lip_seal_mm` and `teeth_clip_mm` are `null` (no named lids, lips or teeth) |

A value the probes can't measure for an asset (no gusts at all, fewer than three gust intervals for the variance, no full eddy turn in 30 s) is `null`, never invented: count it as a failed check. The pose params a scene overrode are put back when `test_scene` returns to 0.

**Behaviour fields** (evani-procedural feature `behaviour`, off in every game; evani-procedural-lib's `behaviour` registers the library's own; only this app turns them on): an asset adds `Registry::behaviours_mut().add_wind(feature, fn(&Values, seed, p, t) -> [x, y, z] m/s)` or `add_flow(feature, fn(&Values, seed, &Channel, p, t) -> [x, z] m/s)`. Today `sky-wind-gust-effects` (a 3 m/s breeze along +x, gust fronts at 6 m/s every 2.5 to 11.5 s, mostly short gaps with a few long lulls) and `water-water-currents` (1 m/s mid-channel, slower at the banks, an eddy in a rock's lee) have one; both pass their whole spec in the kit's test `the_library_wind_and_current_pass_their_spec`. An asset without a field leaves its scene still (sway 0, the rest `null`).

```text
node tools/studio/asset-shoot.mjs --dist <dist> --out <folder> --size 1536x1024 \
  --params '{"kit.proc_field.test_scene":1,"kit.proc_field.time_free":1}' --measure <measure.json> \
  --shots-file <frames.json>   # [{"view":0,"file":"f0.png","params":{"kit.proc_field.time_s":10}}, ... 10.5, 11, 11.5]
```

A GPU-drawn asset (a cloud volume, a water surface) reports and frames its CPU part only. The floor is a neutral grey (the look's stone), not the proof game's. The wait before a shot: see "Ready to shoot" below (a build before it: `--warm-ms 40000`, not 12000).

### Ready to shoot (2026-11-15)

A heavy page is still compiling its material shaders, one at a time, well after 12 s (a geometry page drew stand-ins for 36 s after its params on a busy PC), so a fixed warm-up can photograph it half drawn. The render app now says when its picture is final, in its dev hooks beside `pipelinesBusy()` (which keeps its meaning):

- `window.__engine.readyToShoot()`: true only after 30 drawn frames in a row with nothing pending: no shader compile or pipeline build queued or running, no slot rebuild waiting, no stand-in material drawn, no model file loading, no param sent and not yet applied, no param value changed, and nothing the app says it is still doing (the kit: the asset not placed yet). Anything new starts the count again, so it never says ready and then changes the picture unless something new was asked of it (evani-render `shot_ready.rs`, its tests).
- `window.__engine.readyState()`: `{ready, settled, need, frame, waiting: [why not yet], notes: {staging, backdrop, haze}}`. `notes.staging` is the staging the kit stages: `sweep` (the grey studio sweep), `sky` (the studio sky), `isolated` (`stage_set` 1) or `skyfield` (`stage_set` 2); `backdrop` is `render.clear_color` (linear r,g,b) and `haze` the look's haze near,far. `stale` lists the pipelines that landed built from older shader-slot bodies than those in force and are being built again, `stale_landed` counts such landings (both for diagnosis; `ready` already waits for those rebuilds, as builds).
- It exists from m1-foundation d308c38f (the join of the staging-lost branch); the word `readyToShoot` in the built module says a build has it.
- One set-up, two final pictures (fixed by the join of the stale-pipeline branch): a look writes its slot bodies the moment a param changes (the studio haze is the film look's `fog` body), and a pipeline whose build was already past its last re-splice landed with the older body and stayed drawn for good, every flag idle. evani-render now checks every build as it lands against the bodies in force and builds it again when they changed (`splice::rebuild_for`, `Pipelines::rebuild_if_stale`); the rebuild counts as a build, so `readyToShoot` waits for it. Separately, adaptive quality switched off (the kit does when it stages the studio) now gives the tier's own quality back; before, a cut made while it was on (an effect paused, a lower render scale) stayed for good. `readyState().notes.quality` shows the render scale and any paused effects, and a change of either restarts the ready count. Not explained yet: a rarer, smaller second picture (about 1 run in 10 on the geometry and terrain-2 pages: the floor 1 to 2 levels apart, a few shadow-edge pixels) with full quality, nothing paused and no stale pipeline.

The shooters wait on it. `asset-shoot.mjs` sends each shot's params in one call (they land in the same frame), then waits a frame at a time for `readyToShoot()`, up to `--ready-timeout-s` (default 300; the page's start-up gets the same ceiling), takes the picture, and keeps it only if the engine was still ready with no frame between that restarted the count. Past the ceiling it takes no picture: `asset-shoot: <file>: not ready to shoot after N s (still: <what it waited for>)` on stderr and exit 6. Each shot's `readyState()`, its params and the seconds it took go to `shot-state.json` in `--out`. `--warm-ms` stays a minimum wait for any build; a build without the signal is shot the old way (settle, then the `pipelinesBusy` wait), so give it `--warm-ms 40000`. `scene-setup.mjs` and `asset-pair-check.mjs` choose the wait themselves from the build (2000 with the signal, else 40000); `scene-setup.mjs` exits 9 when the page was never ready.

**The tier of a picture (2026-11-23).** `asset-shoot.mjs --tier <id>` (default `high`) makes the engine start at that tier and records the tier it was really drawn at. The engine keeps a game's tier under `evani:<game>:render.tier` in the page's storage; the script used to write `evani:render.tier`, which nothing reads, so the engine ran its warm-up and picked a tier of its own (Medium on the studio PC) and no file said so. Now `tools/studio/shoot-tier.mjs` (used by `asset-shoot.mjs` and `tools/procedural/parity.mjs`) answers the engine's read of its own entry, whatever the game is called, with the tier asked for; a tier the engine saves itself later is kept and answered from then on. The page says the tier of every frame in the ready report, `readyState().notes.tier` (the proof game's kit writes the note for each of its scenes, system `proc_field.tier_note`; another game adds it with one `ShotHold::note("tier", ...)`). Each shot's entry in `shot-state.json`, and the `--stats` file, carry `tier` (what the engine said) and `tier_asked`. A picture or a count at another tier than asked is not taken: `asset-shoot: <file>: drawn at the <x> tier, not the <y> tier it was asked for; no picture taken`, exit 9. A build that says no tier is shot as before, with `tier: null` and one line on stderr: unknown is never written as the tier asked for. `cargo xtask commons stats` writes `"tier": "high"` into its stats file: the native count is at mesh density 1, the High tier's. Tested: `tools/studio/shoot-tier.test.mjs` (run by the xtask test `a_round_picture_records_the_real_tier`), the kit's `the_ready_report_names_the_tier_drawn`, xtask's `the_count_says_its_tier`.

The staging check (`asset-pair-check.mjs staging --dir <folder>`, and inside every `repeat` run) asks of each picture: was the engine ready at the shot (`shot-state.json`), is the staging it drew the one the shot's params ask for (the kit's own rule, `wantedStaging`), are the top corners never the engine's bare background (3, 13, 26), and for the grey sweep at exposure 1 within 12 of its backdrop grey (`studio_backdrop`, else 136) with its haze on. Pictures wrong the same way in every run pass the repeat comparison; they fail this.

Why (the "staging lost" fault, 2026-11-14): about one heavy page in three came out with the engine's near-black clear colour and no haze instead of the staging asked for. The grey sweep's take-down reset its params to the engine's registered defaults, not to the studio the look had staged (the film look sets its sky with `post_param`, a value, never the default); and the shooter sent each param in its own call, so a sky view's camera landed a frame before its staging and put the sweep up for that frame. The kit now keeps the studio's values when it first stages it and every take-down puts those back (`commons.rs` `STUDIO_BASE`, `put_back`; kit test `the_looks_sky_comes_back_after_the_sweep_is_taken_down`), and a view's params land in one frame.

### First view, item by item (2026-11-15)

The server builds one asset per page; a test page built with many assets places them in a row and its cameras frame the whole row, so its pictures say nothing about any one item. `asset-pair-check.mjs first-view --dist <build> --out <folder> [--items a,b] [--live-items <live-scene-items.json>]` shoots each item's view 0 as the server does (an object on its orbit camera and studio; a scene from the card's shot, else the catalogue's; a two-view scene as its two half-width panels, the overview 45 degrees down and the inside view), with and without the asset, and lists every item as pass, fail (under 1% of the picture, a pixel counting when a channel differs by more than 14 of 255; a flat picture; the wrong staging), refused (an item the render app won't draw, with its reason), behaviour or no picture. On a many-asset page it shows one item at a time with `kit.proc_field.only` (k: the k-th asset alone at the centre, as a one-asset build places it; 0, the default, every asset; a one-asset build ignores it). It never needs an "asset hidden" retake.

The render app draws as far as its cameras look: commons-render turns on evani-render's and evani-fx's `camera-range`, so the kit's `reach` can raise `render.camera.far` past the engine's fixed 1 km (before, terrain-mountains' overview, 8 km out from a 4.4 km massif, came out one flat colour and its inside view lost the summit; test `tools/studio/commons-render-range.test.mjs`). The player camera stands on the surface under the feet: one round them counts only up to 0.5 m over it (kit `stand.rs` `STEP_M`), so at a cave's mouth the player stands on the passage floor, not on the roof's lip beside the head (before, terrain-caves' first view looked level over the cave and showed nothing of it).

A shoot that takes no picture for its own reasons (the browser never started, the page never started, the process ended before a picture) prints `asset-shoot: no picture taken: <why> (during <step>; n of m picture(s) taken)` and exits 10, never 0; `repeat` reports such a run as one to repeat, not a fault of the asset or its staging.

## 5. The tab: Share, Browse, Adopt

Every procedural column has an **Evani.commons** box.

- **Check Evani.app** reads the published version and the others (`evani.commons.item`); the tab also reads the published score by itself at load, at most every 10 minutes.
- **Pack round N** (the column's best independently reviewed round): the tab starts a helper of its own (its existing `agents` ability, inside an open run; no new ability) that runs `cargo xtask commons export` with the tab's own record of that round (commit found by its review time, score, reviewer, reference, pictures) and posts the folder with the tab action `commons_packaged`. The tab reads the package's `commons.json` itself and takes it only when its hash, round and independent score are the ones it recorded.
- **Share to Evani.app** (by hand; see Auto-send below for the automatic path): on only when packed and likely to pass. The owner's own click calls `evani.commons.share({ folder })`: Evani.App checks the folder and shows its **Share card**. **Only the owner's click on that card uploads.** Apart from auto-send (below, the owner's own rule, which only sends a trusted reviewer's better score of an official asset), the tab never shares from a timer, an event or an agent's action, and a helper is told never to upload, publish or share. The server's verdict comes back as the `commons` event: "Server check: accepted · server 4.0 · published 3.5", or the refusal's plain reason.
- **Versions on Evani.app**: each version's server score, the maker's own review, author, date, size and render thumbnails (data pictures only: the tab has no network), the published one marked. **Adopt** downloads it through Evani.App (`evani.commons.download`: verified, unpacked into `evani/commons/<asset>/<style>/<hash12>/`), then a helper runs `cargo xtask commons import <folder> --server-score <x> --version-id <id> --check`, commits exactly the files it wrote (when none had other uncommitted changes) and posts `commons_adopted`. The column then shows "Starting point: Evani.commons <id> (4.0 ★)" and its author's brief says to build on it.
- **Auto-send** (v1.5.12, `autosend.js`; the owner's rule, 2026-11-07, on for everyone, a switch in the gear's settings): when a round of an official-catalogue asset gets an independent score from a **trusted reviewer model** (Claude Opus 5.5+, Claude Fable 5.1+, OpenAI Sol 6.1+, OpenAI Astra; the one list `TRUSTED_REVIEWERS`, described in docs/ASSET_STUDIO_GUIDE.md 2.4) that is higher than the best version on Evani.app for that asset and look (read through the Check Evani.app path; nothing published counts as lower, the site's floor still applies), the tab runs the same Pack round flow (its packer helper, `commons_packaged`), then `evani.commons.autoShare({ folder, asset, style, column, round, score, reviewer_model, reviewer_account })`: Evani.App's share without a click or card, into the owner's approval queue on the website (since 1.5.88 the server scores nothing and only a certified round is sent: section 4). There is no other upload path. Each round is sent at most once (`CM.sent`, keyed `<asset>@<style>/c<column>r<round>`, whatever the outcome); a failed send shows its error and is never tried again by itself (Pack and Share still work by hand); an Evani.App without `autoShare` shows "not sent: needs your click" and keeps Share on. A daily-limit reply (Evani.app checks a few versions per account a day; such a reply doesn't use the round up) is tried once more a day later, three tries at most, then it stays failed. The switch is Evani.App's own (`commons.status().autoShare`, changed with `commons.autoShareSetting({ on })` from the tab's checkbox "Send better catalogue rounds automatically") together with the tab's setting: both must be on. Equal or lower scores, untrusted or unknown models, the author's own score, assets outside the official catalogue (local or on the site) and Community items are never sent, and the box says why. The packer starts only while a run is open. The box shows the outcome (the sent round, score and reviewer, or the reason) and the sent round under Versions until the site lists it. Agents read the sends with `custom_tab_read` `commons_sends`.
- **Catch-up** (`custom_tab_call` `commons_catchup { backups: [".evani/...json"], dry_run }`, once; **only `dry_run: false` sends** (v1.5.15): a missing, dropped, `true`, `"true"` or `1` value only lists and queues, records and uses up nothing; the argument key of `custom_tab_call` is `arguments`): the best trusted round per asset and look from the board, the saved boards named (plain, storage dumps, split `state.p.*` parts) and their review feeds (a feed-only round's packer takes its commit from the column's `## Fold:` line), decided and sent the same way, under the same record. It answers the list of what it sends and skips, with reasons, and opens a run for the packers when none is open (no column resumes).
- **Durable sends** (v1.5.16; the 7 catch-up sends that vanished on 2026-11-07 and Rivers stuck at "packing"): the cause was a read of the tab's record refused by Evani.App's call limit (-32005): the tab started from an empty record and its next save wrote that over the stored one, erasing the queued sends and the catch-up's "ran once" mark (and Rivers' "sent once" entry, so it was packed again and again). Now a refused read is retried and never empties the record; a save reads first and merges (this copy's own changes win, another copy's sends and the catch-up are kept, a stored send is never dropped) and writes nothing when that read fails; a reload updates the record in place. Every send keeps its round's own record (asset, look, column, round, score, reviewer, review time), so it packs and shares without its board column, and its package is kept on the send. Every waiting state says why ("queued: waiting for an open run", "packing: its packer (id) started 07:19 UTC; waiting for it to post the package"); packing fails after 45 minutes, or at once when its packer ended without posting, with the reason. Only a strictly higher trusted score sends again: a later round of the same asset and look with an equal or lower score than one on its way or sent is not sent (Rivers rounds 3 to 7 at 3.0). **Re-run after a fix**: `commons_catchup { reset_after_fix: true }` is a dry run unless `dry_run: false`; it lists each asset's best trusted round as `send`, `already received` (the tab's own sent record, or the server's own lists of your submissions and the item's versions name it), `on its way` or `skip` with the reason and the earlier state, and the real run queues only the rounds the server never received (kept in `catchup.reruns`). `commons_sends` shows each send's state, reason, package, submission and earlier tries. The item dropdown's stars: the ratings read is retried when refused (it was often refused in a burst with the feed's reads, so the dropdown said "not rated"); with no round score anywhere, the library catalogue's own score shows as "★ 4.5 catalogue (older score)", which never sends.
- **Across projects** (v1.5.12, `global.js`; Evani.App keeps every board's scored rounds and review feed in one global store): when Evani.App offers `evani.commons.assets({ t?, c?, n?, style? })` and `evani.commons.assetPicture({ pic })`, the item dropdown's stars take the best score across every board, "Reviews sent back" adds other projects' reviews of each column's asset ("from <project>", with their round picture), and the catch-up reads this project's rounds from the store first (rounds made in another project are sent from that project, where their code is). An older Evani.App: the board alone, as before.
- **The locked reference** (v1.5.48, `lockref.js`; Office buildings r2, Townhouses r5, Jagged rock formations r6, Rock piles r5 and Dynamic sky dome r5 refused on 2026-11-11, "made against a different reference"): a column of an item on Evani.app scores against the website's locked picture once the tab finds it in the project by its hash (`commons locked-ref` above); Make new reference no longer changes what a locked item is scored against. A round refused for its reference is re-scored against the locked picture by the column's own reviewer and, with a trusted passing score, queued for auto-send again; the packer posts the refusal and stops, with no card. docs/ASSET_STUDIO_GUIDE.md 2.5.
- Agents can read the state per column (`custom_tab_read` `commons`).
- Without the commons bridge (the same code run as a project's custom tab, such as the `asset-studio` development install: the `commons` ability is for Evani.App's core tabs only) packing still works and the box says sharing and downloads come with the Evani.commons core tab.
- **Review agent** (v1.5.49): `autoShare` and `share` also name `review_agent`, the `evani.agents` id of the reviewer helper the tab started for that round (the round's `reviewerId`), and `share` its `round`. That is all the tab adds; see 5.1.
- **Sent with no asking** (v1.5.58, `sendrule.js`, `autogo.js`, `sendhold.js`; the owner, 2026-11-12: "everything that gets to the target goal or higher than what is already online is automatically submitted, no need to ask ... And then I can go online and approve it"). This replaces the older wording above wherever they differ.
  - **One send rule** (`sendRule`, a pure function, unit-tested by `tools/studio/commons-tab-test/send-rule.mjs`): a round is sent when its independent, trusted reviewer's score **reaches the column's goal** (its total out of 100 at or above goal x 20; goal 3.5 = 70) **or beats the version published on Evani.app** (a categories round: equal or better in all five categories and better in one; otherwise its total above the published score x 20; nothing published counts as beaten, with no minimum score), and never otherwise. Auto-send, the catch-up and backlog, the packages waiting for Share, the locked-reference re-pack and the "likely to pass" hint all ask this one function. `autoShare` is also told `goal` (stars), `goal_100`, `total` and `rule` (`"goal"`, `"beats"` or `"first"`).
  - **Nothing to press.** The run stays open while a send waits for its packer or a just-scored round is undecided; a send that finds no run opens one itself when Evani.App offers that without a click (`abilities().run.purposes` includes `"commons-send"`), else it goes with the next open run. A packer that gave nothing back is started once more by itself. A send Evani.App answers with `{ waiting: true, retry_after_ms, why, wait }` is a wait, never a failure: it is sent again by itself after that time (`wait: "engine"`, the server can't build that engine version yet: at most `SS_ENGINE_WAITS` tries, hours apart). A server that can't be reached after the retries files an error report (`evani.commons.reportError`) and shows Failed with Retry. A refusal by the pack check or the server shows its full message and next step and is never overridden.
  - **Ask before sending** (the switch at the top right, off by default; the same setting as the gear's checkbox and Evani.App's `autoShareSetting`): on, nothing is sent by itself; the column says which round qualifies, and its one button, Send round N to Evani.app, packs it and then, on the next click, sends it. No dialog either way.
- **One send button** (v1.5.63, `onesend.js`; the owner, 2026-11-13: "One button that packs and shares"). The column's Pack and Share buttons are one, **Send round N to Evani.app**, and nothing says "pack it first" any more. With nothing packed it packs, checks and sends in one go through auto-send's queue (the packer, the tab's checks when it posts, the junk check, then `autoShare` and Evani.App's own check); a package of that round that is still current (the same round, score and content, a reference naming its generator and the locked one, not on an engine the server turned away) is reused: checked and sent with no new packing. A send waiting behind the test send goes on the click; one paused for the server or on its way is never sent twice. A failed pack is never sent, and its whole reason is kept and shown (the short line, then **more**). The descriptions of Pack round N and Share to Evani.app above are the older two-button form; this replaces them where they differ.
  - **Backlog** (`commons_catchup { backlog: true }`, a dry run unless `dry_run: false`; the tab runs it once by itself, the owner 2026-11-12: "Yes, send the older ones too"; switch in the gear): older finished rounds that meet the rule and never reached the server are queued once. A round the server already has, one on its way, and one the server or the pack check refused for good ("needs a fix") are never queued again, and a send with its own next try set is left to that try. It runs again each time the server turns ready after a pause the tab saw (below), and once more, for those items only, for each withdrawal it hasn't looked at yet.
  - **Paused until the server is ready** (the owner, 2026-11-12: "retract everything, fix the server and the trusted models and then resubmit"). Evani.App reports `commons.status().send { ready, why, since?, server? }`. While `ready` is false, or the field is absent (an older Evani.App), every automatic send is held before its packer starts and before a packed one is handed over; the column says "Paused: waiting for the server update" and the header shows "Sending paused". The tab asks again every minute and goes on by itself at the first `ready: true`. Never a prompt.
  - **One first.** When the server turns ready after a pause the tab saw, and once when this version first runs, one send goes alone as a test (the tab keeps the pause in its own record: `send.since` starts afresh with every start of Evani.App, so nothing is keyed on it); the others say "Waiting for the test send" and go once a send shows as awaiting approval on the website (the server's state `held`). A test that is turned away is followed by the next one, still one at a time. The owner's own Pack click is never held behind the test.
  - **Withdrawn means not received.** A submission in the server's state `withdrawn` (its view says `withdrawn: true`, reason "Withdrawn by the owner: ...") no longer counts as sent, as refused or as holding its item's place: its column says "Withdrawn from the server", and its round (or a better later one) is sent again through the same path (the live scan for a column on the board, the backlog pass for the rest). The new send is never matched to the withdrawn submission again, even when it is the same package. Local packages, round history and pictures are never deleted by any of this.
  - `custom_tab_read` `commons_status` adds `sending { ready, paused, why, since, test, words }`; `commons` adds each column's `rule`, `goal`, `goal_total` and `best_total`.

### 5.1 The models' record (no signed reviews)

Until tab 1.5.87 a signed review record (Evani.App's key, the server's one-time challenge, trust tiers) let the server skip its own re-scoring. Since 1.5.88 nothing is signed and the server scores nothing (section 4): the tab's own record of the helpers it started is what certifies a round, and the owner approves every upload on the website.

**The author's model (tab 1.5.72, `authormodel.js`, `authorsend.js`).** The owner, 2026-11-13: "the server does not need to score my submissions because i use trusted models" / "This should be a standard process so it should not fail though". The author's model is read as family and version from any way the name is written (`modelIdentity`, e.g. "Opus 5.5 xhigh", `claude-opus-5-5`, `gpt-6.1-sol`; a roster name such as `opus-xhigh` has no version and reads as unknown), and since 1.5.88 it must be on the trusted list for the round to be certified. So:
- **Where it comes from.** When a round is posted the tab records which helper authored THAT round (`round.authorRec`: its thread id, the helper type the tab started it on, and that type's model, in this order: `model_identity` from Evani.App's helper list (`evani.accounts.list().workers[]`, e.g. `fable@5.2`; it covers Fable and Settings-switched types; null when Evani.App can't tell; tab 1.5.76), else the version in the list's `model` label, else the tab's own table of its four fixed types, else `unknown`; an OpenAI pick is its model id). A record that already has a known model never changes; a round recorded as unknown because its type had no version is resolved when it is next packed or sent, once its recorded type has a `model_identity` (never from the helper's own words). An Evani.App without the field or the call behaves as before, with no error. A helper's `worker_model` is kept as its own note only. A post is handled in Evani.App's hidden copy of the tab, so the record is read from the stored loop record. A later handover or a change of the column's author pick doesn't change a posted round's record.
- **Into the package.** The packer's brief gives that name as `--author-model`, with a line saying it is the tab's record and to pass it exactly. `commons export` refuses an empty `--author-model` with the full reason (every version claims an independent review). When the packer posts, a package that names a model the server would read differently from the tab's record is refused with the reason on the column (pack it again); on the owner's click such a package is packed again rather than reused. A package made before this change that names no author model still goes (the server scores it itself, as before).
- **When the tab can't know it** the round is an own version (1.5.88): it is not packed or sent, and the column says "Author model unknown (<why>): an own version, not certified, so it stays in this project". That is: a round posted by a helper the tab didn't start; a helper type whose version neither Evani.App's list nor the tab's table gives (e.g. a Fable or custom Settings type while Evani.App's list gives it no `model_identity`, an older Evani.App); a model the server can't read (e.g. an Evani Cloud model); an older round (before 1.5.72) whose stored author is a roster name that maps to no known version, or that has no author on record.
- **Same model on both sides** (same family and version, whatever the effort or account; a different model of one vendor, e.g. a Fable author and an Opus reviewer, is fine): the round is never sent automatically; its column says why. The owner's own click still packs and sends it, with the same words on the column.
- **What every send hands over** (data, beside the column and round): `author_thread` (the author helper's thread id from the round's record) and `reviewer_thread` (the reviewer helper's, as `review_agent`), on `autoShare` and on the panel's own Share. Evani.App can read the author's model from that session itself and put it in the signed record's `author_model` (its part); `custom_tab_read commons` also gives each column's `author_model`, `author_model_known`, `author_model_why` and `same_model`.
- **Shared cases.** `tools/studio/commons-tab-test/fixtures/model-identity-cases.json` lists names with the server's answer; the tab's `amIdentity` is tested on it (`author-model.mjs`), and Evani.App can run its own `modelIdentity` on the same file.

### Load in Evani.dev (tab 1.5.67)

The Tree's Selected asset panel has **Load in Evani.dev**: a preview of the selected item, with every building block under it, in Evani.App's Evani.dev tab. Nothing is uploaded, sent or changed in the project's code.

- **The load plan** (`evani-commons-load/1`, `tools/xtask/src/commons_load.rs`): `commons export` writes `<package folder>.load.json` beside every package, in the same pack output folder (never inside the package: the server checks the package's file list, so a plan inside it would be refused). It names the item (`key`, `style`, `name`, `kind`: landscape, scene, asset, behaviour or material), the package and its engine commit (`engine.patch` is `patch.diff` when the package carries code, `null` for a folded round), every block under the item from `catalog/procedural/blocks.json` (`id`, `name`, `kind` asset / material / mix, `use`, `parent`, `feature` for an asset), and `app`: the render app `examples/proc-field/apps/commons-render` with exactly the features to build (`compose`, the item's library feature and each asset block's) and the live params for its view (`cam_free` 1 for an asset, `view_preset` 1 for a landscape or scene, the behaviour's `test_scene`). A catalogue material (never packed) gets `app.game` `material-view` with `kit.material_view.cat.open`. A plan that can't be made is still written with `ok: false` and every problem; it never refuses the package or stops a send (the export report says `load plan NOT usable (...): ...; the package and its sending are not affected`).
- `cargo xtask commons load-plan <package folder> [--plan <path>]` writes the plan of a package made before plans (Evani.App runs it on the first load); `--material <id or exact name> [--style s] [--plan <path>]` writes a material's. The last line is `{"ok", "plan", "problems"}`.
- **`app.features` rule** (shared by the writer, `commons load`, `commons load-scan`, the tab and Evani.App's plan check; tab 1.5.74): 1 to 64 names, none twice, each a plain Cargo feature name (`[A-Za-z0-9_][A-Za-z0-9_-]{0,79}`) or exactly one `<plain>/<plain>` (Cargo's dependency/feature form, as `evani-procedural-lib/<item>`); two slashes or an empty half are refused. The writer marks a plan that breaks it `ok: false`. On 2026-11-13 "Sun and moon discs" didn't load because Evani.App's check took plain names only; its check now takes the same rule (it needs the owner's next Restart & update).
- `cargo xtask commons load-scan [--repair] [<pack output folder>...]` (default `evani/commons/out`): every package's and material's plan checked by those rules, plus the plan's own `ok`, and for a package whether the plan still matches it (folder, content hash, asset, style); a package with no plan is listed too. `--repair` writes each bad or missing plan again (packages are never changed) and checks it again; it fails while any stays bad. Last line `{"checked", "bad", "features_bad", "repaired", "still_bad"}`.
- `cargo xtask commons load <plan>...` loads plans in the engine (a package folder works too, through its plan; a missing, stale or unusable plan is written again first unless `--no-repair`): the render app built natively with the plan's features (its `compose` feature turns composition on: the field places only the top item, assembled from its typed links, `Graph::roots`) and run headless; its `evani-load {json}` line must show the item as the one top item, placed, every asset block compiled in and no error logged. A material: its catalogue row and the viewer's recipe.
- **The tab** (`loadindev.js`, `autopack.js`; 1.5.74): the button is off, with the plain reason, only when nothing can be loaded: a library item with no finished round (a round with an independent score), a material not done, a block under it not done (a mix counts as done when its parts are), or an Evani.App without the call. A library item's package is its column's, a sent round's, or one found in `evani/commons/out` (the tab lists the folder and reads each package's `commons.json`). With a finished round but no package, pressing Load packs its best round **on this computer** first (a local packer: the packer's own export brief, then `load-scan --repair`; it posts nothing to the tab and touches neither the send record nor the column's Pack box, so it never sends); with a stale or unusable plan (the rule above, or another package's hash), pressing Load starts a small fixer (`commons load-plan <package>`, then `load-scan --repair`), and so does Evani.App refusing a load for its plan; a plan the fixer couldn't make usable turns the button off with its problems in full. Evani.App opens a load only from the owner's own click, so after a pack or a fix the panel asks for one more press. A refused or failed build shows Evani.App's reason in full.
- **One press of Load (tab 1.5.80).** When Load has to pack the item or write its plan again first, the tab, in that very click (nothing awaited before it), calls `evani.commons.loadInDevAfter({ item, style })` (a pack) or `{ item, style, package, plan }` (a repair: exactly what it will load; Evani.App's docs/evani-commons.md 5.9), then starts the helper. Evani.App records a one-shot grant (this item and style, this tab and page load, this project, 5 minutes, used once). When the helper ends (`autopack.js` `apBoot` calls `ldAfterRun`) the tab reads the package and plan, and, if the grant still holds and the owner is still on that item, calls `loadInDev` itself, once, for that item and style, with no click. The panel says Packing… / Writing its loadable version again…, then Loading…, then the result. A grant that can't be used leaves the 1.5.74 behaviour and its wording ("press Load in Evani.dev again"): the host has no `loadInDevAfter`, it refused, more than 5 minutes passed (the line says so), the page was reloaded, another item was selected meanwhile (it loads nothing; back on the clicked item the line says it was packed), or the package changed. A pack the tab starts by itself (a new level) never asks for a grant and never loads anything. Nothing is sent: the call needs no new ability (the `commons` ability covers it) and the send record is untouched.
- **Packed at every new level** (`autopack.js`): when a column's best finished round changes (a newly scored round becomes its best, by auto-send's ranking without the trust list; this includes reaching the goal), the tab packs that round on this computer by itself, the same local way, nothing sent: one local packer at a time, only inside an open run with a free helper place, after any send waiting for its packer, done columns first; a packer that leaves no package is tried once more, then the round waits for the next level.
- **The Evani.App call**: `evani.commons.loadInDev({ item, style, name, package, plan, blocks })` (a material: `{ item: "material:<id>", material, style, name, plan, blocks: [] }`), only from the owner's click (else -32007). Evani.App makes the plan when it is missing (`commons load-plan <package> --plan <plan>`, or `--material <material> --style <style> --plan <plan>`), refuses with its problems when `ok` is false, builds `app.dir` for the web with exactly `app.features` (at `engine.commit` with the package's patch when `engine.patch` is set) or loads the engine game `app.game`, shows it in the project's Evani.dev tab and sets `app.params`. Answer: `{ loaded: true, where: "tab" }` or `{ loaded: false, reason, fix? }`; -32003 when the Evani.dev tab is hidden. Without the call the tab says "Evani.App needs an update to load this".
- Test: `node tools/studio/commons-tab-test/load-in-dev.mjs` (mock only: pack on the click, plan repair, the plan refusal, packing each new level), `cargo test -p evani-xtask commons_load` (the Sun and moon regression and the feature rule, the scan and repair), `cargo test -p evani-procedural compose`.

### Mechanics: code items (tab 1.5.95)

A **mechanic** is a code-only item (docs/MECHANICS.md; DECISIONS.md "Mechanics are code items"): the catalogue's starter mechanics, each run on a grey zone with grey rigid boxes and a primitive placeholder. In the tab (`mechanics.js`, data `mechdata.js` from `node tools/mechanics/gen-mechdata.mjs`):

- **The item type `Mechanic`**: category = the starter's group, asset = its name, style always `code` (never on the art-style list), asset key `mechanic:<id>`. The Tree has a **Mechanics** tab; Work on this adds its column; `add_column { type: "Mechanic", category, asset }` does the same for an agent.
- **No reference picture**: Go opens round 1 at once; the column shows the spec lines and the automatic run's marks where the picture would be. `set_reference`, Make new reference and Edit reference prompt are not offered.
- **The round**: `submit_round { column, round, steps, capture_path, commit, measured: [{ id: "moved_m" | "boxes_knocked" | "landed_on_box" | "same_every_time", value }] }` (the numbers of `tools/mechanics/mech-run.mjs`). The tab holds them to the catalogue's marks itself.
- **The code review**: `submit_review { column, round, score 0-5, findings: [{ severity: "blocker" | "major" | "minor", file, line, problem, fix }], checks: [{ id, pass, note }] (the catalogue's five), summary, reviewer_model, reviewer_account }`. A review without `findings` and `checks` is refused. The round keeps `code = { findings, checks, spec_sha256, run, capped, commit }`; the round card shows the checks and the findings by file and line instead of a picture pair. A failed check, a blocker or a failed run caps the score at 2.5.
- **Trust**: a round counts as local progress (the Tree, the `mechanics` read's `best_trusted_score`) only with a trusted reviewer by the tab's own record, the catalogue's current `spec_sha256`, the run passed, every check passed and no blocker. A mechanic is never certified for sending: no Pack, Send or Share, no packer, nothing in the send record.
- **Reads**: `jobs` and `review_queue` say `reference_kind: "code"` (the queue also `scoring: "code"`, the spec as `review_criteria`, the five `checks`); `columns` says `scoring: "code"`; the new read **`mechanics`** lists every starter (`id`, `name`, `group`, `summary`, `built`, `stage`, `scene`, `placeholder`, `controls`, `spec`, `source`, `feature`, `run_marks`, `new_game`: the `cargo xtask new-game <your-game-id> --mechanic <id>` line of a built starter, `load_plan`, `columns`, `best_trusted_score`).
- **Load in Evani.dev**: a built starter loads from `evani/commons/out/mechanic.<id>@code.load.json` with `evani.commons.loadInDev({ item: "mechanic:<id>", mechanic: "<id>", style: "code", name, plan, blocks: [] })` (no package). When the plan is missing or unusable, the press asks the one-press grant `loadInDevAfter({ item, style: "code", plan })`, starts one small helper that runs `cargo xtask commons load-plan --mechanic <id>` (its helper place is counted like a local packer's; nothing is sent) and opens the starter when it ends; with no grant the panel asks for one more press. An unbuilt starter says so. Evani.App may also make a missing plan itself with `commons load-plan --mechanic <mechanic> --plan <plan>`, as it does for a material.
- Test: `node tools/studio/commons-tab-test/mechanics.mjs` (mock only).

#### From any project (tab 1.5.96)

The owner, 2026-11-18: "it should exist at the evani level not restricted to the evani.dev area and this should be the same for our users". That day "Soil, dark loam" didn't load in a project that is not this engine: Evani.App made its missing load plan with `cargo xtask commons load-plan` in that project, where cargo has no `xtask` alias ("error: no such command: `xtask`"), and the panel showed that and "Check that this project is the Evani.Dev engine". A customer's PC may have no cargo, trunk, git or engine source at all, so Load must not need them.

- **The way that needs nothing built: the Evani Library.** Every Evani.App already keeps the library (section 8) on every PC, for every project, downloaded and signature-checked: the material viewer's ship build with the whole material catalogue and every approved library version compiled in. Its page opens one item by itself when its address names it (`apps/material-view/src/start.rs`): `index.html?open=<material id>` opens that catalogue row (as a click on it: `kit.material_view.cat.open`), `index.html?asset=<asset key>` opens the Library tab with that asset in the view (as a click on its row). A value that breaks its rule (a material id: `[a-z0-9]` then up to 79 of `a-z 0-9 . _ -`, no `..`; an asset key: Evani.App's `ASSET_KEY_RE`) is ignored and the page opens as usual. A ship build has no live module or test hooks, so this address is the only way in. **Fixed 2026-11-18 (load-open); a library built from an engine commit at or after that merge carries it.** Two causes, both proven in a built library: (1) the page starts on the studio scene, whose bridge had opened its record's row; opening the address's row moves to the styles scene, and the bridge, leaving, put `cat.open` back to none, closing the row a frame after it opened (`studio_bridge.rs` now closes only the row it opened itself, while that row is still the one open: `leaving_the_studio_keeps_a_row_the_library_opened`); (2) the first frame framed every procedural library asset by building it (`ProcLib::add_library`), the procedural people above all: about 80 s before the page drew anything (profiled), so no item could open within 60 s; an asset is now built for its camera only when it first opens (`ProcLib::fit`). The page also checks the item really stays shown (start.rs `Watch`: asked again while it isn't, opened once it has been on the view for 20 frames) and says plainly when it can't: an id or key this library doesn't have, or a row it can't open yet, shows one line ("... isn't in this version of the Evani library.") with no hang. What a host reads: `window.__evaniStartOpened` = the id or key once it is on the view (never set for an item that opened and closed again), `window.__evaniStartMissing` = the id or key that can't open (and `#mv-start-missing` holds the line). Measured cold on an RTX 4060 Ti (`tools/studio/load-timing.mjs`, empty browser cache): the loading screen's first paint 88-136 ms, Soil, dark loam named and open 4.1-6.4 s, its first drawn preview about 12 s and its full look about 20 s (the browser compiling the recipe shader; the Evani loading screen stays up until the view draws it, at most 20 s more). Test on a built library: `node tools/studio/load-open-test.mjs --dir <library folder>` (three materials, a model, a scene, two unknown names, a second load while the first starts; 0/8 before the fix, 8/8 after). `library build` records it in the stamp (`start`, section 8), so Evani.App can tell a library that honours it from an older one.
- **The tab** (`loadindev.js` `ldEngineProbe`): it finds out, read only, whether this project is the engine (`evani.files.list("tools/xtask")` has a `Cargo.toml`). In the engine nothing changes. Elsewhere a catalogue material is asked for as before; a library item with no package here is asked for by name, `{ item, style, name, blocks, package: null, plan: null }`, and is never packed or repaired here (both need the engine). Evani.App's answer is shown in plain words: a reason or fix naming a build tool (cargo, xtask, trunk, git, a load plan, "the Evani.Dev engine") becomes one plain line (`ldPlain`; the full text goes to the console): outside the engine, that this Evani.App can't open it from this project yet and needs an update, and the project where it loads until then (the shared Tree's holder); in the engine, that it couldn't be opened this time and to press Load again. An Evani.App that refuses a load by name (-32602) gets the same line.
- **Evani.App's half** (its `docs/evani-commons.md` 5.9; the contract is in `.evani/tmp/load-in-dev/for-evani-app-2.md` of the owner's checkout): a material never runs a build tool: it opens the library at `?open=<id>` when its stamp has `start.material`, else the material viewer from an engine on this PC, else one plain line. A load by name opens the library at `?asset=<item>` when the library carries `<item>@<style>` (`in-library`) and its stamp has `start.asset`, else builds the item as before in a project on this PC that holds its package and is an engine checkout, else one plain line. A missing plan is made by the engine pack's prebuilt `evani commons load-plan` (it finds its engine by its own place, so it works from any folder; give `--plan` as an absolute path), never by `cargo xtask` in a project that isn't the engine.
- **Logo, loading, item** (the owner: "the evani loader should come up within 1 second", the block "within 30 seconds but more like 15"): while the page waits to open the named item it holds the Evani loading screen (`evani-loader.js`, the logo drop-in every game carries, when the page has it: `EvaniLoader.hold()`), and lets it go 30 frames after the view has drawn the item (its preview or its full look: `<html data-evani-stand-in>` or `data-evani-preparing="0"`, at most 20 s after it opened) (`start.rs`, the marked STANDARD-LOADER HOOK; `EvaniLoader.stage("ready")` when the shared loader offers stages). Putting the loader into the viewer's page is the standard-loader job's. Measure a built library: `node tools/studio/load-timing.mjs --dir <library folder> --open ground.soil.loam [--loader <evani-loader.js>]` (its own port, hidden and muted; click-free: the page's load to the loader on screen and to the item open).
- Test: `node tools/studio/commons-tab-test/load-anywhere.mjs` (mock only: a project with no `tools/xtask`; today's Evani.App answers stood in; the engine checkout unchanged), `cargo test -p evani-material-view start` (the address rules, every catalogue id fits, the stamp's keys, the watch, the loading screen waiting for the item), `cargo test -p evani-kit-material-view --features studio studio::` (the bridge keeps a row the library opened), `cargo test -p evani-xtask library`, and on a built library `node tools/studio/load-open-test.mjs --dir <folder>`.

### Pin to chat (tab 1.5.73)

Every Workshop card has a small pin icon right under its Chat link and ✕ (tooltip and name "Pin to chat"; pinned: its head filled on the accent tint, "Pinned to chat: click to unpin"). The owner's click pins the column to the project's orchestrator chat in Evani.App, so his messages there can point at that column; a second click unpins it. Several columns can be pinned at once. Pinning changes nothing in the column: it never starts, stops, wakes, queues or archives a helper and never changes a round, score, send or the board's order.

- **The Evani.App call (it exists already, Evani.App's finished cards and pins):** the manifest declares `abilities.chat` (information only: adding it asks the owner nothing new). `evani.chat.pin({ column, title, item, style, category, threadKey, author?, reviewer? })` and `evani.chat.unpin({ column })`, only from the owner's real click in the visible tab (else -32007); `evani.chat.pins()` → `{ pins: [{ column, ref, at, item?, style?, category?, threadKey?, author?, reviewer? }] }` (this tab's pins in this project); `evani.on("chat", fn)` with `kind: "pins"` when the owner removes a chip in the chat. `column` is the column number as text; `title` is what the chip shows: `Column 79 · Volumetric-looking clouds · Photoreal`. `threadKey` is the column's Threads parent key (`as-col<N>`, the parent "Asset Studio · Column N: Item · Style" that holds its author and reviewer); `author` and `reviewer` are the helpers' agent ids when the column has them.
- **Pin state lives in Evani.App** (kept per project: it survives a tab reload and an Evani.App restart). The tab mirrors `pins()` on load, on every `chat` event, when it is shown again and once a minute; nothing shows as pinned unless Evani.App says it is. A chip removed in the chat un-highlights its card.
- **A removed column** is unpinned inside the owner's own Remove click (`restore.js` `trashCol`); pins of columns no longer on the board (removed some other way) are tidied on his next pin click.
- **Without the call** (an older Evani.App, or one whose copy of this tab doesn't declare `chat` yet: -32001) the click says "Evani.App needs an update to pin this", on the card and in the notice line, and nothing shows as pinned. A failed pin shows Evani.App's reason; a press that isn't the owner's click asks for a real click.
- **What Evani.App does with it** (its half landed on 2026-11-13; it reaches the owner's app with his next Restart & update; Evani.App's `docs/evani-commons.md` 5.10): the fields are plain text of at most 120 characters each, an empty one left out, `threadKey` exactly `as-col<N>`; one field off those rules refuses the whole pin (-32602), so the tab makes every field fit (cut to 120 characters, empty ones left out, `threadKey` only for a numbered column). Pinning a column that is already pinned updates its fields in place, and `pins()` gives the fields back. The chips sit directly above the message box (one per pin: "Col 79" and the name; the ✕ unpins). Each owner message to this project's orchestrator carries one marked data line per pinned column: `Pinned column: Column 79 · Volumetric-looking clouds · Photoreal · Sky, weather and atmosphere · Threads parent as-col79 (author <id>, reviewer <id>) · tab asset-studio`.
- Test: `node tools/studio/commons-tab-test/pin-to-chat.mjs` (mock only: `mock-chat.js` stands in for Evani.App's pins).

### The shared Tree (tab 1.5.76)

The owner, 2026-11-14: "The Tree is common across all projects even if not uploaded, and then its the workshop that is project specific"; and only one project works on a block at a time: the one whose Workshop holds it.

- **Shared (the same in every project on this PC, uploaded or not):** the Tree's block states, scores, column numbers and "at the goal" marks, the Tree header's count and goal, the Catalogue list's statuses and the Selected asset panel. A block finished in another project shows as done here with its score; one another project is working on shows as running with that project's column number.
- **Per project (unchanged):** the Workshop: its columns, rounds, helpers, Go and Stop, and everything that starts or stops work. It lists and runs only this project's columns.
- **A block another project holds** (its Workshop has the column) is read-only here: its card has no column of this project (no jump, no View in Workshop, no Browse versions), and Work on this, Build tree, Improve tree and Start the missing blocks never add a column for it or start it; they say which project holds it ("Evani.Dev is working on this (its column #80): it can only be worked on there."). If this project also has its own column for it, Work on this may still open that column. A block whose column was removed everywhere is free: its last result shows ("column removed") and any project may work on it.
- **Tree runs** count a block by its shared state: done in another project counts as done (it is not queued); working there, its job waits ("waiting for Evani.Dev: …", never blocked); held there but not being worked on, its job is blocked with a cause that names the project (failcause.js, so it is never silent and the usual fix request goes out). The planner's brief says which project holds each block.
- **Mixes** (1.5.71's rule, kept): a mix with no scored round of its own is ready once its parts are, and a part done in another project counts. A mix another project put together counts by its own shared result. A mix author's brief names a part finished in another project as such.
- **The Project row:** the Selected asset panel's Details list gains one row, "Project": the holding project (this project's own name for its own blocks; "None (published on Evani.app)" or "None yet" when no project has a column). The project's name shows nowhere else.
- **The Evani.App call:** `evani.commons.treeState({ style })` (read only, no click; Evani.App's `docs/evani-commons.md` 5.11): `{ style, goal, goalProject, blocks, server, libraryAt }`, one block per asset and look any board has (or had) a column for, matched to items by `t`/`c`/`n`/style. Another project's block (`own: false`) gives the state, score, column and `atGoal`; this project's own blocks keep reading its board (the same data, fresher). The header shows the shared `goal` (the tab's own goal when it is `null`). `server` marks items no project has a column for that are published ("on Evani.app"), matched by `assetKey`.
- **When it is read:** when the tab opens and is shown again, when the Tree opens or changes style, on Evani.App's `changed` event, 3 s after this project's board is saved, and once a minute while the tab is on screen; at most one call per look at a time and never closer than 4 s apart. Reading it never starts, stops, wakes, queues or archives anything, here or in another project; what it says about other projects is data for display only.
- **Without the call** (an older Evani.App) or when it fails, the tab works from its own board exactly as before, with nothing on screen; a failure is logged once (the console) until a call works again.
- Code: `tools/evani-commons-tab/sharedtree.js` (loaded last; it wraps tree.js, blocks.js, workshop.js and treerun.js and changes none of their own decisions for this project's blocks). Test: `node tools/studio/commons-tab-test/shared-tree.mjs` (mock only, with a `treeState` stand-in).

## 6. Any project, any PC

Nothing in the tab names one PC. Precedence: the owner's settings in the tab (the gear: worktree folder, project folder, main branch), then the install's `local.js`, then generic defaults:

| Setting | Default |
|---|---|
| Worktree folder | `<project>/.evani/worktrees` (each column keeps the folder it was first briefed with, saved at load, so a change only moves new columns) |
| Project folder | not named: briefs say "the project folder (your starting folder)" and paths stay relative; absolute paths a helper posts are made relative by the project's folder name |
| Main branch | the branch the project folder is on (`git worktree add ... HEAD`) |
| run-low | "Evani.App's run-low.mjs (its full path is in your rules, SAFE-03)" |
| Reviewer account | the first signed-in OpenAI account, else another signed-in account (the owner picks in the tab) |
| Costs | shown only for Evani Cloud credit models (the money cap) |
| Safety guide | none quoted (Evani.App gives every helper its owner's own) |

The shipped `local.js` is empty. This PC's development install (the `asset-studio` custom tab) carries its own (`.vibedeck/asset-studio/local.js`: the main checkout, `<scratch>\evani-proc`, `m1-foundation`, the run-low path, the reviewer account and Chris's safety guide), so its running columns read exactly as before. `docs/ASSET_STUDIO_GUIDE.md` uses `<project>`, `<worktrees>`, `<main>` and `<run-low>`, which the tab fills in where it pastes the guide's summaries into briefs. As Evani.commons, the core tab (id `evani-commons`), the tab learns its own id at load and names it in what it tells helpers.

## 7. Tests

- `cargo test -p evani-xtask commons` (section 3).
- `node tools/studio/commons-tab-test/commons.mjs [--tab <folder>]`: the tab against a mock of the bridge with `evani.commons`, headless and muted: the gate table (higher, equal, lower, none, below the floor, a site floor, the author's own score, not checked, no score), the Share button's state for each, packing (its helper and brief, a wrong folder or score refused), sharing only on a real click (a script's click and an idle tab never share), problems and refusals shown, the server's verdict, browse and adopt (download, the adopter's brief, the starting point in the box and the brief, a failed download), no bridge, generalised paths and settings, the built-in tab's id, and the box at 1280, 700 and 2560 px.
- `node --test tools/studio/review-record.test.mjs` (5.1; also run by `cargo test -p evani-xtask commons`): PAE, the payload's order and sources, a valid record, forged, tampered, mismatched and malformed records, a package left untouched, the command line. The Rust tests also check the helper reads the same hashes as the packer wrote, and that a package with a record or a private key in it is refused.
- The whole tab harness (`run.mjs`, the supervisor's) runs against the bundle with this PC's `local.js`.
- `cargo test -p evani-xtask library` (section 8).

## 8. The Evani Library build

The library Evani.App opens from its Evani.dev tab ("Open material library") is the material viewer (`apps/material-view`) built for the web, with every asset compiled in. Commons pushes approved versions to the website; Evani.App's library builder (on the check worker's machine) turns the published set into one library build and puts it on the file host, and every Evani.App pulls it from there, without waiting for an app update. This engine's part is one command:

```text
cargo xtask library build [--out <folder>] [--modules]
cargo xtask library check <folder>
```

- **build** runs `cargo xtask build material-view --ship` (the ship build: only the modules `apps/material-view/evani.toml` lists, no live module and no dev-only code, the ship guard, `build-facts.json`, `ENGINE-LICENSE.txt`), copies it into `<folder>.building` beside `--out`, writes the version stamp `library-contents.json`, checks the folder (as **check**), and only then swaps it into `--out` (the old copy is moved aside and put back if the move fails; a failed build leaves the old library untouched). Default `--out`: `.evani/serve/material-view`, the first place Evani.App looks for a library on this PC. It prints the code download (gzip), the size of each download stage and the build's name. `--modules` adds the per-module size report (about 80 more builds, hours); without it the build is one trunk build, as the fold's rebuild of the served library is.
- **check** proves a folder's shape: `index.html`, one `*_bg.wasm` and its `.js`, `build-facts.json` (material-view, live tuning off), `ENGINE-LICENSE.txt`, the stamp naming every other file with its size and SHA-256, the ship guard on the code (no live module, no dev-only code), and Evani.App's limits (`platform/protocol/library.ts`: at most 400 files, 16 MB a file, 64 MB in all, paths of `[A-Za-z0-9._-]` parts). Every problem is listed.
- Nothing is uploaded, signed or published: Evani.App's builder hashes, gzips, signs and uploads the folder, and the owner decides releases.

The stamp, `library-contents.json` (`evani-library-contents/1`, beside `index.html`; the viewer's Library tab reads it to know which versions it carries):

| Key | What |
|---|---|
| `build` | 12 hex: the SHA-256 of the file list (`<sha256>  <path>` lines, sorted), so the same files always give the same name (the manifest's `viewer.build`) |
| `base` | the full 40-hex engine commit the checkout is on (the commit every version was imported onto) |
| `engine` | `{ name: "Evani.Dev", version }` |
| `built_at` | UTC, `2026-11-10T19:02:11Z` |
| `entry` | `index.html` |
| `start` | `{ "material": "open", "asset": "asset" }`: the page opens `index.html?open=<material id>` or `index.html?asset=<asset key>` by itself ("From any project" in section 5); absent in a build made before it, which ignores the address |
| `included` | versions imported for this build that changed code, as `asset@style#hash12` (the refs Evani.App's library jobs use) |
| `already` | versions imported for this build whose code the base already had |
| `in_base` | versions adopted in the base commit itself (`catalog/procedural/commons.json` at HEAD). The viewer carries `included`, `already` and `in_base` |
| `files` | every other file: `{ path, size, sha256, stage }`; stage 1 opens the library (page, code, snippets, facts, licence, the stamp), 2 models (`models/`), 3 pictures (`proc-refs/`, images) |
| `total` | `{ files, size }` (the stamp included) |

The lists come from `catalog/procedural/commons.json`, which `commons import` writes; a record changed since HEAD is this build's. The builder's steps: a worktree at the base commit, `cargo xtask commons import <package> --no-check` for each approved version in publish order (a conflict is that version's `held_back`), then `cargo xtask library build --out <folder>`.

### The library window

The viewer's studio page has a third tab beside Materials and Procedural, **Library**: the approved assets evani.app serves (`apps/material-view/src/studio/lib_data.rs` reads and checks, `lib_html.rs` draws, `proc_page.rs` fetches). The window downloads nothing from the internet: Evani.App downloads, hash-checks and signature-checks the library and serves the window from its own cache on 127.0.0.1. At start and on the tab's Refresh the window fetches, from beside its `index.html`:

- `evani-library.json`: the website manifest (`evani-library/1`, `platform/protocol/library.ts`) or the part the window reads (`format`, `stage` (absent: `live`), `rev`, `published_at`, `assets`; `viewer` may be left out), plus an optional `cache` block Evani.App adds when it serves a saved copy: `{ "state": "offline" | "server-error" | ..., "saved_at": "<ISO>", "checked_at": "<ISO>" }` (`ready`, `updating` and `arriving` count as fresh). 404: "No library list yet".
- `library-contents.json` (above): which `asset@style#hash12` versions this build carries; absent, the window says it is a developer build.
- `evani-library/blobs/<sha256>`: an asset's reference picture by the hash in its `reference`; the window works out the bytes' SHA-256 and shows the picture only when it matches (404: the live view's card picture or a placeholder).

Each asset is checked by the protocol's rules (`readAsset`); one that fails is left out and listed with its reason ("its content hash didn't pass its check"); the rest still show. A list that fails as a whole (not JSON, a newer format) is never used: the window shows its own last good copy (localStorage) and says so, else a plain message. Rows show the name, style and category, the version name, "Approved version · improved by @handle · 4.0", the five category scores when present, and the state ("Update on its way", "Held back: ..."); a row whose asset (the library key, `rocks-pebbles`) this build has opens it in the live view with its own panel.

Measured on the owner's PC (engine ff843554, nothing imported, `CARGO_BUILD_JOBS=1` through run-low, cold target): 82 files, 9.93 MB on disk (stage 1 4.93 MB, models 3.62 MB, pictures 1.38 MB); code download 1.82 MB gzip (wasm 1.78 MB); 16 min from a cold target. The library has no size cap: The 10 MB download cap applies only to games (and playgrounds, which are game examples); the library, Scenes, viewers and tools have no size cap. Chris (2026-11-11): "the Library is not limited to the 10 MB that is only for games Library has no limit". The material viewer is a tool app (`kind = "tool"`), so `build --ship` and `library build` print its size (`package: X MB ...; no size cap`) and never refuse it for size; Evani.App's own library limits above (400 files, 16 MB a file, 64 MB in all) still hold.
