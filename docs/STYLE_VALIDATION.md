# World Engram pilot validation

The owner selected five independent pilots using the four-panel gallery images in `catalog/styles/refs`. These are style concepts. No reference was used as scenery, a texture, a projection or a render substitute. The Rust scenes use real meshes and the Evani forward renderer. The review compares composition and style. Camera and geometry differences preclude pixel-aligned measurements.

## Representative geometry proofs

The owner selected one further view per style to establish visual quality before optimization. The prior 20-view survey at `a9f3dea` is preserved. These five comparisons use the same cameras, seeds and staged poses in builds `e465385` and `2cad287`. The rendering worker captured the real WebGPU output. The lead retained all five selected views after checking 15 close-up pairs and consulting an independent reviewer. None met the visual acceptance score of 95.

| Style | View | Before | After | Distinct mesh IDs across the world | Remaining gap |
| --- | --- | ---: | ---: | --- | --- |
| Bright Toon | B | 79 | 87 | 39 → 116 | The return loop opens into view on the left. The driver’s jacket, gold rims, moving highlights and exhaust trails need more separation at speed. |
| Anime | C | 74 | 86 | 18 → 69 | The two playable ledges are still level. The target has a higher landing. Costume shadows and facial line work remain faint, and the water horizon is visible below the clouds. |
| Voxel | D | 76 | 87 | 10 → 479 | The foreground lamps compete with the doorway. The central house needs a brighter interior and more space behind it. The player still stands in the centre of the composition. |
| Watercolour | A | 77 | 89 | 18 → 74 | The foreground is a gentle slope rather than a sheer bluff. The bridge is prominent, the horizon has a straight dark seam and the town remains sparse. |
| Silhouette and Atmosphere | B | 78 | 90 | 18 → 34 | The car sits at an angle and the return lane is visible at left. The light is more diffuse than the target. Spray, wheel motion and soft speed blur are missing. The overlook also shows a horizontal transition in the fog. |

Four scenes were captured in each executable. Only the representative view in the table received a new score. The others are regression captures. The machine-readable matrix identifies their prior score and the current image hash separately. The Silhouette overlook loses path contrast, the Anime driver sits higher in the kart and Watercolour blossom overlaps the stall awning. These remain open. The render and playtest evidence does not establish a sustained frame rate or real-device coverage.

All five games passed the staged inputs and completed continuous keyboard journeys. The direct Voxel line of travel hit a tree on the left platform twice. The final run took the wider side of the same ledge and reached town with three pickups. No geometry, controller or collision was removed to obtain a pass. Props including market stalls and wells do not have complete collision.

