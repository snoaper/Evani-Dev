# GPU ocean fields

Use this optional part of `evani-material-nature` when a game wants to supply its own water mesh and lighting. It computes a wind sea, independent swell, vertical velocity, slopes and persistent whitewater. The fields remain on the device. Existing water rectangles, ellipses and `spectral-sea` continue to work independently.

## Enable the producer

In a new game made from the sandbox template, add the part to the module list in `evani.toml`.

```toml
[modules]
nature = ["gpu-ocean"]
```

For an older app, forward these Cargo features and make sure the optional dependency is present.

```toml
[dependencies]
evani-material-nature = { workspace = true, optional = true }

[features]
nature = ["dep:evani-material-nature"]
nature-gpu-ocean = ["nature", "evani-material-nature/gpu-ocean"]
```

Register `evani_material_nature::NatureModule::new()` after the renderer, before your consuming world draw. The game must enable `material.nature.gpu_ocean.enabled` and leave `material.nature.enabled` on. The first switch defaults to false. Registration alone does not allocate textures or put any pixels on screen.

Clone the `evani_material_nature::gpu_ocean::GpuOcean` resource from the world. The producer registers a `WorldDraw` and encodes its compute work in `prepare`. On wasm32, ask the handle for `views()` after that step. Skip your water draw if it returns `None`. Bind the current views in your own pipeline. The surface alternates between two textures. If caching bind groups, key them by both `generation` and `surface_index`. Release old groups when the device or generation changes.

## Sample the fields

Both views are 256 × 256 × 3 arrays of RGBA16Float. Use a linear repeating sampler and sum the displacements from layers of length 512, 96 and 16 metres. Fade the finer displacements as the mesh spacing grows. The two slope channels can still supply shading detail beyond the displaced range. The displacement texture has one mip and the surface texture has nine.

| View | R | G | B | A |
|---|---|---|---|---|
| displacement | X shift, m | Z shift, m | height, m | vertical speed, m/s |
| surface | X slope | Z slope | horizontal Jacobian | foam coverage |

```wgsl
// 'displacement' is texture_2d_array<f32>. Use explicit LOD in the vertex stage.
fn offsetAt(xz: vec2f, oceanSampler: sampler) -> vec3f {
    let lengths = array<f32, 3>(512., 96., 16.);
    var d = vec3f(0.);
    for (var layer = 0; layer < 3; layer++) {
        let uv = xz / lengths[layer] + vec2f(0.5 / 256.);
        let wave = textureSampleLevel(displacement, oceanSampler, uv, layer, 0.);
        d += wave.xzy;
    }
    return d;
}
```

The field coordinates are horizontal. Evani draws with Y up, so the two horizontal channels conventionally correspond to X and Z. On a Z-up host they correspond to X and Y. Read a surface normal as `normalize(vec3f(-slope.x, 1., -slope.y))` in the Y-up convention. Combine whitewater coverage by the union of the three masks. The Jacobian describes the compression of one layer, so adding the three Jacobians is not meaningful.

## Tuning

All controls share the prefix `material.nature.gpu_ocean.`. Wind speed is in m/s at 10 m above the surface. Both direction controls indicate travel from +X toward +Z in degrees. The seed retains its complete 32-bit pattern.

| Name | Default | Meaning |
|---|---:|---|
| enabled | false | Enable the producer |
| seed | engine default | Stable random wave phases |
| wind_speed | 12.4 | Local wind, m/s |
| wind_direction | 137 | Local wave travel |
| swell_height | 1.85 | Significant swell height, m |
| swell_period | 10.6 | Swell peak period, s |
| swell_direction | 172 | Remote swell travel |
| chop | 1.02 | Horizontal displacement gain |
| foam | 1 | Whitewater generation gain |

This is a periodic deep-water model. It does not simulate flooding, resolve shorelines or perform gameplay collision. Rendered foam depends on the sequence of timesteps. Reset history when rewinding or changing seeds.

## Direct WebGPU binding

The dependency-free [browser binding](../crates/evani-material-nature/web/gpu-ocean.mjs) consumes the same [WGSL source](../crates/evani-material-nature/shaders/gpu-ocean/fft.wgsl) as the Rust provider. Use it with an existing GPUDevice and an unsigned seed. Load the shader text with a bundler or fetch it once from the same origin. Check that the device and shader loaded before use.

```js
import { makeFFT } from './web/gpu-ocean.mjs';

const response = await fetch('./shaders/gpu-ocean/fft.wgsl');
if (!response.ok) throw new Error('Cannot load ocean shader');
const ocean = makeFFT(device, await response.text(), worldSeed);

function render(time, dt, wind, swell, reset) {
    const encoder = device.createCommandEncoder();
    ocean.step(encoder, {
        time, wind: wind.speed, windX: wind.x, windY: wind.z,
        swell: swell.height, swellPeriod: swell.period,
        swellX: swell.x, swellY: swell.z, chop: 1.02, foam: 1
    }, dt, reset);
    drawSea(encoder, ocean.displacement, ocean.surface);
    device.queue.submit([encoder.finish()]);
}
```

Use normalized directions and seconds for both time and dt. Read the current surface after each step. Submit each frame before encoding another one, since the uniform buffer is shared. Call `ocean.dispose()` at teardown. Recreate it for a new GPUDevice or seed. The binding is for browser consumers of the module and is not included in game downloads by Cargo.

## Validation

Run `cargo test -p evani-material-nature --features gpu-ocean`, `cargo check -p evani-material-nature --features gpu-ocean --target wasm32-unknown-unknown` and `node --test crates/evani-material-nature/web/gpu-ocean.test.mjs`. Native tests check WGSL validation, entry point bindings, host uniform layout and lifecycle. The JavaScript tests check dispatch order and history without a browser. Use a real WebGPU adapter to check the rendered result.
