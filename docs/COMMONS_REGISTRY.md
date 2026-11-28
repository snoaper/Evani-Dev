# The Commons generator registry: assessment and design

Evani.commons' catalogue is the one registry of procedural capabilities. This file assesses how Commons works today, says what already met the registry spec (2026-11-22, the owner's brief: a manifest per generator, a version lifecycle with lineage and rollback, standard discover / configure / execute / validate / reproduce interfaces a later Engram or RSI layer can use without a second registry), names the gaps and their root cause, and documents the smallest backward-compatible additions made. DECISIONS.md "One generator registry: the Commons catalogue" records the choices.

## 1. Commons as it is (the assessment)

| Part | Where | What it does |
|---|---|---|
| Catalogue | `catalog/procedural/library.json` (24 categories, 362 entries) | One entry per asset: `id`, `name`, `feature` (the library key and Cargo feature), `param_prefix`, `source` (link), `licence`, `status`, `path` (cpu/gpu), `styles`, `inspired_by`, and per asset `cargo`, `realism`, `staging`, `ref_class`, `notes`, `wraps`. `tools/procedural/gen_library.py` writes the crate's features, placeholders and `references.json` from it. |
| Building blocks | `catalog/procedural/blocks.json` | The typed DAG of what each item is made of (`needs`: layer / scatter / base links with params and a why); checked for cycles by `gen_blocks.mjs` and `blocks_tests.rs`; the engine copy `blocks_table.rs` drives composition (`compose`). |
| Generator trait | `crates/evani-procedural` | `ProcAsset` (`info`, `params() -> &[ParamSpec]`, `styles`, `generate(values, seed, style) -> Output`), `Registry` (what is compiled in), `ParamSpec` (number with default/min/max/step/unit, or colour), live params `procedural.<cat>.<asset>.*`, deterministic (seeded hashes, no clock, no rand). |
| Generators | `crates/evani-procedural-lib` | One Cargo feature per asset (`basic!` or a struct), so a game compiles only what its `evani.toml` lists. Output is the lightweight `Mesh`/`Part`; surfaced parts become an in-memory GLB (`surface::glb_given`). |
| Package (a version) | `tools/xtask/src/commons.rs` | `evani-commons/1`: the round's code diff against an engine commit, base copies, params, pictures, MIT licence, content hash; `based_on` names the published version it improves. Export, verify (path, code-safety, Cargo.toml and size rules), importable, import (3-way, all or nothing, `--check` undo), submission (trust v2). |
| Trust | `commons_trust.rs`, `tools/evani-commons-tab/trusted-models.js` | Certified = a trusted reviewer by the tab's own record of its helper, an independent score, the certified prompt and the locked reference. The owner's approval on Evani.app is the final gate. |
| Adoption record | `catalog/procedural/commons.json` (`evani-commons-adopted/1`) | `adopted`: one record per `asset@style`. `library build` reads it. |
| Counting | `examples/commons_stats.rs`, `commons stats` | The triangle count natively, with only that asset's feature. |
| Website | Evani.App (`platform/server`, the Evani.commons tab) | Versions, the published pointer, owner approval, the library build; since 2026-11-22 also the registry's state, lineage, records and rollback (section 8). |

