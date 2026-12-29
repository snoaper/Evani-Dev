# Frame stability in the shared renderer

For large static scenes, frequent texture edits and overloaded GPU queues, see [three opt-in renderer controls](RENDER_THROUGHPUT.md). The [MapSynth investigation](MAPSYNTH_STUDY.md) covers separate offline lighting experiments.

The largest gain in this pass came from submitting compatible meshes together when a host already uses Three.js r188 scene objects. Evani can now draw a floor and 4,096 independently animated materials in **two draws**. The host still owns each mesh. The test kept the original 49,164 triangles, texture, lighting, camera and animation ticks.

Existing Evani scenes already support automatic batching. A host supplying stock Three.js objects can [opt in at surface creation](../tools/render-compare/README.md#using-existing-threejs-objects). Changes to the engine reach a game when it updates its dependency and rebuilds or reloads its renderer. Embedded copies remain at their original version.

## What changed on a 60 Hz timeline

Two short runs on an Apple M5 Max, macOS, Chrome 160, 960 × 540, one sample, 4× CPU slowdown. Each used 12 warm-up ticks and 60 measured ticks. The Three.js references and batched Evani ran in opposite orders. Direct Evani ran separately with the same settings and batching disabled. Each pair below gives run one / run two.

| Renderer | Completed FPS | Median CPU time (ms) | 99th percentile interval (ms) | Intervals over 25 ms across 120 |
| --- | ---: | ---: | ---: | ---: |
| Evani WebGPU, batched | 60.0 / 60.0 | 8.80 / 9.27 | 17.27 / 21.72 | 0 |
| Evani WebGPU, direct | 59.0 / 58.0 | 12.86 / 14.49 | 33.84 / 33.42 | 3 |
| Three.js r188 WebGL 2 | 26.1 / 33.1 | 37.24 / 29.62 | 57.99 / 32.57 | 119 |
| Three.js r188 WebGPU | 15.1 / 13.5 | 65.01 / 72.97 | 72.42 / 88.31 | 120 |

Evani saved 4.1–5.2 ms of median CPU time versus its own direct path. The batched and direct captures differed by less than 0.000002 color levels on average. All cross-renderer comparisons passed the runner's image thresholds. The largest mean absolute difference was 1.76 levels or less out of 255. Three.js WebGPU submits one extra fullscreen triangle.

**Already instanced scenes had a smaller advantage.** A separate uncapped check used `--three-objects --scenes materials,instances --grid 64 --cpu-rate 4 --width 960 --height 540 --frames 30 --warmup 10 --rounds 2 --batches 4 --batch-size 3 --uncapped`. Against WebGL 2 the callback throughput ratio was 4.05× / 3.36× for separate animated materials and 1.39× / 1.04× for explicitly instanced boxes. All 12 comparisons passed. Sub-millisecond workloads were sensitive to order.

These are short browser measurements. Completed FPS includes waiting for the queue at the end. The interval column measures animation callbacks. A CPU slowdown on a Mac leaves its GPU and memory system intact. Tablet thermals, contention, display scanout and sustained performance remain unmeasured.

## Where work was removed

The following checks isolate different operations. Their gains cannot be added together to predict FPS. The [WebGPU optimization guide](https://webgpufundamentals.org/webgpu/lessons/webgpu-optimization.html) and [Three.js instancing discussion](https://discourse.threejs.org/t/when-is-instancedmesh-worth-it-in-three/62044) informed the comparison. The observations below come from Evani fixtures.

| Area | Decision and short check |
| --- | --- |
| Sorting | Reuse the order of surviving objects as visibility changes. In a 4,096-object CPU probe the median sort fell from 552 to 42 µs for visibility changes and 478 to 50 µs for a sliding count. Stable frames rose from 24 to 29 µs. Fall back to a full sort for large changes and custom ordering. |
| Geometry and command uploads | Bound the number of transfers while skipping large untouched gaps. Two edits at opposite ends of a 1 MiB stream sent 32 bytes. Updating the final 32 of 4,096 replay slots sent 8,064 bytes instead of 1,053,056. A dense replay CPU probe cost about 3% more. Protect earlier views when a later view edits a shared buffer. |
| GPU visibility | Keep testing mutable bounds on the GPU. Skip empty regions, grow reusable identity indices by the missing suffix and avoid full tint buffers in uncolored views. Increasing the visible count from 1 to 4,096 sent 16,384 index bytes cumulatively, down from 33,562,624. |
| Texture arrays | Build mip views and bind groups only for layers that receive data. A 2 × 2 edit to the last of 256 blank layers needed 10 views and 8 bind groups instead of 2,305 and 2,048. Repeat edits reused them. The allocated texture size and mip quality stayed fixed. |
| Local lights | Skip standard point or spot lighting outside its radius. An isolated 1280 × 720 harbor comparison measured median GPU time of 0.138 → 0.120 ms and 0.209 → 0.124 ms in opposite orders. Four captures matched pixel for pixel. |
| Rust mesh updates | Reuse byte-identical indices and update the changed slot's draw data and bounds. A 65 × 65 grid deformation went from two writes totaling 199,704 bytes to one of 101,400. Library swaps and removals invalidate old entries even at equal revision numbers. |
| Rust camera and shadow lists | Visit occupied mesh slots in order and recycle lamp storage. A native bookkeeping probe fell from 14.83 to 0.80 µs for 512 instances in eight of 4,104 slots. A full table measured 23.06 → 23.39 µs. |
| Shader compilation and quality | Avoid repeated requests while a stand-in pipeline awaits validation. Reconsider changed source. Retain recovery backoff across missing GPU readings and require measured headroom before restoring quality. No automatic transfer of rendering work to the CPU was enabled. |

In a separate native-object smoke test, eight captures from the draws, instances, harbor and moving fixtures at 800 × 450 with four samples and command replay matched the [previous engine](https://github.com/snoaper/Lexi-assets/commit/e79d56d1a95def174608e2d6522305dc93e37840) exactly. This checks appearance only. See [earlier experiments](RENDER_PERFORMANCE.md#which-techniques-survived) for the CPU fallback, shader variants and other decisions.
