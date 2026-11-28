# Building-block trees: the audit of 2026-11-13, before and after

Written by `tools/procedural/audit/tree_audit_2026_11_13.mjs` (the record of the changes; do not edit by hand). The rules are in `catalog/procedural/blocks.json` (`rules`), DECISIONS.md "Building-block trees: decomposition rules" and docs/ASSET_STUDIO_GUIDE.md "Building blocks". A block in brackets lists what it is made of.

## Every scene

### Flat terrain (outdoor)

- Before: Turf (Short grass, Soil, dark loam); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- After: Turf (Short grass, Soil, dark loam); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- No change to its structure: it already met the rules.

### Rolling hills (outdoor)

- Before: Turf (Short grass, Soil, dark loam); Stony soil scar (Soil, dark loam, Medium rocks); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- After: Turf (Short grass, Soil, dark loam); Stony soil scar (Soil, dark loam, Medium rocks); Hedgerows; Oak trees (Bark, oak, Leaves, oak); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Added: Hedgerows and Oak trees added (scattered). Why: its approved target picture and wording show hedgerows and trees, and a description may only name what the tree lists (R10); both are shared blocks that Rivers already uses.
- Inside its block Medium rocks: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).

### Mountains (outdoor)

- Before: Medium rocks (Pebbles); Scree slopes (Medium rocks); Dense forest clusters (Pine trees); Alpine meadow (Short grass, Shrubs, Moss patches); Snow, fresh powder; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- After: Medium rocks; Scree slopes (Medium rocks); Dense forest clusters (Pine trees); Alpine meadow (Short grass, Shrubs, Moss patches); Snow, fresh powder; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Inside its block Medium rocks: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).

### Mountain ranges (outdoor)

- Before: Mountains (Medium rocks, Scree slopes, Dense forest clusters, Alpine meadow, Snow, fresh powder, Dynamic sky dome, Distance fog); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- After: Mountains (Medium rocks, Scree slopes, Dense forest clusters, Alpine meadow, Snow, fresh powder, Dynamic sky dome, Distance fog); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Inside its block Medium rocks: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).

### Valleys (outdoor)

- Before: Streams (Riverbank, Rounded river rocks, Dynamic sky dome); Meadow (Long grass, Wildflowers); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- After: Streams (Riverbank, Rounded river rocks, Dynamic sky dome, Distance fog); Meadow (Long grass, Wildflowers); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Inside its block Rounded river rocks: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).
- Inside its block Streams: added: Distance fog added as its own part. Why: R6: every outdoor scene is built the same way, with the one shared sky and the one shared haze.

### Canyons (outdoor)

- Before: Sandstone, red; Scree slopes (Medium rocks); Medium rocks (Pebbles); Dry wash (Sand, desert dune, Pebbles); Shrubs; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- After: Sandstone, red; Scree slopes (Medium rocks); Medium rocks; Dry wash (Sand, desert dune, Pebbles); Shrubs; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Inside its block Medium rocks: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).

### Cliffs (outdoor)

- Before: Rock walls; Scree slopes (Medium rocks); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs)
- After: Rock walls; Scree slopes (Medium rocks); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Added: Distance fog added as its own part. Why: R6: every outdoor scene is built the same way, with the one shared sky and the one shared haze.
- Inside its block Medium rocks: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).

### Plateaus (outdoor)

- Before: Rock walls; Flat terrain (Turf, Dynamic sky dome, Distance fog); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- After: Rock walls; Flat terrain (Turf, Dynamic sky dome, Distance fog); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- No change to its structure: it already met the rules.

### Craters (outdoor)

- Before: Barren ground (Packed dirt, Small stones); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs)
- After: Barren ground (Packed dirt, Small stones); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Added: Distance fog added as its own part. Why: R6: every outdoor scene is built the same way, with the one shared sky and the one shared haze.

### Sand dunes (outdoor)

