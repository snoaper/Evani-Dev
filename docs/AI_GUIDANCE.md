# AI guidance that ships with the engine

**Lightweight means modular.** Enable only the capabilities the game uses. Build the enabled style to match the approved reference first, then optimize with measured evidence. Never infer low-poly geometry or simplified materials from a request for a lightweight engine. See [style engine architecture](STYLE_ENGINE_ARCHITECTURE.md#lightweight-means-modular).

Evani.Dev tells any AI coding agent (Claude Code, Codex, Cursor, Gemini, Copilot, anything that reads
AGENTS.md) which tools exist, in which order to use them, and the rules it can't work out itself.
It ships with the engine and is versioned with it. The source is `tools/evani-guide/guide/`; the
code is the `evani-guide` crate, which `cargo xtask` and the live MCP server both call.

## What gets written

`cargo xtask init-ai` (and `cargo xtask new-game`) writes:

| File | What it is |
|---|---|
| `AGENTS.md` | The engine block: the check gate, how to start a game, the catalog and module rules, the tools in order, what to do when something is off, the doc index. About 4.5 KB. |
| `CLAUDE.md`, `GEMINI.md` | A pointer that imports AGENTS.md (`@AGENTS.md`). No copied rules. |
| `.cursor/rules/evani.mdc` | An always-applied Cursor rule pointing at AGENTS.md. |
| `apps/<id>/AGENTS.md`, `kits/AGENTS.md`, `looks/AGENTS.md` (+ a `CLAUDE.md` pointer next to each) | Short local rules for that folder. |
| `.mcp.json` | The `evani-live` MCP server, as a prebuilt binary (below). Other servers in the file are kept. |
| `.claude/settings.json` | The Claude Code Stop hook (below). Other settings and hooks are kept. |
| `.github/copilot-instructions.md` | Only with `--with copilot`. |

Each engine-written part sits between markers:
`<!-- BEGIN:<id> engine=<version> sha=<body hash> (managed …) -->` … `<!-- END:<id> -->`.
Everything outside the markers is the project's own and is never touched. Writing twice changes
nothing. Project notes go below the block.

## Commands

```
cargo xtask init-ai [--with copilot] [--no-mcp-build]   write everything above; install the MCP server
cargo xtask doctor [--fix]                              missing, stale (older engine) or hand-edited blocks,
                                                        and whether the MCP server binary is current; --fix repairs
cargo xtask check [--app <id>].. [--full | --quick] [--strict] [--json]
cargo xtask new-game <id> [--look <look>]               apps/<id> + kits/evani-kit-<id> from the working example,
                                                        registered in the workspace, with its guidance
cargo xtask ai-eval --plan | --score <dir>              the eval harness (below)
```

The same commands run without xtask as `cargo run -p evani-guide -- <command>`; a future standalone
`evani` CLI calls `evani_guide::cli::run`.

## The check gate

`cargo xtask check` (MCP tool `evani_check`) checks every game in `apps/` and prints each issue as
`ERROR|WARN|note <game> · <area>: <what>`, then a `fix:` line and a `docs:` line. Exit 1 on any
ERROR (and on WARN with `--strict`).

- ERROR: `evani.toml` doesn't match the game crate's features; an optional engine crate that isn't
  `optional`; a look, effect or physics the catalog doesn't allow (effect not in
  `catalog/effects.json` or not an `evani-fx` feature, effect not for the look's style, look outside
  the genre's `compatible_looks`, physics other than the genre's); untagged geocheck issues; FAIL
  lines on the review card; a look guard failure; a playground (`[playground]` in `evani.toml`)
  without free roam: no `free_roam = true`, no `fn free_roam` in its kit, or no `#[test]` calling
  `evani_core::play::free_roam_test` (area `playground`, docs/PLAYGROUNDS.md; `build --ship`
  refuses it too); a kit that draws 3D (or a `3d`-style look) while no crate turns on evani-render's
  `forward` feature (area `render path`, README "Render").
- WARN: a game playground whose last ship build is over the 10 MB package cap (the library and Scenes have no cap); no geocheck report; a 2D
  game that turns on `forward` but draws no 3D; `default` features that don't mirror `evani.toml`; a look guard that
  can't be approved on this machine; out-of-date guidance or MCP server.
- Freshness: a geocheck report or review card only counts when it is newer than everything the game
  is built from (its app, kit and look, `crates/`, `assets/`, `Cargo.lock`). An older one is a
  "stale, re-run" warning instead, so old evidence neither blocks nor passes a game.
- `--full` also runs the game's and kit's tests and `cargo xtask build <id> --ship`. Its cargo
  children run at below-normal priority on Windows with capped test threads (what it verifies is
  unchanged).
