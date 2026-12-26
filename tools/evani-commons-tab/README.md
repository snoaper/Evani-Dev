# Commons files used by the engine

The public engine uses the Commons reviewer list, catalogue, prompt builder
and launch limits. This folder contains the files those tools read. The
desktop user interface and its reference pictures stay in Evani.App.

The unmodified scripts `as1.js`, `as2.js`, `data.js`, `evani-styles.js`,
`preflight.js`, `refclass.js` and `trusted-models.js` come from
[Evani.App Community 1.5.217](https://github.com/snoaper/Evani.App-Community/tree/94df53ba3e726060116442f5927edf2413d671fc/resources/builtin-tabs/evani-commons)
under the [MIT license](LICENSE). Keep the reviewer list in one place.
The engine needs no desktop checkout or network connection to read it.

The other four scripts come from this engine's catalogues. Run these checks
from the repository root. Omit `--check` to regenerate the corresponding files.

```sh
node tools/mechanics/gen-mechdata.mjs --check
node tools/procedural/gen_blocks.mjs --check
node tools/procedural/gen_ref_classes.mjs --check
node tools/procedural/gen_whereused.mjs --check
```

## Verifying references

The public engine omits the material viewer's original reference pictures.
`apps/material-view/assets/proc-refs/index.json` records the SHA-256 and
shot dimensions from each official photoreal card. The 25 scene cards in
`tools/studio/commons-tab-test/fixtures/live-scene-items.json` match the
locked picture IDs in `catalog/procedural/ref_classes.json`. The workspace
suite checks these records offline. A local picture always takes precedence.

For the seed and picture replacement tests, run the following command.

```sh
node --test tools/procedural/*.test.mjs tools/mechanics/*.test.mjs tools/studio/*.test.mjs
```

Those two tests use a temporary project and the original images. They read
local or archived pictures first, fetch any missing ones from the public
Commons API and verify the bytes against the recorded hashes. Verified
downloads are cached under `.evani/tmp/reference-fixtures`. To include the
three optional cross-checks against Evani.App, set `EVANI_APP_DIR` to a
local Evani.App Community checkout before running the command.