- Before: Sand, desert dune; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- After: Sand, desert dune; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- No change to its structure: it already met the rules.

### Beaches (outdoor)

- Before: Sand, beach; Oceans (Ocean waves, Wave foam, Dynamic sky dome, Distance fog); Wave foam; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs)
- After: Sand, beach; Oceans (Ocean waves, Wave foam, Dynamic sky dome, Distance fog); Wave foam; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Added: Distance fog added as its own part. Why: R6: every outdoor scene is built the same way, with the one shared sky and the one shared haze.

### Islands (outdoor)

- Before: Beaches (Sand, beach, Oceans, Wave foam, Dynamic sky dome); Oceans (Ocean waves, Wave foam, Dynamic sky dome, Distance fog); Tree canopies; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- After: Beaches (Sand, beach, Oceans, Wave foam, Dynamic sky dome, Distance fog); Oceans (Ocean waves, Wave foam, Dynamic sky dome, Distance fog); Tree canopies; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Inside its block Beaches: added: Distance fog added as its own part. Why: R6: every outdoor scene is built the same way, with the one shared sky and the one shared haze.

### Caves (enclosed)

- Before: Limestone; Jagged rock formations (Pebbles); Cave floor (Packed dirt, Small stones)
- After: Limestone; Jagged rock formations; Barren ground (Packed dirt, Small stones)
- Merged: Cave floor merged into Barren ground (the cave now uses Barren ground, laid on its flat floor). Why: both were packed dirt with small stones: two mixes with the same parts are one shared block (R4, R5).
- Inside its block Jagged rock formations: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).

### Ravines (outdoor)

- Before: Rock walls; Streams (Riverbank, Rounded river rocks, Dynamic sky dome); Shrubs; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs)
- After: Rock walls; Streams (Riverbank, Rounded river rocks, Dynamic sky dome, Distance fog); Shrubs; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Added: Distance fog added as its own part. Why: R6: every outdoor scene is built the same way, with the one shared sky and the one shared haze.
- Inside its block Rounded river rocks: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).
- Inside its block Streams: added: Distance fog added as its own part. Why: R6: every outdoor scene is built the same way, with the one shared sky and the one shared haze.

### Terraced landscapes (outdoor)

- Before: Walls; Crop rows; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- After: Walls; Crop rows; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- No change to its structure: it already met the rules.

### Oceans (outdoor)

- Before: Ocean waves; Wave foam; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- After: Ocean waves; Wave foam; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- No change to its structure: it already met the rules.

### Lakes (outdoor)

- Before: Lakeshore (Rounded river rocks, Long grass); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- After: Lakeshore (Rounded river rocks, Long grass); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Inside its block Rounded river rocks: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).

### Ponds (outdoor)

- Before: Lakeshore (Rounded river rocks, Long grass); Reeds; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs)
- After: Lakeshore (Rounded river rocks, Long grass); Reeds; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Added: Distance fog added as its own part. Why: R6: every outdoor scene is built the same way, with the one shared sky and the one shared haze.
- Inside its block Rounded river rocks: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).

### Rivers (outdoor)

- Before: Riverbank (Riverbank mud, Long grass); Gravel bar (River sand, Pebbles); Rounded river rocks (Pebbles); Oak trees (Bark, oak, Leaves, oak); Hedgerows; Meadow (Long grass, Wildflowers); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- After: Riverbank (Riverbank mud, Long grass); Gravel bar (River sand, Pebbles); Rounded river rocks; Oak trees (Bark, oak, Leaves, oak); Hedgerows; Meadow (Long grass, Wildflowers); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Inside its block Rounded river rocks: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).

### Streams (outdoor)

- Before: Riverbank (Riverbank mud, Long grass); Rounded river rocks (Pebbles); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs)
- After: Riverbank (Riverbank mud, Long grass); Rounded river rocks; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Added: Distance fog added as its own part. Why: R6: every outdoor scene is built the same way, with the one shared sky and the one shared haze.
- Inside its block Rounded river rocks: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).

