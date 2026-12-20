# GPU visibility for indexed instances

The [direct WebGPU binding](../crates/evani-render/web/visibility.mjs) accepts a device that already belongs to a game. It runs compute culling, compacts original instance IDs in source order and fills an indexed indirect command. Each camera, reflection or shadow cascade owns a separate list. For a static batch, camera motion uploads only 112 bytes per view. No JavaScript readback or per-instance scene traversal is needed.

This is an opt-in browser module. Ordinary Cargo applications keep their existing render path and download none of its source. Use it with a draw that already has resident per-instance data, for example a storage buffer of world transforms.

## Create a batch

```js
import {createVisibility, frustumPlanes} from './visibility.mjs'

const visibility = await createVisibility(device)
const trees = visibility.batch({
    bounds,            // Float32Array, four floats per instance, world-space x, y, z, radius
    indexCount,        // geometry for one instance
    firstIndex: 0,
    baseVertex: 0,
    margin: 0.05,      // world units
    threshold: 128,
    order: 'stable'
})
const eye = trees.view()
const light = trees.view()
const cameraPlanes = new Float32Array(24)
const lightPlanes = new Float32Array(24)
```

A sphere must enclose the entire animated instance. Include wind, skinning, wobble, displaced vertices and every LOD in its radius. Update changed ranges with `trees.update(firstInstance, changedBounds)`. The first argument is an instance number. The second is a packed `Float32Array` of replacement spheres. Update the actual instance data in the same frame.

For GPU simulation, pass `capacity` instead of `bounds` and write `array<vec4f>` into `trees.spheres` from a compute pass before each cull. Populate all active slots before first use. Supply the active count to `encode`. Recreate a batch if it outgrows its capacity. Multiple views can use the same bounds but retain independent IDs and draw counts.

## Render

Bind `eye.ids` as a vertex buffer with a four-byte `uint32` instance attribute. Here it uses buffer slot 1 and shader location 3.

```js
const instanceLayout = {
    arrayStride: 4, stepMode: 'instance',
    attributes: [{format:'uint32', offset:0, shaderLocation:3}]
}
// Include instanceLayout after the ordinary mesh layout in pipeline.vertex.buffers.
const targets = {colorFormats:[format], depthStencilFormat:'depth24plus'}
function bind(pass, view) {
    pass.setPipeline(pipeline)
    pass.setBindGroup(0, residentMaterialsAndTransforms)
    pass.setVertexBuffer(0, vertices)
    pass.setVertexBuffer(1, view.ids)
    pass.setIndexBuffer(indices, 'uint32')
}
const commands = [eye.bundle(targets, bind)]
```

In the vertex shader the `@location(3) originalId: u32` input indexes the source transforms. The built-in instance index is the compact slot. Alternatively bind `view.ids` as a read-only storage buffer and use `ids[instance_index]`.

```js
const encoder = device.createCommandEncoder()
eye.encode(encoder, frustumPlanes(viewProjection, cameraPlanes), count)
light.encode(encoder, frustumPlanes(lightProjection, lightPlanes), count)
// Submit the shadow pass using light.ids and light.draw(), or its own render bundle.
const pass = encoder.beginRenderPass(colourAttachments)
pass.executeBundles(commands)
pass.end()
device.queue.submit([encoder.finish()])
```

The views write their own camera uniforms using the queue. Submit a frame before encoding another one for the same view. Update shared sphere buffers before encoding any dependent passes. Keep the bundle descriptor and binder function unchanged for a cache hit. After swapping a pipeline, geometry buffer or bind group call `view.invalidate()`, then record and use a replacement bundle. For transient passes call `bind(pass, eye)` and `eye.draw(pass)` directly.

`frustumPlanes` takes a flat column-major projection times view matrix. It uses clip depth zero to one in either depth direction. Its optional third parameter selects negative-one-to-one clip depth. You can also pass six packed inward-facing planes directly. The binding normalizes the equations and skips degenerate planes such as an infinite far clip. The conservative margin and a floating-point allowance keep grazing surfaces. Use the actual jittered projection for the current view.

## Tradeoffs

- With `count <= threshold`, or with null planes, the draw submits the original IDs in order. The hardware clipper still tests every primitive. Set the threshold to zero to compact all nonempty batches. A zero count clears the command.
- Stable compaction classifies four instances per invocation. One 128-lane group handles up to 512 instances with an exclusive scan. Larger lists add two dispatches to scan the page totals and scatter the IDs. The intermediate memory is 516 bytes per page per view. The largest page-count scan covers 65,535 pages, subject to the device's buffer limits.
- For geometry where ordering cannot affect any pixel, `order: 'unordered'` reserves ranges with atomic additions in one dispatch. Avoid this for blending, coplanar surfaces or any order-dependent effect. Stable compaction preserves input order and does no distance sorting.
- A separate list per view lets the sun retain off-camera casters. Cull shadows against the full light volume, including any padding for shadow filters.
- On device loss discard the binding and reconstruct it against the new device. Call `view.dispose()` to release one list, `trees.dispose()` to release all its lists and bounds, or `visibility.dispose()` to release the entire set of batches.

## Checks

```sh
cargo test -p evani-render --test visibility_wgsl
node --test crates/evani-render/web/visibility.test.mjs
node crates/evani-render/web/visibility-gpu.mjs
```

The first two checks run without graphics hardware. The last uses Playwright and hardware Chromium in a private loopback page. It compares every rendered ID and indirect argument to a CPU reference, exercises dirty updates and two cameras, and checks reuse of cached bundles. It separately measures issue time and total queue-drained wall time for point draws. This is a focused backend measurement. Profile a game's real geometry, materials and target devices before enabling a strategy by default.
