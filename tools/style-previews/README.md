# Style previews: the style references and how a preview is redone

Each Evani art style WK01..WK24 has one preview picture on <https://evani.app/styles> (four game scenes in one 1600×900 picture). Since 2026-11-22 that picture is the style's **official style reference** (the owner: "the reverence style image is referenced when making images so that we continue to stay true to the original style and do not drift"). Everything made in a style uses it as its image reference and is checked against it: docs/ASSET_STUDIO_GUIDE.md "Style reference".

| File | What it does |
|---|---|
| `refs.mjs` | The catalogue copies: `catalog/styles/refs/<id>.webp` (byte-identical to `https://evani.app/style-gallery/img/<id>.webp`) and each style's `style_ref` in `kits/evani-kit-material-view/data/styles.json`. No arguments: check only. `--write --from <folder>`: copy `<folder>/<id>.webp` in and rewrite every `style_ref`. `cargo xtask check` runs the same check (`tools/evani-guide/src/style_refs.rs`). |
| `jobs.mjs` | One redo job per style (`[WK05 ...]` for some): the prompt the current previews were made with, the reference rule put first, and the style's current preview as `reference_images` / `template`. Refuses to write any job when a reference is missing or its hash is off. |
| `compose.py` | Splits a generated 2×2 grid into its four panels and lays them out (with real Evani.dev renders where a style has them), tagged "Style concept" or "Evani.dev render"; writes the 1600×900 picture and a 600 px thumbnail. |
| `data/extra.json`, `data/google-prompts.json` | The per-style extra wording and the Google AI Mode turns the current previews were made with. |

## Redoing a preview

1. `node tools/style-previews/jobs.mjs WK05` (writes `.evani/tmp/style-previews/jobs.json`).
2. Make the picture **with the job's reference image, always**:
   - OpenAI (the signed-in ChatGPT subscription): `generate_image { prompt: job.prompt, reference_images: job.reference_images }`;
   - Google AI Mode: `browser_make_image { style: job.google.style, template: job.google.template, request: job.google.request }`;
   - Evani Cloud (credits, the owner's approval first): `cloud_media_start { prompt: job.prompt, reference_images: job.reference_images, ... }`.
   A tool call without the job's reference image is not a redo of that style; a route that takes no image input is not used.
3. Compare the new grid with the current preview side by side (same palette, light, edges and stylisation); a redo that drifts is thrown away.
4. `python tools/style-previews/compose.py <plan.json> <out dir> WK05` (plan: `{"WK05": {"grid": "<new grid>"}}`), then the WebP web set and the gallery import as before (the style-previews hand-over to Evani.App).
5. After the import, `node tools/style-previews/refs.mjs --write --from <the import's web folder>` and commit the new `catalog/styles/refs/<id>.webp` with its `style_ref` in the same commit. Never put a picture there that is not the live one.

## Resetting a style

When the owner redefines a style (Voxel, WK08, reset to the Satoshi's Deep block standard on 2026-12-09: docs/VOXEL_STYLE.md), its old preview is retired as the image input: `node tools/style-previews/jobs.mjs WK08 --sources <picture> <picture>...` writes the job with the new style's own source pictures (for Voxel, Satoshi's Deep storyboard frames 01, 03, 08 and 15 in its `concept/level1/images/`) and a reset rule first. Its words come from the style's entry in `styles.json` and `data/extra.json`, already the new style's. Then steps 2 to 5 as above; step 3 compares with the source pictures, not the old preview. Until the new preview is live and copied in, Voxel reference pictures are still made from the old one.

Replacing a live preview on evani.app is publishing over live material: it goes through the owner as usual.