### Waterfalls (outdoor)

- Before: Rock walls; Water splashes; Rounded river rocks (Pebbles)
- After: Rock walls; Water splashes; Rounded river rocks; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Added: Dynamic sky dome added as its own part. Why: R6: every outdoor scene is built the same way, with the one shared sky and the one shared haze.
- Added: Distance fog added as its own part. Why: R6: every outdoor scene is built the same way, with the one shared sky and the one shared haze.
- Inside its block Rounded river rocks: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).

### Rapids (outdoor)

- Before: Rounded river rocks (Pebbles); Wave foam; Riverbank (Riverbank mud, Long grass); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs)
- After: Rounded river rocks; Wave foam; Riverbank (Riverbank mud, Long grass); Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Added: Distance fog added as its own part. Why: R6: every outdoor scene is built the same way, with the one shared sky and the one shared haze.
- Inside its block Rounded river rocks: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).

### Shorelines (outdoor)

- Before: Sand, beach; Dune grass (Long grass, Sand, beach); Medium rocks (Pebbles); Pebbles; Wave foam; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs)
- After: Sand, beach; Dune grass (Long grass, Sand, beach); Medium rocks; Pebbles; Wave foam; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Added: Distance fog added as its own part. Why: R6: every outdoor scene is built the same way, with the one shared sky and the one shared haze.
- Inside its block Medium rocks: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).

### Tidal pools (outdoor)

- Before: Medium rocks (Pebbles); Tidal mudflat; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs)
- After: Medium rocks; Tidal mudflat; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- Added: Distance fog added as its own part. Why: R6: every outdoor scene is built the same way, with the one shared sky and the one shared haze.
- Inside its block Medium rocks: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).

### Marshes (outdoor)

- Before: Marsh ground (Swamp mud, Marsh grass); Reeds; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- After: Marsh ground (Swamp mud, Marsh grass); Reeds; Dynamic sky dome (Volumetric-looking clouds, Sun and moon discs); Distance fog
- No change to its structure: it already met the rules.

## Shared blocks that changed

- **Medium rocks**: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).
- **Rounded river rocks**: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).
- **Jagged rock formations**: removed link: Pebbles is no longer a required block of it; it is a bottom-level block now. Why: a boulder is not made of pebbles: "prove the stone small first" is an order of work, not a part (R2: only a material can be a surface).

<!-- audit:targets -->
## Mixes (the blocks the tab called "planned"): before and after

A mix is a named, reusable mix of ground parts laid together. It has no generator of its own: since tab 1.5.71 it is built as an assembly of its finished parts, in its own Mix column (rules R4 and R11; docs/ASSET_STUDIO_GUIDE.md "Mixes: built as an assembly"). Until then it read as built when its parts were, which left nothing ever built for it. Before the audit each one read "planned · not started" for ever, the whole-tree run showed it "blocked: can't be built", and a tree with one could never count as built. All eleven are kept as mixes; none became a catalogue item and none was flattened into its scenes (DECISIONS.md says why).

