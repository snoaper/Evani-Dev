<!-- BEGIN:evani-folder-rules engine=0.1.0 sha=07c47a8bb50b40f1 (managed by `cargo xtask init-ai`; edits inside are replaced) -->
# Game `pixelhd-fixture`

The engine rules and tools are in the AGENTS.md at the repository root; paths below are from there.

- `apps/pixelhd-fixture/evani.toml` is this game's module list. Change an effect or module there and in this crate's `[features]` together, with the same names; `default` mirrors the list so `trunk serve` matches the real build.
- Gameplay belongs in the game's kit crate (`kit = ...` in `evani.toml`), not in `src/`; `src/` only assembles the `App`.
- Run it: `cargo xtask live --game pixelhd-fixture`. Check it: `cargo xtask check --app pixelhd-fixture` (add `--full` before hand-over). Ship it: `cargo xtask build pixelhd-fixture --ship`.
- `[playground]` marks a game for the Evani.app library. A playground must support free roam (`free_roam = true`, the kit's declaration and its free-roam test); `check` and `build --ship` refuse it otherwise (docs/PLAYGROUNDS.md). A game's whole ship folder must also stay under 10 MB uncompressed; `build --ship` prints the total and fails over it. The 10 MB download cap applies only to games (and playgrounds, which are game examples); the library, Scenes, viewers and tools have no size cap.
- A game recipe (the owner's pinned blocks: `BEGIN GAME RECIPE` ... `END GAME RECIPE` lines in a message, or `.evani/recipes/current.json`) is a hard list. Before any game code run `cargo xtask commons recipe apply <recipe.json> pixelhd-fixture`: it checks each block is the version approved on evani.app and wires exactly those blocks (and a composite's parts) into `evani.toml`, the features and `evani-commons.lock`. Build with exactly those blocks at the version shown, never a newer local one and never a stand-in. A block not live yet is left out and named: tell the owner, never replace it. A refusal stops the job: report its words. Never hand-write or regenerate `evani-commons.lock`; only add the kit files that use a block to its `used_in`. End with Used / Not used and a reason for each. `cargo xtask check` verifies the lock (docs/EVANI_COMMONS.md "Pinned recipes").
- `[review] try` says what a person should try; `[review] moments` names the signature moments the kit can stage for captures (docs/KIT_PROCESS.md step 6).
<!-- END:evani-folder-rules -->
