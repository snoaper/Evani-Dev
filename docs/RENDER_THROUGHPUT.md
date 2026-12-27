# Reducing transfers and limiting queued work

All three controls are opt-in. Existing games keep their current behavior. A game needs the updated engine and must select the feature or API that fits its renderer. None of these measurements establishes a game FPS multiplier or a new [Three.js comparison](FRAME_STABILITY.md).

## Large static sets in the Rust renderer

Enable `resident-instances` on `evani-render`. It includes `view-lists`, frustum culling and the forward renderer. Build one immutable set at load time. Submit a cheap handle clone on each frame in which the scenery should appear.

```rust
use evani_render::{MeshInstance, RenderWorld, ResidentInstances};

fn load_scenery(trees: Vec<MeshInstance>) -> ResidentInstances {
    ResidentInstances::new(trees)
}

fn draw(rw: &mut RenderWorld, trees: &ResidentInstances, moving: MeshInstance) {
    rw.resident_meshes = Some(trees.clone());
    rw.draw_mesh(moving);
}
```

Replace the handle when scenery changes. Rebuilding it every frame forces a new upload. The set follows ordinary meshes and precedes decals within each mesh kind. Clearing the frame drops that frame's handle. Culling still computes camera and shadow visibility, including extra caster copies. The GPU reconstructs the normal 64-byte vertex records from the immutable set, ordered 32-bit indices and any literal rows.

- Unchanged static order reuses the output with zero instance bytes. A small contiguous edit spanning at most 1/16 of the stream updates just that span.
- Gathering requires 4,096 to 131,072 output rows and up to 131,072 source records. Indices are padded to groups of 64. If the combined indices and literal records exceed a quarter of a full upload, the renderer uses the direct path. Oversize scenes return to gathering at 98,304 rows or below to prevent repeated reallocations around the limit.
- Budget up to 8 MiB for the GPU source and 2 MiB for the edit buffer in addition to the ordinary vertex buffer. CPU memory also holds the submitted set, staging, masks and indices. Activation, replacement and device recovery have a one-time cost.

### Measurements

Apple M5 Max, macOS, Chrome 160 with hardware WebGPU. A short probe used 65,536 pre-staged records, the Rust planner compiled to WebAssembly, the production gather shader and one instanced point draw into a 1×1 target. Each timing is the median of six batches of eight frames with alternating order. Time includes CPU planning and queue drain. It excludes scene creation, culling, the initial 4 MiB upload, readback and presentation. That initial upload took 3.05 ms in this run.

| Input | Bytes per update | Full upload, ms | Resident, ms | Faster pairs |
| --- | ---: | ---: | ---: | ---: |
| Unchanged | 0 | 0.911 | 0.409 | 6/6 |
| Shuffled | 262,144 | 0.953 | 0.502 | 5/6 |
| Shuffled with 655 new rows | 304,064 | 0.964 | 0.560 | 6/6 |
| Rotated order | 262,144 | 0.986 | 0.315 | 6/6 |
| 655 scattered changes | 304,064 | 1.035 | 0.558 | 5/6 |
| One moving row at the end | 64 | 1.000 | 0.272 | 6/6 |
| Every row dynamic, direct fallback | 4,194,304 | 0.945 | 0.989 | 2/6 |

Use ordinary mesh submissions for fully animated scenes. In an earlier design, checking every previous transform before reuse saved the same transfer bytes but made shuffled updates slower. An explicit immutable source removes that scan.

A separate test ran the built-in Rust renderer on a real WebGPU canvas. All 713,568 32-bit values in seven GPU readbacks matched direct uploads. Cases included 6,144 static cubes, a 64-byte moving update, replacing the source, moving the camera to cull 512 cubes and a direct fallback with 2,100 moving cubes. A subsequent unchanged frame performed no instance upload.

## Frequent texture edits in the JavaScript renderer

Use `copyTexturePatches` to apply ordered, tightly packed 2D data textures to one layer before rebuilding its mips once. The receiver is an Evani surface. The optional third argument selects an array layer and defaults to zero. Later patches win where rectangles overlap.