| Mix | Laid from | Used by | Before | After |
|---|---|---|---|---|
| Turf | Short grass, Soil, dark loam | Flat terrain, Rolling hills | "planned", never built | a mix: built when its two parts are |
| Stony soil scar | Soil, dark loam, Medium rocks | Rolling hills | "planned", never built | a mix: built when its two parts are |
| Alpine meadow | Short grass, Shrubs, Moss patches | Mountains | "planned", never built | a mix: built when its three parts are |
| Meadow | Long grass, Wildflowers | Valleys, Rivers | "planned", never built | a mix: built when its two parts are |
| Dry wash | Sand, desert dune, Pebbles | Canyons | "planned", never built | a mix: built when its two parts are |
| Barren ground | Packed dirt, Small stones | Craters, Caves | "planned", never built | a mix: built when its two parts are; now also the cave's floor |
| Riverbank | Riverbank mud, Long grass | Rivers, Streams, Rapids | "planned", never built | a mix: built when its two parts are |
| Gravel bar | River sand, Pebbles | Rivers | "planned", never built | a mix: built when its two parts are |
| Lakeshore | Rounded river rocks, Long grass | Lakes, Ponds | "planned", never built | a mix: built when its two parts are |
| Dune grass | Long grass, Sand, beach | Shorelines | "planned", never built | a mix: built when its two parts are |
| Marsh ground | Swamp mud, Marsh grass | Marshes | "planned", never built | a mix: built when its two parts are |
| Cave floor | Packed dirt, Small stones | Caves | "planned", never built | removed: merged into Barren ground (the same parts; it had no column, rounds or picture, so nothing was archived) |

## Target pictures: what changed, and what waits for the owner

Eleven blocks inside a scene are now shown alone (rule R9). Their target descriptions changed in the catalogue; no picture was made, replaced or sent. A stored picture made from the old wording is flagged "needs new reference" in the tab; that flag never pauses a column.

### Needs the owner's decision: replace the locked target

A locked target is never replaced by an agent, and nothing on Evani.app was touched. Each line says what the locked picture shows (looked at on 2026-11-13, `apps/material-view/assets/proc-refs/`), why it breaks the rule or does not, and the recommendation. The corrected prompt is what the tab builds from `ref_classes.json`; print any of them with `node tools/studio/commons-tab-test/attribute-staging.mjs --show "<category id>|<name>"`.

- **Short grass** (column 68; the block this audit started from). The locked picture is a field under a sky that fills its top third, with tree lines, bushes, weeds and bare soil patches. It breaks R9 and R10: the grass is not the only subject. **Recommended: replace. The owner approved it on 2026-11-13; the new picture is made and staged, not active yet (below, "Replacing the two locked targets").** Corrected prompt (`--show "vegetation|Short grass"`): "Photo of Short grass (Grass, plants and ground vegetation) shown alone, as the only subject of the picture: a level field of short grass and nothing else: along the bottom edge single blades about 2 m from the player's feet, each blade readable; in the middle of the frame the grass 5 to 15 m away as fine clumps and tufts with soft lighter and darker patches; along the top edge the same grass about 50 m away as one even green texture. Camera at a standing player's eye height (1.7 m), pitched down about 20 degrees, 60 degree horizontal field of view; the camera looks down at the ground ahead, so the short grass fills the frame from about 2 m in front of the player's feet along the bottom edge to about 50 m away along the top edge; the horizon and the sky are above the top of the frame and never in the picture. Mid-morning sun from one side, soft shadows between the blades. Nothing else is in the picture: no sky, no horizon, no skyline, no clouds, no trees, no bushes, no hedges, no hills, no rocks, no flowers, no weeds, no bare patches of soil, no paths, no fences, no buildings, no people, no animals, no text. Photoreal reference for a 3D game's procedural short grass, subject-only framing."
- **Scree slopes** (its item is on Evani.app). The locked picture is a scree slope with sky, far peaks, a cliff, snow patches and tufts of grass in about a third of the frame. It breaks R9 and R10. **Recommended: replace. The owner approved it on 2026-11-13; the new picture is made and staged, not active yet (below).** Corrected prompt (`--show "rocks|Scree slopes"`): "Photo of Scree slopes (Rocks, minerals and geology) shown alone, as the only subject of the picture: a scree slope and nothing else: a steep, even slope of loose, angular broken rock lying at its angle of rest; along the bottom edge single blocks and plates about 2 m away with sharp edges, flat fracture faces and dark gaps between them; in the middle of the frame the scree 5 to 15 m away sorted into bands of larger and smaller stones; along the top edge the same slope about 40 m away as one rough grey texture. Camera at a standing player's eye height (1.7 m), pitched down about 20 degrees, looking across the slope, 60 degree horizontal field of view; the camera stands on the slope and looks across and down it, so the scree fills the frame from about 2 m away along the bottom edge to about 40 m away along the top edge; the skyline and the sky are above the top of the frame and never in the picture. Mid-morning sun from one side, hard shadows in the gaps. Nothing else is in the picture: no sky, no skyline, no peaks, no cliffs, no grass, no moss, no plants, no snow, no water, no people, no animals, no text. Photoreal reference for a 3D game's procedural scree slopes, subject-only framing."
- **Sun and moon discs** (column 73; its round 1 scored 4.5). The locked picture is already the sky filling the frame over a thin dark strip, with the sun low and a thin crescent moon; only a far tree line and the strip's texture differ from the corrected wording. **Recommended: keep the locked picture**; the corrected prompt (`--show "sky|Sun and moon discs"`) is there for the next time a picture is made.
- **Dynamic sky dome** (column 78). The locked picture is the sky over a thin strip of green meadow with far hills (about a tenth of the frame); the corrected wording asks for a featureless dark strip. A small difference. **Recommended: keep the locked picture**; corrected prompt: `--show "sky|Dynamic sky dome"`.
- **Rolling hills** (a scene: its framing is unchanged). Its two-panel picture shows a farm track in both panels; the wording no longer names one, because no road is in its tree. **Recommended: keep the picture**; a reviewer treats the track as context. If roads become blocks later, add one to its tree instead.

