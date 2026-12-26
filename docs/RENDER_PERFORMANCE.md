# Rendering decisions and short comparisons

**Automatic batching is the largest gain in the browser path.** A field of 4,096 separate boxes and a floor goes from 4,097 draws to 7, with the same 49,164 triangles. The equivalent scene with explicit instancing already needs only two draws. Use both cases when judging an optimization.

Evani uses WebGPU throughout. The [comparison tool](../tools/render-compare/README.md) runs Three.js 0.188.0 in separate WebGPU and WebGL 2 pages. Only the tool depends on Three.js. Browser scene results apply to the JavaScript adapter. The Rust renderer shares some techniques but has a different submission path.

See also the [engine frame stability checks](FRAME_STABILITY.md) for stock Three.js objects, animated materials, sparse uploads, culling and quality recovery.

## What appeared on the 60 Hz timeline

One five-second sample per renderer on an Apple M5 Max, Chrome 160 on macOS, 960 × 540 per view. The box scene uses Chrome's 4× CPU slowdown. The harbor uses normal CPU speed with four-sample antialiasing and moving shadows. Each renderer had the same camera path, geometry and material inputs. Times include animation, rendering and submission. A separate capture replayed the measured camera poses without charging image encoding to the renderer.

| Scene | Renderer | FPS | Median CPU | 99th percentile interval | Intervals over 25 ms |
| --- | --- | ---: | ---: | ---: | ---: |
| Boxes | Evani | 60.0 | 7.43 ms | 19.2 ms | 1 / 301 |
| Boxes | Three.js WebGPU | 21.2 | 45.48 ms | 60.0 ms | 107 / 107 |
| Boxes | Three.js WebGL 2 | 57.2 | 16.24 ms | 20.7 ms | 0 / 286 |
| Harbor | Evani | 60.0 | 0.38 ms | 17.1 ms | 0 / 301 |
| Harbor | Three.js WebGPU | 60.0 | 1.28 ms | 17.3 ms | 0 / 300 |

At 60 Hz, each frame has about 16.7 ms. Evani left about 9.2 ms of CPU time in the median box frame, compared with about 0.4 ms for WebGL. WebGL had the better maximum interval in that sample, 21.1 ms versus 27.8 ms. A 25 ms interval is a useful indicator of uneven pacing. These are browser callbacks. They do not measure display scanout, input latency, energy use or thermal behavior on a tablet.

## How much work fits without the browser cap

Two short checks using the same machine and drawing size, with 4× CPU slowdown. The second check reversed scene and renderer order. Each renderer used 16 warm-up ticks followed by the same 120 animation ticks. At most three frames were outstanding. FPS below includes the final queue drain.

| 4,096 boxes | Separate meshes, run A / B | Separate meshes p99, A / B | Explicit instancing, A / B |
| --- | ---: | ---: | ---: |
| Evani before, 0658edb | 66.7 / 79.6 | 17.28 / 14.73 ms | 2,078 / 1,982 |
| Evani updated | 240.5 / 319.0 | 6.46 / 4.30 ms | 1,844 / 1,813 |
| Three.js WebGPU | 35.6 / 51.2 | 37.16 / 29.49 ms | 902 / 1,328 |
| Three.js WebGL 2 | 95.7 / 121.7 | 13.56 / 10.21 ms | 1,302 / 1,369 |

- Separate meshes cleared 2× against both references in both orders. The Evani frame upload fell from 2,102,272 to 416,000 bytes. Three.js WebGPU adds one fullscreen output triangle. The tool accounts for it separately.
- Explicit instancing missed the 2× goal. The updated Evani path also trailed its older build by 9–11% in uncapped callback throughput here. A small same-device shader comparison did not isolate a consistent cause. Sub-millisecond samples are sensitive to scheduling.
- Both orders passed all 24 cross-renderer comparisons and eight separate-versus-instanced controls. The largest mean absolute color difference was 1.30 levels or less out of 255. This is a whole-frame metric and can miss local differences.
- These checks measure available throughput. A 60 Hz panel can still display only 60 distinct frames a second. Absolute results changed substantially between orders. Repeat on the target device before setting a game budget.

## Which techniques survived

The numbers below refer to individual operations or fixtures. They cannot be added to predict game FPS. The short comparisons above were recaptured with bounded queue depth. Earlier development measurements in this table are directional observations. Their scratch traces were lost in a machine restart.