```js
atlas.generateMipmaps = true
atlas.partialMipmaps = true
surface.initTexture(atlas)
surface.copyTexturePatches([
  {source: tileA, x: 0, y: 0},
  {source: tileB, x: 64, y: 0}
], atlas, 0)
```

The target must be an owned `DataTexture` or `DataArrayTexture`. Match the target's format and type. Coordinates refer to the destination on the GPU. As with `copyTextureToTexture`, keep the CPU image current separately if it will be reuploaded. Use an ordinary copy between draws that need to see intermediate states.

Batching works independently of `partialMipmaps`. The latter also applies to single copies and sparse row uploads. It loads existing pixels and restricts shading to one projected rectangle per level on initialized power-of-two 2D layers. Uninitialized layers, odd dimensions, volumes, levels below 1,024 texels and rectangles exceeding 25% of a level use full passes. Scattered rows still skip unused transfer bytes. A wide gap can trigger a full mip pass.

On the same GPU, four adjacent patches on a warm 2,048² RGBA8 texture used four writes and **11 mip passes instead of 44**. Eight pairs of eight groups alternated the original renderer and the candidate. Times run from the first write through queue completion per group.

| Four patches | Separate copies, ms | Batch, ms | Faster pairs |
| --- | ---: | ---: | ---: |
| 64² each, full levels | 1.294 | 0.425 | 8/8 |
| 64² each, partial levels | 1.181 | 0.400 | 8/8 |
| 256² each, partial levels | 1.431 | 0.706 | 8/8 |

Batching produced the repeatable gain. A single 64² edit was effectively flat at 0.338 versus 0.350 ms. Measure partial updates separately on the target GPU. Hardware readback matched full regeneration byte for byte across every tested mip, including overlapping patches, edge pixels, unchanged array layers and flipped rows.

## Limiting outstanding frames

Use this only when older GPU work is delaying newer input. Simulation continues while a busy renderer leaves the previous image on screen. The next admitted draw reads the latest state. An application that needs every frame should leave the limit disabled.

In the **built-in Rust renderer**, enable `gpu-pacing`, then call `world.insert_resource(evani_render::GpuPacing::new(3))` during setup. Read `submitted()`, `skipped()` and `frames_in_flight()` from the resource. The last value reflects the latest render update. Capture overrides and pending readbacks may exceed the cap. A missing resource or zero limit disables tracking. Hosts presenting on an external surface control their own pacing.

In the **JavaScript renderer**, pass the cap to `start`. Include all surfaces and passes for one update inside the same synchronous callback. A full queue returns false immediately without retaining a stale callback. Ordinary render calls outside this wrapper remain under host control.

```js
const session = await start({maxFramesInFlight: 3})
const surface = session.create({canvas})
let skipped = 0
function drawViews() {
  surface.render(scene, camera)
}
function tick(now) {
  updateInputAndSimulation(now)
  if (!session.tryFrame(drawViews, now)) skipped++
  requestAnimationFrame(tick)
}
requestAnimationFrame(tick)
```

Read `session.framesInFlight` for current depth. A zero cap disables tracking. The device owns the queue, so old completions cannot free slots on a replacement device.

### Overload trade-off

Two short trials used opposite test orders. Each offered 132 offscreen draws across six bursts of sixteen requests spaced 1 ms apart, with six animation-frame recovery requests after each burst. Each admitted draw encoded 32 identical compute dispatches. Timing starts at admission and ends when JavaScript observes GPU completion. Only admitted frames have a completion time.

| Limit | Completed, trial 1 / 2 | Skipped, trial 1 / 2 | Completion p99, ms, trial 1 / 2 |
| --- | ---: | ---: | ---: |
| Unrestricted | 132 / 132 | 0 / 0 | 41.72 / 89.58 |
| 2 | 64 / 49 | 68 / 83 | 10.80 / 35.20 |
| 3 | 111 / 76 | 21 / 56 | 10.07 / 40.03 |

The cap reduced the age of completed work at a cost in throughput. These synthetic bursts do not measure display latency. Compare completed FPS, skipped draws and p99 frame intervals together on the intended device before enabling it.