Locked, and their wording did not change: Pebbles, Distance fog, Volumetric-looking clouds, Flat terrain, the rock objects, Caves, Mountains, Oak trees, Shorelines.

Re-framed, not locked (a new picture is made from the new wording the next time their column asks for one): Long grass, Crop rows, Ocean waves, Wave foam, Rock walls, Tree canopies, Dense forest clusters.

### Replacing the two locked targets (owner's approval, 2026-11-13)

The owner's card, 2026-11-13: "Yes, replace both" (new target pictures made from the corrected descriptions; the old ones set aside, not deleted; existing rounds of both scored again against the new targets). Both pictures were made the same day the way every target is made, through the signed-in ChatGPT picture tool, from the corrected prompts above word for word; each was looked at and kept on its first try (only the block, from a standing player's eye looking down ahead, no sky or skyline, photoreal, no text).

| Block | Old locked picture (superseded) | New picture (active since 2026-11-14) |
|---|---|---|
| Short grass (`vegetation-short-grass@photoreal`) | `236342f0de95…` a field under a sky with tree lines | `4a58663d9629…` short grass only, 1651×953 PNG (website render size 1536×886) |
| Scree slopes (`rocks-scree-slopes@photoreal`) | `4499f86c5931…` scree under a cliff, peaks and sky | `05837eabff43…` scree only, 1651×953 PNG (website render size 1536×886) |

