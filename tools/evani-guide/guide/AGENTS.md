# Evani.Dev: rules for AI coding agents

Evani.Dev uses Rust and WebGPU. Read linked docs before using APIs. Keep notes outside this `cargo xtask init-ai` block.

**Lightweight means modular.** Switch features on or off. Match the reference at full fidelity first. Use low-poly art only when requested or shown. Optimize later, preserving the look.

## Done means `cargo xtask check` is clean
- Before calling any task done, run `cargo xtask check` (MCP: `evani_check`). Fix every `ERROR` by the `fix:` line under it; rerun until it prints `evani check: clean`.
- Never weaken a check, delete a report or tag a geometry issue as intended to get clean.

## Work fast, check once
- `cargo xtask check --quick` runs the plain check, advisory fmt, strict clippy and tests on changes and dependents. Scan z-fighting with `cargo xtask geocheck <id> --zfight --report-only`.
- Quick modes never replace the full ones: run `cargo xtask check --full` (tests, ship build) once before review or hand-over, not after every edit.
- A game outside `apps/`: `--app-dir <its app folder>` for `<id>` (every game command).
- Never poll a log in a sleep loop; run long jobs in the background.

## Making a game

**Graphics first.** Search Evani.Dev before creating game visuals. Run `python3 graphics/library.py find <terms>` from the engine root and inspect the source. Adapt a match or generate what is missing. Return new assets, visual generators and improvements with AI provenance as described in graphics/README.md. Preserve earlier variants, licences and private or owner-managed sources.
- Start a new game with `cargo xtask new-game <id> [--look <look>]`; never copy folders by hand. Builds add the standard Evani loader; never copy it; opt out only by `[loader] use = "none"|"own"` (README "Loading screen").
- Only modules listed in `evani.toml` may ship. Gate each optional dependency (effects, physics, net, xr, live) behind its same-named Cargo feature. Ship builds omit dev-only `live`. For online games use `evani-net/sync` (docs/NET_SYNC.md).
- `[modules]` of `evani.toml`, off unless listed: `models = true` for `.glb` models, `anim = true` for skinned models (implies `models`), `ui = true` for sharp text (`[ui] fonts`, `TextStyle.font`, README "Sharp text"; the pixel font is render feature `text`) and box layout (docs/UI_LAYOUT.md). `nature = ["ocean"]` / `proc = ["sky"]`: evani-material-nature / -proc with those parts (README "evani.toml"); catalogue materials: `[materials] recipes`/`conditions` (README "Materials"; `convert --materials <map.json>` writes a model's blocks). With `models`, tiers carry `max_texture_memory` (MB, `assets/tiers/*.json`).
- Draw models through handles: `models.handle("<id>")` returns at once; draw a placeholder while `models.resolve(h)` is `None`. A tier draws `<id>.<tier>.glb` if present, else `<id>.glb`. Models are render-only: gameplay data (anchors, sizes, collision) comes from kit data or the `boot` group. Variants (`Variant`, `draw_with`, `anchor_frame`): docs/CONTENT.md. After changing `assets/models/`, run `cargo xtask manifest <id>` (writes `stream.json`; `[stream] boot` is what the title waits for); check errors on a stale one. `cargo xtask netlog <id> --tier low,ultra` shows per-tier downloads.
- Genres, looks, effects, tiers and physics come from `catalog/*.json`: a look from the genre's `compatible_looks`, its physics, and effects that fit the look's style. Never contradict the catalog; if it lacks something, say so.
- Every playground (`[playground]`) has free roam: `free_roam = true`, `KitPlugin::free_roam` returns true and drops goals, timer, lives and fail state under `PlayMode::FreeRoam`, a test calls `play::free_roam_test`. The 10 MB cap is games-only (`build --ship`). docs/PLAYGROUNDS.md. Scenes fly free, no character (docs/SCENES.md).
- Procedural assets: docs/PROCEDURAL.md. A game recipe (`BEGIN GAME RECIPE` or `.evani/recipes/current.json`) is a hard list: run `cargo xtask commons recipe apply` first; never a stand-in or a newer local block; never hand-write `evani-commons.lock` (docs/EVANI_COMMONS.md "Pinned recipes").
- Games must play on phones and tablets. If play needs keys, the kit turns on evani-core's `touch` feature and declares `kit.touch_controls(TouchLayout::new()...)`: each button or stick names an action the keys already drive (no separate touch path), plus `.pause("pause")`. README "Touch controls".
- 3D is a build-time option: a kit that draws 3D turns on evani-render's `forward` feature, a 2D kit leaves it off; check flags a mismatch. README "Render".
- Own GPU passes (haze, LUTs): `game_pass::add` (render `game-passes`); a kit test calls `game_pass::check`. docs/GAME_PASSES.md.
?tools/evani-convert/Cargo.toml - Models go in through `cargo xtask convert <file.glb|.gltf|.blend|<name>.<tier>.glb> [--id <id>]` (tier LODs, ASTC/BC7, size report), never hand-packed; check errors on a model the engine would refuse. docs/MODEL_FORMAT.md.
?tools/blender/rig_check.py - Rigged characters pass `tools/blender/rig_check.py`. docs/stage3/source-models.md.
- Gameplay lives in the kit crate (`KitPlugin`), art in `looks/evani-look-<look>` (`LookPlugin`); a kit never depends on a specific look.
- Every value worth tuning is a registered parameter named `kit.<id>.<name>` (lowercase, dot-separated, `_` for `-`); levels and tuning live in JSON data.
- The simulation is deterministic: fixed 60 Hz step and the seeded `Pcg32` resource. No `rand` crate and no wall-clock time in gameplay.
- WebGPU only: never add a WebGL or canvas fallback. No `unwrap`/`expect` outside tests (clippy denies them).
- New dependencies are pinned exactly (`=x.y.z`) with a one-line reason in `DECISIONS.md`.
- All content is original. Reference games are for mechanics only.
- Reuse Evani assets that fit the target. Compare 3-5 close-up crops. Refine geometry, materials or light to match and report remaining gaps (docs/AI_GUIDANCE.md). Adapt Commons recipes to the target. A pin fixes the source version only (DECISIONS.md).
- Blocks are built to a default seed; a game may re-seed one (docs/PROCEDURAL.md "Seeds"); never hard-code a seed.
- Licence: Evani.Dev is MIT (root `LICENSE`); games are their makers' (`new-game` writes its MIT `LICENSE`; `build --ship` adds `ENGINE-LICENSE.txt`). docs/LICENSING.md.

## Tools, in the order to use them
1. `cargo xtask check` / MCP `evani_check`: the gate above.
2. Live tuning, MCP server `evani-live`: start with `cargo xtask live --game <id>`, call `live_status` and `schema_get`, choose values with one `sweep_run` or `compare_ab`, apply them in one `param_set` or `batch`, look with `capture_frame`. Several live changes: `edit_begin` with the atomic edits, one parallel sub-agent per edit (`edit_stage`), then `edit_commit`; on a `conflict` the user picks the winner (`edit_resolve`). `bake_export` only when asked, `dry_run` first. docs/LIVE_API.md 6.31 and 11.
?docs/LOOP_API.md 3. Evani Loop (`loop_*` MCP tools): fast sim runs, time control, repro bundles for gameplay bugs. docs/LOOP_API.md.
4. Live code swap: `cargo xtask dev --hot <id>` swaps saved Rust changes into the running game. docs/LIVE_API.md 10.4.
5. Geometry check: `cargo xtask geocheck <id>` (kit adapters: docs/GEOCHECK.md). Every untagged issue is a bug; live `debug_geometry` paints them.
6. Look guard: `look_status`, then `look_check` before a bake; a flagged bake is refused until the project owner approves it. You may propose (`look_limits_propose`, `look_baseline_propose`), never approve or edit a look's `guard/` files. docs/LIVE_API.md 15.
7. Ship guard: `cargo xtask build <id> --ship` fails if dev-only code is in the download and prints size per module. `cargo xtask publish-evani-app <id>` (alias `publish`) packs it for Evani.app, never uploads. docs/PUBLISHING.md.
8. Review card and critic (kits): `cargo xtask review <id>`, then `cargo xtask critic <id>`; docs/KIT_PROCESS.md.
9. Motion stutter, before/after: `cargo xtask smoothness <id>`; docs/SMOOTHNESS.md.

## When something is off
- `evani-live` tools missing or not connecting: run `cargo xtask doctor --fix`, then reconnect (`/mcp` in Claude Code).
- A live tool answers `paused`: the Evani.dev tab is hidden or covered; ask the user to show it, retry.
- This block or a file that points to it is out of date: `cargo xtask doctor --fix`.

## Docs for this engine version
README.md (architecture, `evani.toml`, adding things), docs/SPEC-M1.md, LIVE_API.md, KIT_PROCESS.md, GEOCHECK.md, AI_GUIDANCE.md, DECISIONS.md, catalog/.