| Technique and research lead | Decision and observed effect |
| --- | --- |
| [Repeated meshes and material overhead](https://github.com/mrdoob/three.js/issues/33194), [instancing](https://threejs.org/docs/pages/InstancedMesh.html) | Group compatible adjacent opaque meshes after sorting. Keep the public object hierarchy, live colors, emission, roughness and metalness. The moving mixed-shape fixture went from 915 to 477 calls and the editable-material field reached two. Draw hooks, different bindings and winding changes split runs. |
| [Uniform buffer overhead](https://github.com/mrdoob/three.js/issues/30560) | Reserve space for packed objects on the first frame. In two short allocation checks Chrome backing storage fell from 2.76 to 1.05 MB for the box scene and to 1.19 MB with independent materials. Both image pairs matched exactly. This measures JavaScript backing storage, separate from physical GPU memory. |
| [Transform updates](https://discourse.threejs.org/t/preventing-matrix-updates-for-static-objects/74262) | Preserve mutable matrices. Use a direct inverse transpose and repair a nearly sorted queue, with a bounded fallback on camera cuts. In one 4,096-row chase the sort fell from 902 to 152 µs. Random order cost about 3% more. Grouped moving transforms could also cost 2% more. |
| [GPU visibility](https://discourse.threejs.org/t/ideas-on-performing-fast-per-instance-frustum-culling-on-instancedmesh/85156/7) | Keep matrix, tint and payload compaction on the GPU. An ordered four-word mask lowered an 8,192-instance pass from 0.138 to 0.050 ms. The CPU alternative took 0.48–0.62 ms plus about 734 KB per eye. |
| [Per-camera frustum checks](https://discourse.threejs.org/t/how-to-do-frustum-culling-with-instancedmesh/22633/4) | Hold the CPU backup outside the release. A separate experiment injected queue delays and checked 4,096 static spheres. It removed 72–77% of submitted triangles with unchanged depth in eight poses. Color variation reached 23 levels at individual pixels, and GPU timing did not consistently improve. |
| [Local light bins](https://discourse.threejs.org/t/clustered-rendering-on-webgpu/81042) | Cull conservatively on the GPU. Binning 256 lights fell from 0.060 to 0.017 ms, with little gain at three lights. Factoring the browser tile masks reduced the buffer from 8,390,656 to 18,432 bytes. CPU light lists added 18–261 KB of uploads without a dependable frame win. |
| [Filtered shadows](https://www.ludicon.com/castano/blog/articles/shadow-mapping-summary-part-1/) | Use fractional bilinear PCF taps for compatible filters. Nine samples become four, 25 become nine. Isolated PCF cost fell 55–65% and stable soft shadows 39–43%. Keep the hashed pattern intact. Reuse unchanged local-shadow faces. |
| [Hemisphere lighting](https://discourse.threejs.org/t/understanding-hemispherelight/23854), [shader pipelines](https://github.com/mrdoob/three.js/blob/r188/src/renderers/common/Pipelines.js) | Specialize directional-only lighting and prewarm mixed layouts and mirrored geometry. Directional shader text fell from 18,421 to 9,989 bytes. Opposing hemisphere lights approached the reference more closely. With 21 distinct axes the extra gloss work rose from 0.035 to 0.121 ms in a small fixture. |
| [Packed occlusion, roughness and metalness](https://discourse.threejs.org/t/orm-texture-doesnt-work-properly/51342) | Sample compatible channels together, keep independent UV channels and transforms, correct normal-map orientation and flat shading. A shared color, normal and ORM arrangement dropped from seven sampler pairs to three. A plain lit draw fit 240 bytes instead of 304. Seven independently transformed maps can need 592 bytes. |
| [Texture mipmaps](https://webgpufundamentals.org/webgpu/lessons/webgpu-textures.html) | Keep odd edge texels and update dirty array layers. A sparse update took eight passes instead of 128 and 0.26 instead of 2.98 ms. Environment filtering went from 2.22 to 1.51 ms. In a simulated terrain edit sequence 1,710 passes became 30. Correct compressed edge dimensions and refund retired texture memory. |
| [Buffer reuse and state changes](https://webgpufundamentals.org/webgpu/lessons/webgpu-optimization.html) | Reuse bindings, stream records and compatible glTF views. The 64-transform fixture needed 64 texture wrappers instead of 128. Grouping model spans reduced one synthetic CPU test from 789 to 213 µs. Staging 16,384 vertices fell from 633 to 38 µs. |
| [Triangle strips](https://discourse.threejs.org/t/triangle-strip-vs-triangle-list-which-one-is-better/11518) | Share single-sample trail vertices. The screen-space path saved about 21% and world-space about 3%. Preserve the four-sample path. Likewise keep flat instance tint at one sample only, where one test gained 4.5%. At four samples it lost roughly 6%. |
| [Pass timing](https://github.com/playcanvas/engine/issues/8350), [frame budgeting](https://webgpufundamentals.org/webgpu/lessons/webgpu-timing.html) | Count the union of overlapping GPU intervals. A medium preset had reported 81.4 ms for 7.4 ms of covered time. This corrects measurement. It does not accelerate rendering. Include ambient occlusion, sky updates, glass mips and changed shadow faces. Ignore incomplete timestamp sets. |
| [Adaptive resolution](https://discourse.threejs.org/t/changing-pixelratio-based-on-fps-good-or-bad-idea/34563) | Keep a CPU floor between readbacks. After GPU measurements begin, require fresh readings for recovery. Restore consecutive approved scale increases with one resize. Avoid ineffective pixel-art cuts. Never treat missing data as a free frame. |
| Fullscreen passes and material recipes | Elide redundant clears and no-op effects. Keep full coverage checks for custom or cutout surfaces. Tone mapping can use one sample instead of five on proven opaque inputs. In a model fixture 528 candidate material reads fell to 72. Frame-level bloom and tone-mapping savings were inconclusive. |

## Run the short comparison

Prepare the dependencies and compiler per the [runner setup](../tools/render-compare/README.md). A baseline checkout needs its own web dependencies and compiler. Omit the baseline option and the `base` entry for just the three current renderers.

```sh
node tools/render-compare/run.mjs --baseline "$BASE" --out "$OUT/first" \
  --width 960 --height 540 --scenes draws,instances --grid 64 --cpu-rate 4 \
  --uncapped --rounds 1 --frames 120 --warmup 16 --batches 8 --batch-size 3
node tools/render-compare/run.mjs --baseline "$BASE" --out "$OUT/reverse" \
  --engines webgl,three,evani,base --scenes instances,draws --grid 64 \
  --width 960 --height 540 --cpu-rate 4 --uncapped --rounds 1 --frames 120 \
  --warmup 16 --batches 8 --batch-size 3
```

Look at the matched-image flags, submitted commands and worst intervals first. Try `--auto-batch false` for direct submission or `--samples 4` for coverage cost. On regular displays omit `--uncapped`. For a busy application, inspect a trace of its own scene before changing quality policy.