**Active since 2026-11-14.** Evani.App replaced both website locks on 2026-11-13 (10:06 UTC: kind scene, fov 60, horizon 1, pitch -20, eye 1.7, 1536×886) and the project-side swap below was applied with those locks; the old pictures are in `superseded/`. Before that they were staged, not active: the target a column is scored against is the picture Evani.app locks for the item (its `reference_sha256`; the tab's `lockref.js` scores every column against it, and the server and the packer refuse a round scored against any other picture). A catalogue picture that differs from the website's lock makes every pack of the item refuse, so the two change together or not at all. Until the website's lock changes, both columns, their rounds and any send of them (Short grass round 3 among the rounds held for sending) stay on the old locked pictures, which is what the server accepts. The new pictures, their prompts and hashes are in `tools/procedural/audit/leaf_targets_2026_11_13/` (`targets.json`, `staged/`); a copy of each is in the tab's reference store in the project (`.evani/tabs/asset-studio/refs/<category>/<asset>/photoreal/ref-<sha12>.png`).

**The order of the swap:**

1. **Evani.app (the owner's step).** Both items are Official, with no version and nothing published (read on 2026-11-13 from the public item cards), so Evani.App's owner tool can replace their reference: `node tools/procedural/swap_locked_target.mjs --manifest tools/procedural/audit/leaf_targets_2026_11_13/targets.json --seed <seed.json>` writes the seed file (the staged pictures, corrected prompts, name, category, generator, date, and each item's `kind` and render `size`), then, in Evani.App's checkout, `commons-admin.ts reference --file <seed.json> --stack EvaniPlatform` (a dry run first; `--apply --live` changes the live item; the old picture's file stays on the server). That command refuses an item that has a version, so it must run before any round of either block is sent. It sets the kind and the size with the picture; `commons-admin.ts kinds --file <seed.json>` shows the kind (a dry run says "would judge … as scene" before, "already judged as scene" after).
   - **Kind**: judged as a scene from the player's camera (`refClass`/`framing` `scene`, one view, the scene class's reviewer criteria), with each block's own staged camera from `ref_classes.json` (`assets.<asset>.staged.camera`): field of view 60°, eye 1.7 m, pitch -20 ("pitched down about 20 degrees"), horizon 1 (the format's top edge: the nearest it has to "above the top of the frame"; it only sets the words the reviewer reads, the pitch aims the camera), and the staged show and time words (the scree's show cut at its last "; " inside the 400 characters the server keeps). Evani.App's own seed maker reads only an asset's plain camera words, not the staged ones, so it would give the category's horizon on the upper third (pitch -7.3, horizon 0.667); do not rebuild these two items' kinds with it.
   - **Size**: 1536×886, the server's rule for a reference picture (1536 wide in the picture's own shape, the height made even). The pictures stay byte for byte as staged. At this shape the 60° view is about 36.8° tall, so pitched down 20° the horizon is above the frame, as the pictures show; at the old 1536×1024 it would sit inside the frame near the top, so the tool refuses that pairing.
2. **Evani.Dev, at once after step 1.** `node tools/procedural/swap_locked_target.mjs --manifest tools/procedural/audit/leaf_targets_2026_11_13/targets.json --locked vegetation-short-grass=<new lock> --locked rocks-scree-slopes=<new lock>` (a dry run; add `--apply`). It refuses while the website still locks the old picture or any other; when it locks the staged one it copies the old catalogue picture byte for byte to `tools/procedural/audit/leaf_targets_2026_11_13/superseded/`, writes the staged picture to `apps/material-view/assets/proc-refs/<asset>.jpg` byte for byte (a PNG under the `.jpg` name, as the other locked pictures, so its hash is the lock's), sets the two notes in `references.json` (and Scree slopes' realism note and reference status in `library.json`) and marks the targets active. Then `cargo xtask check`. Tests: `node --test tools/procedural/swap_locked_target.test.mjs`.
3. **The tab, by itself.** On its next scan it finds the newly locked picture by its hash (the catalogue file) and scores both columns against it; its locked-reference check (`lockaudit.js`) flags every round scored against the old picture and queues the best trusted one per column for a re-score by the column's own reviewer while the column is stopped, and sends it again only if it then passes. A queued send of an old round (Short grass round 3) is refused by its packer ("made against a different reference") and goes to the same re-score: it is neither sent on its old score nor dropped. Nothing is deleted from the rounds.

### Website kinds that disagree with the project (read 2026-11-13)

Evani.app judges each item by its kind (how its server shoots and scores a round). Read from the live site on 2026-11-13 without changing anything (43 items), ten scene-class items are still judged as studio objects, because each was seeded with the old "Studio photo of ..." prompt; none is the other way round. The list, with what each picture was seen to show, is `tools/procedural/audit/kind_fix_2026_11_13/kinds.json`.

- **Kind and prompt only, the picture stays** (Sun and moon discs, Dynamic sky dome, Distance fog, Caves): the website's picture is the project's, and it is a still from the player's camera. `node tools/procedural/kind_fix_seed.mjs --manifest tools/procedural/audit/kind_fix_2026_11_13/kinds.json --seed <seed.json>` writes the owner's seed: the same picture (a catalogue picture whose name and bytes disagree, Distance fog's PNG under `.jpg`, is named by a byte-for-byte `.png` copy beside the seed; Evani.App's side refuses the mismatch), the scene template as the prompt (`ref_classes.json` `classes.scene`, "Player-camera photo of …", filled with the asset's player-camera words; only Distance fog, whose picture is grey-block neutral staging, keeps its staged description, and the manifest says why), a scene kind from the same words, and the picture's render size (1536×864; the fog 1536×886). Applied on 2026-11-13 and read again on 2026-11-14: Distance fog (60°, middle, level) and Caves (70°, middle, level) are on the website exactly as the seed has them. Two entries are re-applied: Dynamic sky dome (90°, 10% up, +24.2) still carries the staged prompt that says "no meadow, no hills" against a picture that shows them, and the seed's scene-template words correct it; Sun and moon's catalogue words were corrected to its picture on 2026-11-14 (`ref_classes.json`: the horizon about 12% up the frame, not the bottom quarter, and the sun about 2 degrees above it, not 8, also in its staged words; the render path matches the target at 2 degrees and washes out pale at 8), so its seed now gives horizon 0.12 and pitch +13.9 where the website holds 0.25 and +10.9. Each fix's `live` in the manifest is what the website held when read, and the seed's test compares the two. Evani.App's `commons-admin.ts reference --file <seed.json> --stack EvaniPlatform` sets them (a dry run first); `kinds` alone would set the kind but leave the studio prompt, which the reviewer reads as the locked prompt.
- **Sun and moon discs had a held round** (version `d0c4a27a66bd`, judged as a studio object, server 1.0; gone by 2026-11-14). A held round is not a version, so it does not block `reference`; but approving it would publish it at that score (a first version is taken at any score) and after that the reference and prompt can no longer change. So: `reference` first, then the owner rejects the held round, and the tab sends it again to be judged as a scene.
- **Short grass, Scree slopes**: their kind travelled with their new picture (the two-picture swap above, done).
- **Not fixed by a kind**: Volumetric-looking clouds (its picture is a studio still: one cumulus on a grey backdrop, so the object kind is right until a new picture is made); Flat terrain, Shorelines and Rolling hills (the website locks another picture than the project's, with the studio prompt; making them scenes needs a picture swap first, the owner's decision).

## Scene-style assets that are not scenes, and why

"Every scene type" means every terrain asset (15) and the ten water places that have a tree: 25 scenes, all audited above. These library assets also have a player's-view picture (class scene) but are not scenes:

- **Parts of the sky and the weather** (Cloud layers, Ground mist, Rain, Snowfall, Hail, Dust storms, Sandstorms, Lightning, Rainbows, Aurora effects): properties of a scene, not places. None is in a tree yet; when one is added it hangs on a scene or on the sky dome (R2), and the air effects among them are shown on plain grey blocks.
- **Blocks inside scenes** (Short grass, Long grass, Crop rows, Ocean waves, Wave foam, Scree slopes, Rock walls, Dynamic sky dome, Sun and moon discs, Tree canopies, Dense forest clusters; Distance fog and Volumetric-looking clouds): shown alone (R9).
- **Not in any tree yet** (the 13 roads, Stone arches, Ground-cover plants, Puddles, Floating ice, Irrigation channels): no scene lists them, so the rules ask nothing of them. One becomes a scene, or a block of one, through `node tools/procedural/gen_blocks.mjs --new-scene <spec.json>`, which holds it to the same rules (the tests add Floating ice as a scene to prove it, and show Puddles refused until its wording stops naming a path and trees).
<!-- /audit:targets -->