**The pack / check / share flow.** A column round (author and independent reviewer) → `commons export` (certified only; preflight: paths, code rules, triangle budget, importable) → `commons submission` (Evani.App's check) → upload as pending approval → the owner approves on Evani.app → Evani.App's library builder imports the approved versions in order (`commons import --no-check`) and builds the library.

**Already met the spec:** catalogue entries with category, name, source link, licence and styles; a typed parameter schema per asset in code (type, default, min, max, step, unit) with no fixed list across categories; seeded determinism; explicit typed dependencies between generators (blocks.json) with cycle detection; lightweight geometry and GLB outputs; tiers as quality (mesh density); a content-hashed, immutable package with lineage (`based_on`); static code-safety rules and the path allowlist; per-asset build gating; the owner's approval as the publication control; reviewer identity from the tab's record, not a typed name.

## 2. The gaps and their root cause

1. **No machine-readable manifest.** The parameter schema lives only in code (`ParamSpec` consts behind each asset's feature), and the catalogue never carried it, so nothing outside a build of that asset could discover or check settings. Root cause: the catalogue is the planning list (it feeds build switches), and nothing joined it to the code's schema.
2. **No version lifecycle, lineage or rollback on the engine side.** `commons import` writes one record per `asset@style` and replaces it on the next import (`record_adoption`); the record has no parent and no state. Root cause: the engine side only needed "what this copy holds now" for the library build, and the history, live pointer and rollback were left to Evani.App and never built (STAGES.md Stage 4 note). The website half has since gone live (section 8).
3. **No standard interfaces.** Generating meant the live-param path (`Registry::generate_at` from a `ParamRegistry`), which clamps instead of refusing, and the only checks were the triangle count and `Output::is_valid`.
4. **Validation, AI scores and provenance not kept apart.** A package's `score` (an AI estimate) and its preflight numbers travel together; there was no per-version objective record, no visual-evaluation record and no execution provenance.
5. **Version compatibility between generators** was not expressed (blocks.json links have no version ranges).

## 3. What was added (minimal, backward compatible)

**The manifest: the catalogue entry, extended** (`evani-generator/1`; no new file type). An entry may carry an optional `generator` block; `cargo xtask commons registry manifest` assembles every entry into a full manifest:

| Field | From |
|---|---|
| `id`, `name`, `category`, `feature`, `param_prefix`, `path`, `styles`, `status` | the entry (unchanged) |
| `description` | `generator.description`, else `notes`, `realism.note` or `inspired_by` |
| `version` (semver) | `generator.version`, else implied by `status` (todo/placeholder 0.0.0, basic 0.1.0, done 1.0.0; `version_source: "status"`) |
| `source` | the entry's `source` link and licence, plus `generator.source.code` (the code files) |
| `params` (typed schema snapshot) and `schema_sha256` | `generator.params`, the code's schema as printed by `discover --live`; absent: `schema: "in-code"` |
| `constraints` | `generator.constraints`: `{expr, why}`, a sum of products compared (`grove * leaves + 2 * branches <= 9`) |
| `seed` | `generator.seed`, default the registry seed 0..9999, deterministic |
| `dependencies` | blocks.json `needs` (the links), plus `generator.dependencies.requires` (version ranges) and the entry's `cargo` / `wraps` |
| `outputs`, `quality`, `compat`, `validation`, `examples`, `performance` | the block, else defaults: parts or module; low/medium/high = the tiers' densities 0.45/0.7/1.0 and custom 0.1..2; engine `>=0.1.0`, API `evani-procedural/1`; the triangle budget of its kind and 0.1% degenerate triangles |

Code and metadata stay apart and linked: the code is `generator.source.code`, the metadata is the catalogue; the snapshot is held to the code by the generator's own test (`registry_tests.rs` for the oak) and by `commons registry discover --asset <key> --live`, and `schema_sha256` names the schema a version was made under. The block is metadata: `commons export`'s folded-round comparison leaves it out like the review record (`LIBRARY_RECORD_FIELDS`), so registering an asset never stops an earlier round from packing.

**The five interfaces** (`crates/evani-procedural/src/manifest.rs`, feature `manifest`, off by default; no game lists it, so no download changes):

- `discover(&Registry)` / `describe(&Registry, key)`: the code manifest (typed schema, seed first, styles, path, API).
- `configure(specs, given)`: refuses an unknown name, a wrong type, a non-finite value, a value outside its limits, a fraction for a whole-number setting, a colour outside 0..1; every problem at once. (`commons registry configure` adds the catalogue's constraints, with no build.)
- `execute(&Registry, key, &Values, style, density)`: exactly `Registry::generate_at`'s generation (tested equal).
- `check(&Output)`: the objective checks (counts, indices, finite values, degenerate triangles, normals, uvs, ground line, GLB written, mesh bytes).
- `fingerprint` / `compare` / `reproduce`: structural reproduction. **Tolerance `structural/1`**: the part count and every part's triangle, vertex and uv counts, material and surface exactly; bounds and centroid within 0.01% of the bounding diagonal; areas within 0.01%. Never exact bytes.

`examples/commons_registry.rs` exposes them per generator as one JSON line (`describe <key>`, `run <key> --params ... --repeat N`), built with only `--features manifest,<key>`.

**The version lifecycle, engine side** (the website derives its own state differently: section 8; beside the adoption record: `catalog/procedural/commons.json` `versions`; `adopted` and its format are unchanged and the library build still reads only `adopted`):

`draft → candidate → validated → published → deprecated`, per `asset@style`: `{ current, history: [ { id, parent, state, generator_version, content_hash, engine_commit, schema_sha256, checks[], visual[], provenance, transitions[] } ] }`.

- A candidate is a packed version (a content hash). A passing objective check validates it; a failing one keeps it a candidate (a validated version goes back to candidate).
- Publishing is an explicit step and only from validated; it moves `current` only when the version was built on the current one, so a stale version never replaces a newer good one. Nothing publishes by itself.
- A failed check never changes a published version or the pointer (it is flagged `recheck_failed` for the owner).
- `rollback`: the current version becomes deprecated and `current` moves to its nearest published ancestor (`--to-engine`: to the engine's own code). `--restore` also puts back the files it wrote, from the copies its import kept (`.evani/commons/registry/<item>/<id>/before/`), only when every file is still as the import wrote it; the adoption record follows the pointer.
- `commons import` records the adopted version as published and current, its parent the version it improves (`based_on`) or the one that was current, with each file's before and after SHA-256.

**Records, kept apart** (`.evani/commons/registry/<item>/<version>/`, each linked from its version by SHA-256; a record whose bytes changed is refused):

- `validation-<n>.json` (`evani-validation/1`): compile, schema, topology, degenerate triangles, normals, uvs, ground, triangle budget, rendering (path, surfaced parts, GLB), determinism within tolerance; generation time, counts, peak memory (the output meshes' bytes; the process peak is the sandbox runner's), the fingerprint and the run's settings and seed. Written by `commons registry run`.
- `visual-<n>.json` (`evani-visual-eval/1`): fixed camera views, lighting, picture hashes, render settings, params, seed and AI scores. An estimate: it carries no verdict and never changes a state.
- `provenance.json` (`evani-provenance/1`): task, params, seed, the execution record's hash and the model identities **as Evani.App recorded them** (`{src: tab | evani-app, thread, spec, model}`, the tab's `reviewerRec`/`authorRec`). A typed name is refused; a typed reviewer that differs from the record is kept only as a flagged note.

**Composition:** `commons registry graph [--item <key>]`: the catalogue's dependency graph (blocks.json links plus `requires` ranges), the first cycle with its path, every version conflict (a range a dependency's version doesn't meet, a range on a block with no version, two dependants' ranges no version meets, an engine range this engine doesn't meet, another generator interface) and an item's build order.

## 4. The worked example: the oak (`trees-oak-trees`)

The owner's default: an existing tree generator. The photoreal oak (`crates/evani-procedural-lib/src/oak.rs`) is fully registered in its catalogue entry: version 1.0.0, its nine settings (the code's schema, snapshot from `discover --live`), one measured constraint (`grove * 24500 + grove * branches * 2500 + grove * leaves * 19100 + grove * branches * leaves * 3750 <= 95000`: the High mesh under the 100,000-triangle object budget, fitted to the worst of seeds 1-6 over 48 settings), its dependencies (oak bark and leaf), parts and GLB outputs, quality profiles, its validation limits, three examples with exact counts (High 57,888 triangles, a gnarled Medium oak 35,448, Low 29,278) and its performance (16 ms, debug build).

**What validating it found:** 3-8% of the oak's triangles have no area (all in the wood: the tubes close to a point at each branch tip; none in the leaves; measured over 288 settings and seeds). Harmless to draw, but over the 0.1% default, so the oak's limit is declared at 8% with that note; tidying the tips is a job for its next Asset Studio round, not this one (it would change what the owner scored).

```text
cargo test -p evani-procedural-lib --features manifest,trees-oak-trees registry_tests   # discover → configure → execute → validate → reproduce
cargo xtask commons registry configure --asset trees-oak-trees --params '{"grove":2}'   # refused: the constraint
cargo xtask commons registry run --asset trees-oak-trees --quality medium              # the validation record
```

## 5. Security: catalogue code is untrusted

Generator code from a package is someone else's Rust, built and run on the adopter's PC. **This is not a sandbox**; these are the protections that already existed, now wired into the registry's execute step, and the design for the rest.

Wired in now:
- **Before a package lands:** `commons verify` (content hash, the path allowlist, text files only, no `build.rs`, lock file, new dependency or proc-macro crate, `Cargo.toml` features only, the denied-API rules on every added line: no `std::process`, `std::net`, `std::fs`, `std::env`, `unsafe`, `extern`, `include!` with `..`...), importable, certification, the owner's approval.
- **Before a generator runs:** its source files (`generator.source.code`) are read by the same denied-API rules (`commons::line_problem`) and refused on a hit; only that generator's feature is compiled; the source files' SHA-256 are recorded in the validation record (integrity: which code ran).
- **While it runs:** its own process, a time limit (`--timeout-s`, default 120 s; killed past it), an emptied environment (only the Windows system variables), a scratch working folder (`.evani/tmp/commons-registry/run`), no network or files needed by the interface (it prints one line).
- **Publication controls:** unchanged: certified only, the owner's approval on Evani.app, no automatic publish, nothing in this work uploads.

Designed, not built (the full sandbox, out of scope):
- Build in an isolated, offline container or VM with a vendored, hash-pinned dependency set (`cargo build --offline --locked`) and the procedural crates only; the compiled `commons_registry` runs as a WebAssembly module (the library is WebAssembly-clean: no GPU, no OS calls) under a host with fuel/epoch limits, a memory cap and no WASI filesystem or sockets, or natively inside a Windows job object (memory, CPU time, no child processes) under an AppContainer with no network and a read-only view of a copy of the tree.
- Measure the real process peak memory there (the record's `peak_memory` field is ready for it).
- Sign and hash-check the built artifact before it runs; keep the denied-API rules as the first gate, never the only one.

## 6. Hooks for later (documented, not built)

- **Visual evaluation:** `commons registry visual` stores a fixed-view set with its render settings and AI scores apart from validation.
- **AI selection / candidate comparison:** a version's `checks`, `visual` and `fingerprint` are comparable across candidates of one item; the lineage says which version each was built on.
- **Training-data export:** `provenance.json` + its validation record (settings, seed, model identities from Evani.App's record, the objective results) are one row per generated example; nothing is exported or trained here.
- **Engram / RSI:** link `evani-procedural` with `manifest` (in process) or call `cargo xtask commons registry ...` (JSON); the catalogue stays the one registry.

## 7. Tests

- `cargo test -p evani-procedural --features manifest manifest` (6): schema, refusals, execute equals the live path, profiles, objective checks, reproduction tolerance.
- `cargo test -p evani-procedural-lib --features manifest,trees-oak-trees registry_tests` (3): the oak end to end; only the oak is compiled.
- `cargo test -p evani-xtask commons` (the registry's tests and the existing Commons tests; no generator is built): all 362 entries read as valid manifests and only the oak is registered; the block is metadata for folded packs; refusals and constraints; a bad manifest's problems; semver; cycles with their path and the catalogue's none; version conflicts; the lifecycle (a failed candidate leaves the published version intact, nothing publishes by itself, a stale version can't replace a newer one, rollback); an import's history and a file-restoring rollback; model identities from the record only; the validation record and the structural comparison; and the round trip now records the history.

## 8. Website side (live)

Evani.App deployed the website half on 2026-11-22 at 13:09 UTC (Evani.App commit `98b9fabbd`). It differs from the proposal in `.evani/tmp/commons-registry/for-evani-app.md` (never committed, now historical); this section is what runs. The engine-side description above is unchanged and still right for a project's own `commons.json`.

**API** (all additive; old fields and old clients are unchanged):

| Route | What it does |
|---|---|
| `GET /v1/public/commons/<asset>/<style>/versions` | Each version gains `state`, `parent`, `is_current` and, when present, `generator_version`, `schema_sha256`, `recheck_failed_at`, `checks` and `estimate`. |
| `GET /v1/public/commons/<asset>/<style>/lineage` | The version's ancestry. |
| `GET /v1/public/commons/generators/<key>` | The stored manifest. A 404 means the schema lives in code; `trees-oak-trees` gives 404 today because the oak isn't published. |
| `POST /v1/harness/commons/<asset>/<style>/versions/<id>/records` | Body `{kind, body}`, `kind` one of `validation`, `visual`, `provenance` or `manifest`. Needs the new ability `send.registry`. |
| `POST /v1/harness/commons/admin/<asset>/<style>/rollback` | Owner only. Body `{why, to_engine?}`. |

**Where it differs from the proposal:**

- **No stored lifecycle column and no backfill.** A version's `state` is derived from its existing status plus its checks.
- **The live pointer stays the item's `published`**; there is no separate `current_version_id`.
- **No "Replace anyway".** The stricter stale-check rule stays: a version built on an older one than the live one is not approved over it.
- **Events are per-version transitions**, not a separate audit of pointer moves.
- A manifest arrives as a record (`kind: manifest`), not beside the submission.

**Review rules:**

- A maker's records are accepted only while the version is held. After the owner decides, the answer is 409 `decided`.
- A `visual` record's scorer must be the trust record's `reviewer_thread`, and it is stored as the recorded model; a typed name is kept only as a mismatch note.
- A `provenance` record's models always come from Evani.App's own record, never from the body.
- Visual records are estimates and never change a state.

**Nothing is sent automatically.** `evani_commons_submit` does not attach manifests or records yet, and the auto-send of better rounds is unchanged. The records exist so a later step can send them; today a maker or the harness posts them by hand.

## 9. Later steps for the owner

- **Publishing the oak to Evani.app** is outward and can't be undone: not done. When wanted, it goes the usual way (a certified round, the owner's approval).
- Make `evani_commons_submit` attach the manifest and the latest validation record (the routes are live, section 8; nothing sends them yet).
- Registering more generators: run `discover --live`, paste the schema into a `generator` block, add examples from `run`, and a test like the oak's.