- `--quick` is the fast loop while you work (it cannot be combined with `--full` or `--json`). It
  prints the same static checks, then lists the workspace crates changed since the last commit
  (staged, unstaged and untracked files against `HEAD`, mapped to crates with `cargo metadata`)
  and every crate that depends on them, transitively, each with its reason (`touched` or
  `dependent (via <crate>)`). A root `Cargo.toml`, `Cargo.lock`, `clippy.toml` or `.cargo/` change
  selects every crate; files outside any crate (docs, catalog, assets) select none. It then runs
  `cargo fmt -p <touched> -- --check`, `cargo clippy -p <chosen> --all-targets -- -D warnings` and
  `cargo test -p <chosen>` in the normal target folder (cargo's incremental cache is reused), each
  step with its wall time. Any clippy warning or error fails the run (`-D warnings`; the
  workspace is clean, and it also denies `unwrap_used`, `expect_used` and unsafe code): fix the
  lint, or add a narrowly scoped `#[allow(...)]` with a one-line reason. With nothing changed it says so and runs only the static checks. It
  never writes formatting. The repository is not rustfmt-formatted, so fmt can only be advisory:
  touched files that differ are WARN lines and do not fail the run. Load caps: `CARGO_BUILD_JOBS`
  if set, else about half the cores, for build jobs and test threads (`RUST_TEST_THREADS`
  overrides the latter), and below-normal priority on Windows. Its last line says it is not a
  substitute for `--full`: run `--full` once before review or hand-over.

## The Claude Code Stop hook

`.claude/settings.json` runs `cargo run --quiet --package evani-guide --target-dir target/guide --
check --hook` when Claude is about to stop (exec form, 300 s timeout). It reads the session
transcript, finds the files the session's Edit/Write calls touched and maps them to games (`crates/`,
`catalog/`, `assets/` and `Cargo.*` count for every game). No game touched: it does nothing. Errors:
it exits 2 with the fixes, which Claude Code hands back to the model to keep working. After three
blocks in one session it lets the session stop, so it can't trap an agent. It builds in its own
target folder and doesn't go through xtask, so it stays quick. Other agents run `cargo xtask check`
themselves, as AGENTS.md tells them.

## The live MCP server

`.mcp.json` starts `.evani/bin/evani-live-bridge mcp`, a prebuilt copy that `init-ai` and
`doctor --fix` build into `target/mcp` and copy there, with a stamp of its source hash.

Why: `.mcp.json` used to run `cargo run -p evani-live-bridge`. The bridge's sources change almost
every day, so a session start usually rebuilt it (40 to 150 s at two build jobs) while Claude Code
waits about 30 s for an MCP server to start: the `evani-live` CONNECT_TIMEOUT. The prebuilt binary
answers at once. `check` and `doctor` warn when it is older than its sources.

What the server tells an agent (its instructions and tool descriptions, plus line 2 of the tools
list in AGENTS.md): choose values with one `sweep_run` or `compare_ab` and apply the result in one
`param_set` or `batch`. Those runs try their values off-screen: the game's view holds its last
frame (with a small "measuring…" tag) and only what the agent applies shows, so the person watching
never sees the tries flick past (docs/LIVE_API.md 6.30).

