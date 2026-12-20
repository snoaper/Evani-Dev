# Browser scene submission

The [scene encoder](../crates/evani-render/web/scene.mjs) drives an existing graphics surface. Register the surface with `RenderModule::external_surface()` and present through `DrawCallback`. Keep one animation clock. Each callback can encode more than one view. The browser modules are dependency-free ES modules and ship only when an application imports them.

## What stays on the GPU

Use the [visibility module](GPU_VISIBILITY.md) for a large bank of indexed instances that share a pipeline and geometry. Static bounds, instance order, scratch space and the indirect draw parameters remain on the device. Dynamic groups can generate their bounds in an earlier compute pass. Draw bundles capture stable pipelines and buffers. Warm both drawing and compute pipelines before first contact. Visibility count never has to pass back through JavaScript.

Keep the source index stable when order affects coverage. The default stable mode also lets a material use the same instance IDs across sun cascades and colour views. Use unordered compaction only when changing the order cannot change a pixel. Measure before choosing a cutoff for a small batch.

## What remains on the host

Mixed materials, lights, visibility layers, translucent ordering and scene callbacks still need a host. Traverse the visible graph once per camera. Record potential shadow casters **before** clipping the colour view. Each light replays that list with its own mask and frustum. This preserves a tree casting its shadow across a street even when the camera faces away from the tree.

```js
import {scenePipeline,viewQueues} from './scene.mjs'
const queues = viewQueues()
const encoder = scenePipeline(device)
encoder.render(world, camera)
// At teardown
queues.dispose()
```

The application adapter provides these operations.

| Method | Contract |
|---|---|
| `lost()` | Skip all work while the device is unavailable. |
| `createView()` | Return reusable scratch for one nesting level. |
| `begin(v, world, eye, level)` | Acquire the view's state, set `v.active=true` when cleanup is needed, and set the fields below. |
| `background(v, world)` | Add any sky draw to the sorted queue. |
| `depth(v, world, eye)` | For each light view call `encoder.shadow(layerMask, volume, emit)`. The emitter submits a single caster with its own material and clipping hooks. |
| `light(v)`, `transmit(v,world,eye)`, `clear(v,world)` | Prepare lights, any required transmission texture and background. |
| `bind(v,eye,viewport)`, `draw(node,world,eye,geometry,material,group)`, `unbind(v)` | Bind the camera and submit each selected group. Supply a function that does not require a bound receiver for `draw`. |
| `resolve(v,world,eye)`, `end(v,level)` | Complete the target, restore parent state and clear `active`. The latter runs if drawing throws. |

During `begin`, provide `queue=queues.get(world,level)`, a 16-number column-major view projection in `clip`, `frustum`, `geometry.update(node)`, and a light collector with `pushLight`, `pushShadow` and `state.shadowsArray`. Set `sorted`, `shadows` and `receivers` according to the pass. Pass optional `opaqueSort` and `blendSort` comparators. Nodes supply a visibility bit, a layer bit mask, children, transform and bounding sphere. A drawable can also supply material groups, an instance count and its own frustum intersection function. Keep scene changes that add or remove casters outside the depth loop.

## Keeping textures resident

[Frame pairs](../crates/evani-render/web/frame-pair.mjs) provide a colour texture and a second field such as packed depth. Call `resize(width,height)`, then `copy(index,source)` for each input at its point of completion. `bind(pipeline,slot,makeGroup)` caches a binding for the pipeline and temporal slot (0 or 1). The callback receives the two texture views. Keep the remaining resources stable within each slot. Call `release()` on teardown, device loss or resource replacement. Use a single device whenever possible. A cross-API copy can dominate the cost of the scene on some browsers, even when the application never requests a readback.

## Reproducible checks

Run `node --test crates/evani-render/web/*.test.mjs` and the [hardware checks](GPU_VISIBILITY.md#checks). Compare a real scene under matched inputs, including both cold and warm frames. Record frame intervals in addition to issue time. Inspect the displayed image as well as the GPU attachments, since an otherwise valid second swap chain can display a blank image on a browser compositor.

The [Chrome large-scene guide](https://developer.chrome.com/docs/modern-web-guidance/guides/performance/large-scene-rendering) and the [WebGPU specification](https://gpuweb.github.io/gpuweb/) explain indirect draws, render bundle reuse and the pass ordering these techniques rely on.
