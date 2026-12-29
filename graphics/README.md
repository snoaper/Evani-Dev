# Lexi-assets graphics library

[Browse the collection](COLLECTION.md) · [GLB meshes](library/grass/meshes) · [PNG textures](library/city/textures)

Start with a search. Anyone can suggest a subject, contribute AI output or adapt a generator. Keep earlier versions available when a variation serves a different game. There is no score, ranking, reference match or aesthetic review for library admission.

## Find something to use

Run these commands from the engine root with Python 3.9 or newer.

```sh
python3 graphics/library.py find grass
python3 graphics/library.py find ocean wgsl
python3 graphics/library.py find road --public
```

Search matches all terms in each row, ignoring case. Shared files live in [library](library). Engine references include [procedural sources](../crates/evani-procedural-lib), [materials](../catalog/materials) and [Studio assets](../catalog/assets). Check catalogue status before reuse. Planned entries and placeholders may lack finished art. Existing catalogues and local references retain their own provenance.

Try [field.mjs](library/surfaces/field.mjs) for tileable road asphalt, grass, ocean, brick or soil. It returns RGBA bytes and floating-point heights. Use the game's seed and upload only the maps you need.

```js
import { field } from './graphics/library/surfaces/field.mjs'
const { albedo, height } = field('asphalt', worldSeed, 512)
```

## Add or improve an asset

1. Search for a fit. If one is missing, generate it with AI. Keep the original output and generation record. Include source generators, shaders, models, textures, animation, UI, effects and scene components where you have distribution rights.
2. Use a descriptive family and filename. For example, `python3 graphics/library.py add ./paving.wgsl streets/paving.wgsl` copies a new file without overwriting existing work. For a variant choose another name. Document inputs, dependencies and credits alongside the library guide. Keep restricted content private.
3. Supply an AI recorder receipt for each new or changed file. Open a pull request with the files and receipts. Anyone can propose an addition. For an unregistered tool, provide an independently verifiable generation record to a trusted recorder or ask for regeneration from a non-sensitive brief. Never post session logs, keys or private prompts. Existing Commons scoring is separate.
4. Stage the files and run `python3 graphics/origin.py "$(git write-tree)"`. For a completed commit run `python3 graphics/origin.py HEAD`. Remove obsolete receipts when replacing a file. Only the selected resources belong in a game's build.

## What a receipt proves

An authorized recorder signs a statement over the exact library path and SHA-256 digest with OpenSSH under the namespace `evani-ai-output-v1`. [origin.py](origin.py) verifies every Git blob in the collection using [recorders](recorders). CI reads keys and verifier from the base branch. A changed file, missing signature or unrecognized signing key fails verification. The check never runs submitted generators.

The trust boundary is the recorder. Its signature attests to an observed AI output. It cannot establish independent model-provider authorship or rule out copied inputs. A file label, commit author or contributor-supplied log alone is insufficient. Protect signing keys and only use records from your own controlled generator session. Rotate a compromised key and re-establish provenance for affected entries.

The included recorder supports literal text emitted by Codex in an exec tool call using a quoted ASSET heredoc. On the recorder machine, run `python3 -B graphics/record.py graphics/library/family/file SESSION_JSONL PRIVATE_KEY` with the original local log. Other formats need a trusted recorder that can witness the exact output bytes. The verifier accepts any file format.

## Local discovery

Create a Git-ignored `.evani/graphics/roots.json` mapping project labels to absolute source directories. Run `python3 graphics/library.py refresh` after changes. The local index includes file paths and possible source code, so expect nonvisual matches and duplicate worktrees. It skips hidden directories, dependencies, common build directories and symbolic links. It does not unpack archives or execute code. Use `--public` to omit machine-local collections and references from results. Keep private games, evidence, uncertain rights and unverified history out of the shared collection.
