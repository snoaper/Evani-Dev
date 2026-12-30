# Lexi-assets collection

## Recovered graphics

Pick a working asset or a source version below. The GLBs and PNGs are ordinary files you can import without the engine. The renderer modules assume the host interfaces described here.

| Collection | Contents and integration |
| --- | --- |
| [Street meshes](library/streets/meshes) | 21 GLBs including balconies, windows, mouldings, sculpture and stone. The [exporter](library/streets/bake.mjs) uses Node 24 and Three.js 0.187.0. Run with `--check` to compare exports. |
| [Street graphics](library/streets) | Procedural geometry, weather, lighting and post-processing. The shaders use host uniforms. Keep the relative import of `urban/clay.js` intact. |
| [Surface maps](library/material-fields) | Ten 256² material sheets in lime, stone, wood, steel, bark, grit, glass, cloth, clay and leaf order. RG stores slope, B albedo variation and A feature data. The 512² armour map uses RG slope, B coating loss and A roughness. Import as linear data without premultiplication. Run `node graphics/library/material-fields/bake.mjs --check` with Node 22.2 or newer. |
| [Material and impact sources](library/material-fields) | The detail ladder needs Three.js and meshoptimizer/simplifier. The plume shader pair uses instanced geometry, an info vec4 and JET or PARTICLE defines. |
| [Maritime](library/maritime) | Ocean FFT, ship fittings, deck crew, spray, smoke, snowfall and lighting. Import WGSL as text and pair common.wgsl with ocean.wgsl. Shipyard modules need a mesh builder. Three new adapters connect the recovered modules. The marine credit below also applies here. |
| [Weather and surface effects](library/weathering) | 18 newly authored WGSL ports of earlier techniques, including skin, hair, fabric, wet paving, mist, rain, ripples, salt crust and contact shadows. Each is independently usable. |
| [Built environment](library/built-environment) | Three.js modules covering housing, paving, desert rock, planting, lighting and signs. Supply renderer or batch callbacks where specified. Small prop stamps support digits 0 through 6. |
| [Characters](library/characters) | Scout source art, mesh and animated version, plus a rigged Everyday model without the upstream animation tracks. Keep the [character credits](MESH-NOTICE.md). |
| [Art and backgrounds](library/concepts) | Original generated PNGs including machine concepts, stone studies, landscape plates and robot cutouts. |
| [Landscapes and skies](library/landscapes) | 105 GLSL ES sources for forests, coasts, volcanic terrain, lunar landscapes, planets and post-processing. Plain variants use fewer effects. Supply GLSL ES 3.00 headers and host uniforms. |
| [Commons archive](COMMONS.md) | 309 Rust and WGSL source versions and 12 rendered views, grouped by round. The linked index records the author model and original file locations. |

For the landscape shaders, resolve bay, surf, moon, craters, parts, shade and shadow by filename. Use space/place.glsl for elsewhere, volcanic/paint.glsl for hellpaint, [atmosphere/light.glsl](library/glsl/atmosphere/light.glsl) for light and [cavern/hell.glsl](library/glsl/cavern/hell.glsl) for hell.

### How these files were verified

Historical code was matched to AI generation records, sometimes across multiple edits. Some modules have new exports, adapters or remapped imports to separate them from their original host. Art was compared against recorded image output or the source project's generation records. Generated exports were checked against their source generators. The signed receipts bind the published bytes and paths to a trusted recorder. The source archive retains multiple versions for comparison. Host-dependent snippets need integration before use.

## Ready to import

- [Genre kits](KITS.md) are models for many kinds of game, from fantasy and science fiction to city, food, sport and creatures.
- [32 GLB meshes](library/grass/meshes) include 31 grass patches and a four-sided [window building](library/grass/meshes/window-building.glb). Use a glTF 2.0 loader. Run `node graphics/library/grass/bake.mjs` to regenerate them with seed 31057.
- [16 PNG maps](library/city/textures) cover asphalt, brick, grass, ocean and soil. Each 256 × 256 set includes sRGB albedo, an OpenGL +Y normal map and linear 16-bit height. Use the 512 × 512 mineral texture as packed data. Run `node graphics/library/city/bake.mjs --check` with Node 22.2 or newer to verify the export. Omit the flag to rebuild.
- [Surface fields](library/surfaces/field.mjs), [grass geometry](library/grass/lawn-grass.mjs) and [window façades](library/grass/window-facade.mjs) accept seeds and return typed arrays. [Rust lawn profiles](library/lawns/mod.rs) provide 27 species with dimensions in metres and linear RGB. Use Rust edition 2021 or newer.

## Renderer integration

[Street generators](library/city) build plane trees, leaf litter and stone arcades. The [urban collection](library/urban) includes sculpture, aircraft, seats, geometry utilities, particle shading and a shadow cache. Use ES modules and Three.js r187 for modules importing `three`. Some functions take host callbacks. Aircraft use an instancer, seats need a batch with part and pipe methods, and portrait helpers need indexed geometry and binding data. The armour material includes a fallback when no wear atlas is supplied. The particle functions expect caller-provided sampling and noise.

[Marine graphics](library/marine) include a four-belt sea grid, foam noise mipmaps, hull waterlines, wake, sky and lighting. Pair [CPU waves](library/marine/waves.mjs) with [WGSL waves](library/marine/waves.wgsl). To use the archived sky, add the exported `oceanShaderPlugin` from [shader-source.mjs](library/marine/shader-source.mjs) to esbuild or pass the WGSL text through `oceanWGSL` before compilation. This renames the reserved word `where`. Supply WebGPU buffers and the noise texture to makeSky. The light, wake, fx-soft and fx-over snippets need the host frame, bindings and helper functions.

[WGSL materials](library/materials) cover fabric, hair, paint, road markings, rain on glass, smoke and atmospheric light. [GLSL ES snippets](library/glsl) cover sky, shore, stone, caverns, planets and post-processing. These are integration sources. Provide GLSL ES 3.00 declarations, matching vertex outputs, uniforms and samplers. Expand `<light>` with atmosphere/light.glsl and `<elsewhere>` with planet/place.plain.glsl. Include bay before sea. Split blot.glsl at `//@move`. Caverns use light, hell and ease in order with vec4 uDay[2]. The surface helpers expect Spot, bay lighting and chip noise. For portable descending ramps in sea and hell, replace reversed smoothstep edges with `1.0 - smoothstep(low, high, x)`.

## First collection provenance

The historical collection comprises 13 urban modules, 17 GLSL sources, 11 marine sources and five Rust lawn tables. Their bytes match recorded AI outputs. These can be earlier versions than the ones in production. New ports, adapters and exporters have separate signatures. The models and maps are deterministic exports of AI-generated code. Their signatures bind the exported file bytes and library paths. Session records and host applications stay private.

The marine sources retain the MIT terms in the [project licence](../LICENSE). Copyright (c) the authors of the game `cost-of-war`.