For the comparison details, read `tools/engram/pilots/geometry.json`. Run `cargo test -p evani-voxel-isles audit_scene_meshes -- --nocapture` to see the full-world submission inventory for the market. Substitute another proof game for its own viewpoint. A dense mesh count alone is not a quality grade. Read the [modularity rule](STYLE_ENGINE_ARCHITECTURE.md#lightweight-means-modular) before changing any default.

## Follow-up round 14

One additional joint round was requested on each of the same five styles. The prior 65 rounds remain closed. The selected candidate is `e465385`. All 20 newly rendered baseline JPEGs from `e3c5c96` matched the earlier captures byte for byte. The original matrix remains at that commit. See `tools/engram/pilots/follow-up.json` for the modelling request, decision and follow-up feedback on each look.

| Look | A | B | C | D | Previous mean | New mean |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bright Toon | 85 | 79 | 78 | 81 | 74.5 | 80.75 |
| Anime | 71 | 77 | 74 | 79 | 56.0 | 75.25 |
| Voxel | 68 | 72 | 72 | 76 | 54.5 | 72.0 |
| Watercolour | 77 | 78 | 77 | 80 | 63.0 | 78.0 |
| Silhouette and Atmosphere | 74 | 78 | 72 | 76 | 64.25 | 75.0 |

The lead kept all five as coordinated worlds. Nineteen of twenty individual scores rose. Bright Toon A lost one point because the deeper pool exposes a rectangular bank. Its other views improved enough to keep the shared scene. The scores use the same five visual criteria as the first pilot. None reached 95. The independent reviewer also favoured the five new worlds over the saved versions. This closes the authorized round.

A uses the same camera. B moves slightly toward the side of the car, C uses a lower eye and D a higher eye. For an exact pose check, append `&framing=prior` to a shot URL such as `?shot=C`. The matched captures use the updated art with the previous camera. The reviewed full images use the new poses. C is a staged still. Keyboard traces are separate.

Five continuous WebGPU runs used actual input from initial spawn to town. Each mounted, accelerated and steered the kart, dismounted, crossed the bridge and jumped from the left ledge to the right, ending in town with all three pickups. Twenty separate checks also passed from the four staged starts. Two new Voxel tests cover collision when walking toward the mine wall, and quarter turns and corner alignment on the 1/32 m construction grid. They do not prove all scenery collision or voxel lighting.

The Voxel cave roof remains conspicuous from above. Roadside banners crowd the right edge in Anime and Watercolour. Silhouette has stronger highlights but uses light-position approximations for wet surfaces. Harbour layouts, every seed and mobile frame rates remain unverified.

## Original pilots through round 13

Each pilot consumed 3 landscape + 3 vehicle + 3 jumping + 3 town attempts and 1 whole-world comparison. Every rejection counts. The baseline is read-only. No individual art tuning followed a joint round. The five pilots are closed for review. The nineteen unselected boards have no pilot verdict.

| Style | Landscape | Racing | Jumping | Town | Retained levels A/B/C/D |
| --- | ---: | ---: | ---: | ---: | --- |
| Bright Toon | 86 | 70 | 65 | 77 | 3 / 3 / 3 / 2 |
| Anime | 55 | 62 | 46 | 61 | 0 / 3 / 3 / 3 |
| Voxel | 51 | 57 | 54 | 56 | 0 / 2 / 3 / 3 |
| Watercolour | 67 | 60 | 59 | 66 | 3 / 0 / 3 / 2 |
| Silhouette and Atmosphere | 69 | 70 | 62 | 56 | 0 / 1 / 3 / 2 |

These are the lead's visual judgments. Composition and depth count for 20 points, shape and modelling for 25, palette and lighting for 20, surface finishes for 20 and details for 15. No panel reached 95. An independent reviewer checked the images and evidence. A passing build is separate from visual acceptance.

Bright Toon's three proposals per panel ran as ordered variants before selection. That pilot lacks a separate intermediate decision after each proposal. The four subsequent pilots have a critique and score per attempt. The Voxel side view exposed an obstructing tree and arcade. A seed change from 32092 to 32197 survived the joint comparison. Its landscape level returned to zero with the new seed. Anime and Silhouette restored their original vegetation settings after checking the jump. Watercolour retained its baseline car and the second market design. The individual records and reasons are in `tools/engram/pilots/rounds.json`.

## Reproduction and limits

The protected Bright Toon baseline is `214dfcda8a099589e846b53a8a58cfbe00528b91`. The current defaults match the world JSON supplied to each final browser capture. Original browser builds spanned four revisions. See the matrix at `e3c5c96`. Final validation, lint changes, documentation and default data were integrated later. The recorded render hashes identify the reviewed images only. Reproduce the moments with `?shot=A` through `?shot=D` on the corresponding app. The runner hides the HUD and uses a fixed animation phase. Shot C stages the traveller in flight. Keyboard checks resume the controller from each moment.

The uninterrupted Rust test in `kits/evani-kit-bright-toon-isles/tests/route.rs` issues raw input events from the hill, mounts and drives the kart, dismounts, traverses the actual bridge, jumps between ledges, collects a pickup and reaches town in one simulation. The same test exercises both High Orchard truss fixtures. The original pilot browser evidence covered separate starts only.

Issues recorded at round 13 included repeated terrain and crowns, terrain and props near the track, floating decorative arches, a Voxel plaza that intersects grass, overbright Watercolour distance, a driver clipping the car roof, and patterned water that lacks convincing wet reflections. Scenery does not provide complete obstacle collision. The two High Orchard renders demonstrate a change of river, bridge, placement and building tiers on the same reusable terrain. A wholly independent landform and ten visually inspected seed worlds remain unverified. No new style or art round is authorized by this report.
