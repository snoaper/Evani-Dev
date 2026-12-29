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

## Cinematic HDR resolve

Use [cinematic.mjs](../crates/evani-render/web/cinematic.mjs) for an external
surface with a perspective camera. The optional graph shades contact in
view space, filters bright light over a floating-point pyramid and finishes
through the active look's `slot_tonemap`. It preserves the host's command
encoder, chosen exposure and canvas. No frame history or GPU readback is
required. One instance represents one camera and one encode per submission.

```js
import {cinematicResolve} from './cinematic.mjs'
const lens = await cinematicResolve(device, {format:'bgra8unorm-srgb', slots})
// After ending the scene render pass, before finishing the encoder
const draws = lens.encode(encoder, {
    color:resolvedHDR, depth, output:canvasView,
    near:.08, far:1600, fovY:Math.PI / 3,
    exposure:1.1, threshold:.85, bloom:.22, contact:.86,
    sunUV:[.43,.28], scatter:.12,
    focus:{distance:2.1, fStop:2.8},
})
device.queue.submit([encoder.finish()])
// At shutdown
lens.dispose()
```

Supply the look's WGSL slot functions as `slots`. The output view must match
`format` and handle the display transfer, usually an sRGB view. The color
texture is filterable, scene-linear and single-sampled, normally rgba16float.
Depth is standard WebGPU perspective with near at zero, far at one and the
same extent as color. Use one or four depth samples, store the depth
attachment and add TEXTURE_BINDING usage to both textures. Resizing or replacing
either input rebuilds the intermediate surfaces. Call `release()` to reclaim
them between uses. The caller retains ownership of inputs and output.

For depth of field, pass `focus` with a positive axial `distance` in metres
in the camera's depth range. Measure along the optical axis. Project an
off-centre subject onto this axis before passing the distance. The defaults
are `fStop:2.8`, `sensorHeight:.024` metres and `maxRadius:22` pixels
(32 maximum). The field of view determines the focal length. Adjusting focus
or aperture reuses the existing surfaces. The lens gathers linear light
before bloom and maps foreground coverage separately, adding two passes.
Transparent objects without depth inherit the focus of the surface behind
them. Omit `focus` or pass `null` for a pinhole view with no focus textures.

`fovY` is in radians. Project the distant light to top-left UV and pass
`sunUV:null` for indoor or behind-camera views. Set `contact` in [0,1].
`clarity`, `grain`, `vignette`, `scatter` and `bloom` can each be set to zero.
The optional grain seed is independent of the stable contact pattern. The
effect only sees geometry in the depth buffer. Use light-space shadows for
off-screen occluders and keep translucent overlays out of depth.

Run the browser [pixel check](../crates/evani-render/web/cinematic.check.mjs)
with `await (await import('./cinematic.check.mjs')).checkCinematic(device)`
on a secure origin. It exercises both sample counts and compares flat, contact,
halo and emitter pixels across an odd-sized image.

## Local lights for external surfaces

[local-lights.mjs](../crates/evani-render/web/local-lights.mjs) bakes a
conservative XZ lookup for stationary spherical lights and finite luminous
tubes. All lengths are in world units. Give a center, linear RGB intensity
at unit distance, positive source radius and a larger reach. The optional
axis runs from center to endpoint. A zero axis makes a sphere. A nonzero
normal selects the emitting side of an otherwise omnidirectional light.

```js
import {localLightGrid, uploadLocalLights, localLightsWGSL} from './local-lights.mjs'
const grid = localLightGrid([
  {center:[0,3,0], axis:[1.8,0,0], normal:[0,-1,0],
   color:[3.2,1.4,.6], radius:.08, reach:8},
], 6)
const emitters = uploadLocalLights(device, grid)
const lightSource = localLightsWGSL(0, 5)
```

Prepend `lightSource` to the receiving shader. Add binding 5 in group 0 as
fragment-visible read-only storage and bind `{buffer:emitters}` there. Choose
different free slots if needed. Use world position, unit surface normal,
unit view direction toward the eye, roughness and diffuse wrap (both 0 to 1)
with `evaniLocalLight(p, n, view, roughness, wrap)`. Combine its linear
`diffuse` and `specular` terms with material albedo and reflectance before
tone mapping. Enable the optional shadow layers below for occlusion.

Build once per set of emitters. A cell size near the typical reach is a
useful starting point. Use `localLightGrid([])` to disable the light
without changing the pipeline. Rebuild the binding when the set changes.
After submitting the last commands using a buffer, its owner must call
`emitters.destroy()`. The [device check](../crates/evani-render/web/local-lights.check.mjs)
compares sphere and tube irradiance, cutoff, direction and cell boundaries.

### Close-range shadows from local lights

[local-shadows.mjs](../crates/evani-render/web/local-shadows.mjs) selects up
to four emitters for extra depth layers. The full grid still lights the
scene. A marginal shadow fades out as it reaches a tie with the fifth light.
Use square layers with WebGPU depth in [0,1], clear depth 1 and a less-equal
comparison sampler. Reserve four consecutive layers at `firstLayer`.

