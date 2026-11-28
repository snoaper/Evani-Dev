# Scene systems: staged scenes and their blocks

The owner (Chris, 2026-11-23): "i feel like we need a village scene and a city scene and a town scene. and a industrial scene a commercial, rural etc.. do not start them but we need these procedural systems also. also a fantasy scene like a castles etc.. and park scene and theme park scene etc.. race trac scene, space scene solar system scene, under water scene's maybe a few more critical ones ?", then "no i mean add them and build all the prompting but do not start the workshops".

So 25 scenes are **staged**: each one is a composite block with its whole tree down to leaves, every block it needs that the library lacks has its library entry, its framing and its prompting, and nothing has been started (no column, tree run, author or reviewer).

## Where they live, and why not in the live catalogue

- **`catalog/procedural/scene_systems.json`** holds them, in the live catalogue's own formats:
  - `library`: the new categories (`scenes`, `space`, `rides`, `marine`, each with its placeholder colour), the new assets by category (library.json entries, status `todo`, flag `prior-art-pending`), and `staging`: the subject-only framing (`alone`) that existing blocks get once a scene uses them (rule R9: a scene-class block inside a scene is shown alone).
  - `blocks`: `landscapes`, `needs`, `planned` and the words each block owns (`terms`), as in blocks.json; `scene_categories` adds `scenes`.
  - `ref_classes`: the `scenes` category's framing and subject, two new viewpoints (`free-flight` and `far-view`, for space and underwater, where there is no ground to stand on), each staged asset's framing (`views`, `view_frame`, `show`, `camera`, `time`, `staged`) and the reason for each two-view scene (`view_reasons`, which goes to `view_audit.confirmed` on promotion).
  - `drafts`: per block, what it is (`describe`), the review focus and its **spec lines** (the checkable lines the review holds it to).
  - `prompts`: written by the tool, per block: the reference prompt for Photoreal and for any other look (`{style}`), the subject and context lines, the review focus and lines, and the spec lines. Every prompt is `certified: false`: **a draft for the owner to certify**. Only his own click on Evani.app's item card certifies a prompt (docs/EVANI_COMMONS.md "Certified reference prompts"); no agent uploads or changes one.
- **Why not in library.json now**: the library's tests require every live asset to be built (`the_library_has_no_stand_ins_left`, `basic` or `done`), the tab, the engine's feature table and Evani.app's seed read only the live files, and a block in the tab could be started by a click. Staged, nothing can be started and nothing reaches the website.

## The checks

- `node tools/procedural/scene_systems.mjs [--check]`: lays the staged file over the live catalogue (`mergeStaged`) and runs the live rule code on the result: gen_blocks.mjs `checkBlocks` (every id, why and kind, no cycles) and block_rules.mjs `checkRules` (R1 to R11), then its own checks: no staged block repeats a live one (key or name), every staged block is reached from a staged scene, every staged block has its drafts, every framing field the reference classes need is there. Without `--check` it rewrites the prompt drafts; `--check` fails when they are stale. `--overview <file>` also writes the plain overview.
- `cargo xtask check` runs the same merge and rules in Rust (`tools/evani-guide/src/scene_systems.rs`, lines marked "staged scene systems").
- Tests: `node --test tools/procedural/scene_systems.test.mjs` (clean, every listed scene staged, nothing started, every scene promotes in turn into a clean catalogue, refusals) and `cargo test -p evani-guide scene_systems`.

## Starting a scene: promotion, one step

`node tools/procedural/scene_systems.mjs --promote scenes-<id> [--dry-run]` moves the scene and every staged block under it into library.json, blocks.json and ref_classes.json (its category, framing, subjects, viewpoints, view reasons and words), gives the existing blocks it uses their subject-only framing, and records it under `promoted`. It refuses when the result would break a rule. Then, in this order: `python -I tools/procedural/gen_library.py`, `node tools/procedural/gen_blocks.mjs`, `node tools/procedural/gen_ref_classes.mjs`. The moved assets are `todo`, so the library's tests stay red until each is built to `basic` (with its prior-art source), which is the start of that scene's build, not a step to take now. Before building any generator, the prior-art research (city layout, road networks and the like) comes first.

What promotion changes for blocks already in use: a reused road (dirt, gravel, cobbled, asphalt, concrete, pavements, railway track, boardwalk) or floating ice gets the subject-only framing, so its reference prompt changes from a player's view to the block alone. If its item already has a certified prompt and a locked picture on Evani.app, the owner decides there whether to certify the new wording.

## What Evani.App needs to show them (not done here)

The tab and Evani.app read only the live catalogue, so staged scenes are invisible until promoted. To list them for the owner without starting them, Evani.App would read `catalog/procedural/scene_systems.json` (its `blocks` trees and `prompts`) and show each scene as "staged, not started" in the Tree with its blocks marked new or existing, and offer one owner-only action that runs `--promote` for a scene. The engine-side camera for the two new viewpoints (`free-flight`, `far-view`) is needed in the shoot tools (tools/studio/scene-setup.mjs, tools/xtask/src/commons_setup.rs) before space, solar-system or underwater rounds can be captured.

The plain overview for the owner, each scene with its tree and prompt: `node tools/procedural/scene_systems.mjs --overview .evani/tmp/scene-systems/OVERVIEW.md`.