A request that asks for several live changes at once ("turn the lights down, turn the blue map,
reverse the rotation") is the AI's to split, and speed is the point: it never makes the changes
one after another in one agent. It splits the request into independent atomic edits, opens an edit
transaction with `edit_begin` (passing that list), starts one sub-agent per edit in parallel with
no fixed cap (3 edits, 3 agents; 20 edits, 20 agents), and each agent calls `edit_stage` for its
own edit with its own note; then `edit_commit`. Each edit answers `applied`, `failed` (with the
reason; the others carry on) or `conflict`. On a conflict (two edits change the same thing, such as
"darker" and "brighter" on one light) neither stays applied and the AI asks the user which one
wins, then calls `edit_resolve`; it never chooses itself. The default mode is `stream` (each edit
shows as soon as its agent stages it); `together` shows them all on one frame at commit. Either can
be chosen per transaction (`mode`), and the default can be changed with the `live.edit.mode`
parameter (docs/LIVE_API.md 6.31).

What a checkout needs: commit `.mcp.json`, run `cargo xtask doctor --fix` once per checkout (and after
pulling bridge changes when it warns), and approve `evani-live` once in Claude Code (`/mcp`) or
Evani.App. The command path is relative because Claude Code starts it from the project folder and
doesn't expand `${CLAUDE_PROJECT_DIR}` in `.mcp.json` commands.

## Pictures for Evani.App's visual review

An agent that hands pictures to Evani.App's visual review (`request_review` with captures) writes the
picture notes (`visual-review.json`) with `node tools/studio/visual-review.mjs write --spec <spec.json>`,
never by hand: Evani.App reads each number only as a finite number or non-empty text, so `true`/`false`,
`null` and `""` are refused as "has no value" (the Distance fog review, 2026-11-11, was refused three
times for that). The tool computes sizes and SHA-256, records which capture path made each picture, and
checks the whole file by Evani.App's rules before writing it; Evani.App itself works out whether a picture
changed since the last round (its earlier-round fields are written only with `--legacy-fields`). Engine
scenes shot with `tools/studio/asset-shoot.mjs` get a backup automatically: an unusable browser screenshot
is retaken through the engine's own off-screen read-back (`capture.frame`) when the build has `live`, and
Evani.App's project capture hook (`.vibedeck/visual-capture.json` -> `tools/studio/review-backup.mjs`)
shoots the views again from the `capture-recipe.json` left beside them. How: docs/ASSET_STUDIO_GUIDE.md,
1.3 step 5c. The always-loaded block stays under its 8 KB cap, so it doesn't repeat this.

## Blocks for a game: the pinned recipe

When the owner pins blocks in Evani.App and asks for a game, the message carries `BEGIN GAME RECIPE` ...
`END GAME RECIPE` lines and the project holds `.evani/recipes/current.json`. That list is binding, and the
binding is in code, not only in words: the agent runs `cargo xtask commons recipe apply <recipe.json> <id>`
before any game code (it verifies each block is the approved version this engine holds and wires exactly those
blocks into the game and its `evani-commons.lock`), starts from exactly those blocks (a pinned version, not a pinned output), never a newer local one or
a stand-in, leaves a not-live block out and names it, never writes the lock by hand (only adds kit files to
`used_in`), and ends with Used / Not used and a reason for each; `cargo xtask check` fails on an unlisted block
or a hand-edited lock. The root block carries the short rule, a game's own `AGENTS.md` (`guide/app.md`) the
full one; the commands, the lock and the refusal codes: docs/EVANI_COMMONS.md "Pinned recipes".

## Evani.commons assets are recipes (2026-12-04)

An Evani.commons asset is a recipe: generator code and parameters, plus a reference. A project that uses one may tune
its parameters and adapt or extend its geometry and materials toward the project's own target; it is a reference that
makes building the geometry easier, not a fixed output to copy vertex- or pixel-exact, and nobody is expecting that.
The pinned recipe above fixes the version a game starts from, not the result it ships. Commons rounds themselves are
still judged against their own reference, so builders' and reviewers' checks are unchanged, and the close-up match
below is the matching rule against the consumer's own target. The one rule and the owner's words: DECISIONS.md
"Evani.commons assets are recipes, not exact copies"; the guide for projects that use Commons: docs/EVANI_COMMONS.md
"Using an asset in another project: a recipe". The always-loaded block holds one line of it.

## Close-up match: starting from Evani assets (2026-12-03)

The owner (2026-12-03), on Evani.commons designers that reused stock materials and handed in once the overall tone
looked acceptable: "Stop treating submit as done. Start from existing parts where they truly match, but within your
capabilities you must improve materials, geometry, or lighting until close-up crops align with the reference, then
submit", and that it is "a general rule when starting from Evani.dev or other evani assets". So, for any AI that
starts from Evani assets (library blocks, catalogue materials, kits, Evani.commons items, examples) to make something
that must look like a target reference (a reference picture, a sheet, a style picture):

1. **Reuse only what truly matches.** Keep an existing asset or material only where it matches the reference up close;
   close in overall tone is not a match. Say what you reused and why it matches.
2. **Compare close-ups.** Cut 3 to 5 close-up crops, the same region in the reference and in your render: the main
   materials and the most detailed part. `node tools/studio/closeup-crops.mjs crop --reference <ref> --picture <render>
   --boxes <boxes.json>` cuts each as one reference|render pair.
3. **Improve until they match.** While a crop differs, change materials, geometry or lighting (within the triangle and
   download budgets; never a viewer-only look), render again and compare again. Only then call it done.
4. **Say what still differs.** If it still differs after a real effort, stop, hand over, and list what differs crop by
   crop and why you stopped. Never loop forever.

Evani.commons rounds carry this as `round<N>-closeup.json` (written and checked by `closeup-crops.mjs`; a new round
without it is sent back): docs/ASSET_STUDIO_GUIDE.md "Close-up match before hand-in". The always-loaded block holds
the one-line rule (`tools/evani-guide/guide/AGENTS.md`, "Making a game"); the TMS and look-match skills ship with
Evani.App and carry the same rule there.

## Eval harness (stub)

Does the guidance make a one-shot "make me a game" request come out right? `guide/evals.toml` holds
short prompts written the way a person asks (a kart racer, a 2D platformer, an effects trap that
asks for modules the engine doesn't have, tuning an existing game), each with what a good result
looks like.

- `cargo xtask ai-eval --plan [--agent "<cmd>"]` prints, per prompt, the commands to make a fresh
  worktree, run `init-ai` there, run the agent with the prompt, score it and clean up.
- `cargo xtask ai-eval --score <dir> [--full]` runs the check on a finished worktree and reports
  JSON: the games the agent added, errors, warnings, pass or fail.

It never starts an agent itself: agent runs cost money and time, so a person starts them. Score
several runs per prompt, compare with and without the guidance (an `init-ai`-less worktree), and
keep the block only as long as it earns its place: the prior-art finding is that long or generic
context files make agents worse.
