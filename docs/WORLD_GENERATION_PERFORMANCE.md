# World Engram measurements

## Geometry proof measurements

Use `audit_scene_meshes` for the native submission list. These values include all instances across the world, even outside the camera. The last column is a 60-interval browser callback sample in headless Chromium on the L4. It does not measure GPU execution time or the frame rate of a laptop. The goal of this pass was visual fidelity. Later profiling should use the retained images to check that changes preserve the look.

| Proof | Prior triangles | New triangles | Prior custom triangles | New custom triangles | Browser callbacks/s |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bright Toon B | 2,931,256 | 7,200,478 | 1,011,846 | 5,210,928 | 60.0 |
| Anime C | 1,908,508 | 3,255,868 | 79,870 | 1,514,810 | 60.0 |
| Voxel D | 508,072 | 578,508 | 429,266 | 518,614 | 60.0 |
| Watercolour A | 1,715,568 | 3,031,244 | 79,870 | 2,308,598 | 60.0 |
| Silhouette and Atmosphere B | 1,462,680 | 17,917,723 | 79,870 | 17,107,237 | 60.0 |

The original Watercolour scene submitted 10,198 instances of a 100-triangle sphere. The new scene uses distinct meshes for the flowering cherry, landscape and traveller. The Voxel proof joins adjacent faces within the block grid. Silhouette includes densely branched trees and a new coupe. The five inventories should be compared to their own prior versions only.

## Follow-up round 14

Each view had a 60-interval sample in Chromium 153 on an L4 at 960 × 534. The timing columns give the range of callback rates across the four views and the highest p95 frame interval. Ship sizes are in compressed bytes from the per-game production checks. They exclude live instrumentation. The browser review packages carry telemetry and are larger. The size run spanned integration work and should be treated as a build-size check, not an exact byte count for the review archive.

| Style | Browser callbacks/s | Highest p95 | Ship bytes |
| --- | --- | --- | ---: |
| Bright Toon | 58.1–60.0 | 16.8 ms | 356,070 |
| Anime | 58.1–60.0 | 16.8 ms | 334,099 |
| Voxel | 57.1–60.0 | 16.8 ms | 331,718 |
| Watercolour | 59.0–60.0 | 16.8 ms | 332,667 |
| Silhouette and Atmosphere | 60.0–60.0 | 16.7 ms | 330,861 |

## Initial pilot measurements

The evidence uses headless Chromium 153.0.8010.12 on an NVIDIA L4 with WebGPU and a 960 × 534 viewport. Each joint shot used 60 browser animation intervals after readiness. Values measure requestAnimationFrame scheduling. They are unsuitable for inferring GPU time, frame-rate headroom or the performance of another device. The debug runs include live instrumentation.

| Style | Browser callbacks/s across four shots | p95 interval | Decoded resource bytes at A |
| --- | --- | --- | ---: |
| Bright Toon | 57.1–60.0 | 16.7–16.8 ms | 1,443,011 |
| Anime | 58.1–60.0 | 16.7–16.8 ms | 1,371,624 |
| Voxel | 58.1–60.0 | 16.7–16.8 ms | 1,370,676 |
| Watercolour | 58.1–60.0 | 16.7–16.8 ms | 1,376,517 |
| Silhouette and Atmosphere | 59.0–60.0 | 16.7 ms | 1,374,572 |

The raw capture field `startupMs` includes the sample window. Browser heap counters may be coarsened. Neither is used as a loading or memory benchmark. Read `target/evani-sizes/<game>-ship.json` after a successful ship build for compressed sizes with live code excluded. The initial local Anime ship check measured 323,116 bytes compressed and a 4,572 byte surface delta. These values depend on build and toolchain.

## Host planning

On the authoring machine the debug CLI validated all five defaults. Ten generated High Orchard seeds (991731–991740) took 15.3–25.9 ms per separate CLI plan process, with a median of 16.0 ms including Windows process startup. This only plans the structure. It excludes GPU uploads, painting and frame submission. The seed tests check independent deterministic streams, river inverses, unchanged distant anchors and deck heights. Full seed-by-seed scene quality, species distribution and mesh intersection checks are outstanding.

Level 3 discovery returned 741 bytes for bridge, 1,428 for waterfall, 689 for tower and 620 for forest. The lighthouse query returned a 66-byte empty result. Counts use UTF-8 bytes. The CLI reproduced the Voxel example by changing the style field alone. Writing the first generators required reading the renderer and kit source. Future reuse of the documented recipes can start with the smaller records.
