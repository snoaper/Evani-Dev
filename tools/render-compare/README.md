# Browser renderer comparison

Compare the local [Evani scene entry](../../crates/evani-render/web/start.mjs) and its real Wasm shader compiler with [Three.js r188](https://github.com/mrdoob/three.js/tree/r188) on the same hardware. The comparison uses the official [three 0.188.0 npm package](https://www.npmjs.com/package/three/v/0.188.0) under the MIT licence. The private package here pins its registry URL and SHA-512 integrity in [package-lock.json](package-lock.json). Only this tool imports Three. The `webgl` reference is the classic Three WebGLRenderer and runs in its own document. Evani retains its WebGPU requirement.

## Run

From the repository root, use Node 22 or later, a hardware WebGPU Chrome, the Rust wasm32-unknown-unknown target and a wasm-bindgen CLI matching Cargo.lock. Prepare the compiler and local packages once per checkout. A separate Cargo target directory is supported.

```sh
cargo build --locked --release --target wasm32-unknown-unknown -p evani-web-shaders
wasm-bindgen --target web --out-dir target/browser-material \
  "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/evani_web_shaders.wasm"
npm ci --prefix crates/evani-render/web --ignore-scripts
npm ci --prefix tools/render-compare --ignore-scripts
node --test tools/render-compare/compare.test.mjs

export EVANI_CHROME="/path/to/Chrome for Testing"
node tools/render-compare/run.mjs --smoke --out /tmp/evani-smoke
node tools/render-compare/run.mjs --rounds 4 --out /tmp/evani-standard
node tools/render-compare/run.mjs --rounds 4 --width 960 --height 540 \
  --samples 4 --bundles --tiled --hemisphere --out /tmp/evani-540
node tools/render-compare/run.mjs --rounds 4 --width 960 --height 540 \
  --scenes draws,instances --grid 64 --cpu-rate 4 --out /tmp/evani-stress
node tools/render-compare/run.mjs --rounds 4 --width 960 --height 540 \
  --scenes draws,instances --grid 64 --cpu-rate 4 --auto-batch false --out /tmp/evani-direct
node tools/render-compare/run.mjs --uncapped --seconds 10 --rounds 4 \
  --scenes draws,instances,harbor,surfaces,moving,materials --out /tmp/evani-uncapped
```

Add `--baseline /path/to/other/checkout` to include a second Evani build with its own compiled shader module and earcut. Each run snapshots the input files, records their SHA-256 digests and serves them only on loopback. Use a fresh output directory for each run. The [repository launcher](../bench-runner/chrome.mjs) takes the shared GPU capture lock and starts a muted, headless browser on a temporary profile. Close competing GPU workloads. Samples reflect local hardware and browser conditions.

| Option | Default and purpose |
| --- | --- |
| `--engines evani,three,webgl` | Select any subset. Supplying `--baseline` also enables `base` unless explicitly omitted. `three` rejects a WebGL fallback. |
| `--scenes draws,instances,harbor,surfaces` | Select any subset of the six fixtures below. The moving and material stress tests are opt-in. |
| `--width 1280 --height 720 --samples 1` | Drawing buffer and viewport in pixels, DPR 1. Use 1 or 4 samples. The run fails on mismatched MSAA. |
| `--grid N` | Set a shared side length for the square fields while keeping camera and extent fixed. Each contains N² objects plus the floor. Use 8–128 for draws, moving or materials, up to 512 for instances alone. Harbor and surfaces retain their sizes. |
| `--auto-batch true` | Enable Evani's automatic batching of adjacent compatible opaque meshes. Defaults to false with `--bundles`. Set `--auto-batch false` for strict one-for-one draw counts. Three always receives the original input scene. |
| `--cpu-rate 1` | [Chrome CPU throttling](https://developer.chrome.com/docs/devtools/settings/throttling) factor from 1 to 20, applied with [Emulation.setCPUThrottlingRate](https://chromedevtools.github.io/devtools-protocol/tot/Emulation/#method-setCPUThrottlingRate) on each page. A rate of 1 disables throttling. |
| `--rounds 3 --warmup 60 --frames 120` | Each round opens a fresh page per engine and scene. Reverse each pair of rounds and rotate the starting engine between pairs. Use an even number of rounds for paired runs. |
| `--seconds N` | Keep each rAF trial running until both the frame minimum and this additional duration minimum (1–120 seconds) are satisfied. Faster renderers can complete more animation ticks. Omit for fixed frame counts. |
| `--uncapped` | Use Chromium's [frame scheduling](https://github.com/chromium/chromium/blob/main/components/viz/common/switches.cc#L26-L32) and [VSync](https://github.com/chromium/chromium/blob/main/ui/gl/gl_switches.cc#L77-L78) switches `--disable-frame-rate-limit --disable-gpu-vsync` for every engine. Omit for regular browser pacing. Check `preflightRafMs` and the actual callback intervals to confirm the effect. |
| `--batches 24 --batch-size 8` | Also measure uncapped batches and wait for completion after each one. |
| `--smoke` | Short diagnostic with 1 round, 8 warm-up frames, 12 timed frames and 4 batches. Unsuitable for performance claims. |
| `--hemisphere` | Replace the directional fill and rim with a sky and ground hemisphere. Every fixture keeps a direct sun. |
| `--bundles` | Enable Evani replay and Three [BundleGroup](https://threejs.org/docs/pages/BundleGroup.html) on scenes with at least 50 draws. The draws fixture is static. Harbor, moving and materials are dynamic. Lights stay outside the group. WebGL2 has no render bundles. |
| `--tiled` | For the harbor use Evani's tiled lights and Three's [ClusteredLighting](https://threejs.org/docs/pages/ClusteredLighting.html) add-on with its defaults. The renderers use different grids. Both include compute costs. Classic WebGL keeps standard forward lighting. |

## Fixed workloads

The stress command asks Chrome for a 4× slowdown on the page and renders 4,096 crates in both forms. This tests browser main-thread pressure. It does not emulate another GPU, memory bandwidth, battery limits, thermals or a particular tablet. The observed slowdown depends on the host and workload. Use physical devices for device-specific claims.

[scenes.mjs](scenes.mjs) constructs the same geometry, material inputs, positions, textures, light settings and deterministic motion for each engine. Tests compare mesh indices, positions, normals, UVs, instance data, colours, texture bytes and transforms. Frustum culling is disabled to keep submitted sets identical. Each renderer still depth-tests and shades its own scene.

| Fixture | Logical colour draws | Colour triangles | Additional work |
| --- | ---: | ---: | --- |
| draws | 1,025 | 12,300 | 1,024 separate PBR crates with shared mesh, six materials, sRGB panel texture and a tiled textured floor |
| instances | 2 | 196,620 | 16,384 PBR crates with unique transforms and tints in one instanced draw plus the floor |
| harbor | 205 | 29,240 | Five moving boats, instanced water highlights and dock details, six point lights and a 1024 × 1024 directional PCF shadow with 202 draws and 13,268 triangles |
| surfaces | 5 | 36,492 | Five rotating PBR spheres including a flat-shaded center, sRGB albedo, tangent-space normal map and one packed occlusion, roughness and metalness texture |
| moving | 1,025 | 42,028 | A fixed camera views a mix of boxes, cylinders and spheres. Each object moves, rotates and changes nonuniform scale every tick. |
| materials | 1,025 | 12,300 | A fixed camera views 1,024 separate PBR materials. Each has distinct metalness and updates its tint and roughness every tick. |

Three WebGPU adds a single-sample full-screen triangle for output conversion and uses its default half-float intermediate. With `--samples 4` every engine rasterizes the scene at 4× MSAA before resolving. Shadows use one sample. All variants display sRGB with tone mapping disabled. Differences in BRDFs, shadow filters, MSAA resolves and internal precision can leave small colour differences. Comparisons cover these browser render paths only.

## Read the results

`report.json` contains per-trial samples, adapter and browser, workload and actual counts, PNG paths, image errors and source digests. `summary.csv` reports medians of repeated trial summaries. Each trial uses the arithmetic middle median and nearest-rank p95 and p99. Each FPS column is computed from the corresponding trial's elapsed time before taking the median across rounds. For throughput ratios use Evani FPS divided by the reference FPS at identical settings. Show WebGL2 and WebGPU separately, including any scenes where a reference wins.

- **CPU milliseconds** include animation, per-frame updates, encoding and submission as observed on the main thread. Evani explicitly flushes the deferred submission. r188 uses [frameAutoUpdate and updateFrame](https://threejs.org/docs/pages/Renderer.html#frameAutoUpdate) to advance every logical frame, including shadow updates inside a batch.
- **rAF milliseconds and FPS** measure the actual time between successive [animation callbacks](https://developer.mozilla.org/en-US/docs/Web/API/Window/requestAnimationFrame) with `performance.now()`. Browser timestamp deltas are also retained in `raw.rafTimestampMs`. A 60 Hz cap can hide large differences. The uncapped mode changes browser scheduling, so report it separately from standard pacing. It warns if both the light preflight and scene have a median interval of at least 12 ms. Headless measurements cannot establish display latency or the number of frames a panel actually presented.
- **Batch milliseconds per frame** divide each fixed-size batch's wall time by its frame count. [WebGPU queue completion](https://developer.mozilla.org/en-US/docs/Web/API/GPUQueue/onSubmittedWorkDone) and [WebGL2 fences](https://developer.mozilla.org/en-US/docs/Web/API/WebGL2RenderingContext/clientWaitSync) include the last submission. WebGL calls `fenceSync` and `flush`, then polls from new tasks with a zero timeout. Both include synchronization and scheduling overhead. Batches can reuse the same drawing buffer between presentations. Completed FPS measures rendering throughput.
- **Frame budgets** in `budget60Hz` give the number and longest consecutive run of samples above 16⅔ ms and above 25 ms for CPU, rAF and per-frame batch averages. The first includes ordinary rounding jitter. The second isolates larger stalls. Neither is an exact count of dropped display frames. A batch average can conceal an individual slow render.
- **GPU milliseconds** come from a separate diagnostic over at most 60 frames. WebGPU measures the union of timestamp intervals within each frame so overlapping render and compute work counts once. The raw `intervalsNs` pairs are relative to the first pass start in command order. Passes can overlap other frames, miss transfers or be quantized. WebGL elapsed queries cover the GL commands and are fenced individually to prevent overlapping timer spans. Missing, disjoint or impossible timings are left empty. If a duration exceeds its fenced wall time, inspect `rejectedGpuMs` and `queryFrameWallMs`. The timer scopes and synchronization differ across APIs. See [WebGPU timing pitfalls](https://webgpufundamentals.org/webgpu/lessons/webgpu-timing.html) and the [Three forum benchmark discussion](https://discourse.threejs.org/t/three-js-plant-instancing-benchmark-240-desktop-samples-csv-json-and-a-standalone-harness/95719).
- **Resources** in WebGPU `records` include queue submissions, buffer-write calls and bytes, texture-write counts and executed bundles. `commandFrames` counts bindings in submitted WebGPU render passes, including replayed bundles. WebGL counts include binding calls, buffer uploads and estimated uniform payload bytes. Uniform payloads count four bytes per scalar. These API counts cannot establish driver memory traffic. CDP samples V8 heap and backing storage after garbage collection with the scene retained. Neither is total process or GPU memory. Initialization and first completed render are recorded separately. Browser caches may be warm.

## Validation

The harness checks renderer counters throughout each trial and verifies render and compute passes, buffer updates and bundle execution in separate diagnostics. A second check after timing records actual commands at ticks 0, 45 and 90. It follows WebGPU bundle contents through render passes, command buffers and queue submission, and inspects WebGL2 framebuffer state and draw calls. Each pass must match its expected dimensions, sample count, instance and triangle totals, per-mesh triangle-count distribution and manually instanced groups. r188 skips cached bundle commands in its own counters. The independent probe still counts those commands on replay.

`actual` and `rendererCounters` describe tick 90. Physical totals include shadow and output passes when present. Automatic batching may reduce the physical draw count only when the exact difference matches Evani's `batchedDraws` counter. Savings can vary with draw order at different ticks. Use `--auto-batch false` to require unmodified draw counts on every engine. Manual instancing in `instances` stays enabled in both modes.

Composited screenshots at ticks 0 and 90 must show contrast and motion. A pair at either tick fails above mean absolute RGB error 3 on a 0–255 scale or if over 3% of pixels differ by more than 32 in any channel. Equal `--grid` sizes for `draws,instances` trigger an additional check of each renderer's individual meshes against its own manual-instancing images in `instancingChecks`. Automatic Evani runs also capture the same frames with batching switched off. Their stricter limits are 0.2 mean error and 0.1% of pixels over 32. A failed gate returns a nonzero exit code and retains the evidence. Review the PNGs before making performance claims.