```js
const sources = selectLocalShadows(grid, [x, y, z], {extent: 3.4})
const data = packLocalShadows(sources)
device.queue.writeBuffer(lightViews, 0, data)
const lampCode = localShadowWGSL(0, 8, {depth:'shadows', compare:'shadowSampler', firstLayer:2})
    + localLightsWGSL(0, 5, {shadows:true})
```

Bind a fragment-visible 400-byte uniform at group 0, binding 8 in this
example. Render source `i` to layer `firstLayer + i` before the receiving
pass. Its column-major matrix begins at float `4 + 24*i` of `data` and acts
on the point relative to `sources[i].origin`. For culling, multiply this
matrix by a translation of minus the origin. Supply the subject in world
units. The optional extent sets the half-width at the subject within
angular limits. Capture moving blockers every frame. Upload the result
of `packLocalShadows([])` to clear unused slots when leaving the scene.

One projection at the nearest point on the tube estimates blocker
distance for the soft penumbra. Receivers fade to direct illumination near
the frustum edge. Use [checkLocalShadows](../crates/evani-render/web/local-shadows.check.mjs)
to compare a near-contact edge and a lifted edge on the actual device.

### Skin in world space

Use [skin.mjs](../crates/evani-render/web/skin.mjs) on an external surface
to separate diffuse transport in skin from the reflected lobes of oil and
surface relief. Append `skinWGSL` once to the shader module. It needs no
textures or binding slots. Work in linear light with world units in metres.

```wgsl
let tissue = evaniSkin(detailNormal, smoothNormal, toEye, toLight,
                       roughness, oil, curvature, variance, accessibility);
let reflected = tissue.environment * environment;
let response = (albedo * tissue.diffuse + tissue.gloss) * radiance;
```

Pass unit vectors for both normals and directions. Estimate curvature as
the length of the smooth normal gradient divided by the length of the
world position gradient. Clamp the denominator away from zero. Use local
angular variance of the detailed normal to broaden subpixel highlights.
Oil and hemisphere accessibility range from zero to one. High accessibility
means exposed skin. The direct response includes the cosine and assumes a
unit white diffuse reflector returns the incident light color. Apply shadow
visibility, indirect diffuse illumination and transmission in the host.
Evaluate the [GPU check](../crates/evani-render/web/skin.check.mjs) with
`await (await import('./skin.check.mjs')).checkSkin(device)` for numeric
readback across 257 incident directions, including backlighting.

### Corneal refraction and the iris

Add [ocularWGSL](../crates/evani-render/web/ocular.mjs) to the scene shader.
The functions use no additional bindings. Centre the iris coordinates on the
gaze axis, with the limbus at radius one. Use an orthonormal tangent frame
aligned to increasing U and V on the cornea. Positive local Z is the outward
normal. Transform the unit direction toward the camera into this frame.

```wgsl
let film = evaniCornea(irisUV, tangentView, 5.9 / 8.2, 3.2 / 5.9);
let pixel = max(length(dpdx(film.iris)), length(dpdy(film.iris)));
let iris = evaniIris(film.iris, pigment, seed, .42, pixel);
let tissue = mix(sclera, iris.rgb, iris.a);
let radiance = film.transmission * diffuse * tissue + film.reflectance * environment;
```

The first ratio is iris radius over corneal curvature radius. The second is
anterior chamber depth in iris radii. Pass the ratio of pupil radius to iris
radius as dilation, linear RGB for the stroma, and a stable per-eye seed for
fibre variation. The shader returns coverage separately from colour. The
host supplies the lighting inside the lids, the reflection along the true
surface normal and the sclera. For small light sources, use
`evaniEyeHighlight(dot(reflectionRay, lightDirection), angularVariance, pixelWidth)`.
The width is the angular diameter of a pixel in the reflected image.

Run [checkOcular](../crates/evani-render/web/ocular.check.mjs) on a WebGPU
device to compare refraction with Snell's law, reflected energy with the
unpolarized Fresnel equations, and the pupil and limbus across 256 samples.

### Untextured surfaces in filtered material passes

Include [samplingWGSL](../crates/evani-render/web/sampling.mjs) in the
fragment modules for the primary camera and all reflected, shadow and
probe views that sample a shared material map. Bind the usual normalized
2D colour texture and filtering sampler.

```wgsl
let paint = evaniAlbedo(albedo, filtering, input.uv) * input.tint;
```

A one-texel map reads its single RGBA value exactly. A constant UV on an
atlas uses level zero at the specified coordinate. Other projections keep
the sampler's implicit derivatives, addressing and anisotropy. Call before
divergent branches or fragment discard. Even a non-finite alpha on a small
object can affect a much larger region via reflection filtering or bloom.

Run the [sampling check](../crates/evani-render/web/sampling.check.mjs)
with `await (await import('./sampling.check.mjs')).checkSampling(device)`.
It measures a coloured fallback, constant atlas coordinates, UV strips and
a projected swatch in a floating-point attachment with 8× anisotropy.
