# Lexi-assets collection

## Ready to import

- [32 GLB meshes](library/grass/meshes) include 31 grass patches and a four-sided [window building](library/grass/meshes/window-building.glb). Use a glTF 2.0 loader. Run `node graphics/library/grass/bake.mjs` to regenerate them with seed 31057.
- [16 PNG maps](library/city/textures) cover asphalt, brick, grass, ocean and soil. Each 256 × 256 set includes sRGB albedo, an OpenGL +Y normal map and linear 16-bit height. Use the 512 × 512 mineral texture as packed data. Run `node graphics/library/city/bake.mjs --check` with Node 22.2 or newer to verify the export. Omit the flag to rebuild.
- [Surface fields](library/surfaces/field.mjs), [grass geometry](library/grass/lawn-grass.mjs) and [window façades](library/grass/window-facade.mjs) accept seeds and return typed arrays. [Rust lawn profiles](library/lawns/mod.rs) provide 27 species with dimensions in metres and linear RGB. Use Rust edition 2021 or newer.

## Renderer integration

[Street generators](library/city) build plane trees, leaf litter and stone arcades. The [urban collection](library/urban) includes sculpture, aircraft, seats, geometry utilities, particle shading and a shadow cache. Use ES modules and Three.js r187 for modules importing `three`. Some functions take host callbacks. Aircraft use an instancer, seats need a batch with part and pipe methods, and portrait helpers need indexed geometry and binding data. The armour material includes a fallback when no wear atlas is supplied. The particle functions expect caller-provided sampling and noise.

[Marine graphics](library/marine) include a four-belt sea grid, foam noise mipmaps, hull waterlines, wake, sky and lighting. Pair [CPU waves](library/marine/waves.mjs) with [WGSL waves](library/marine/waves.wgsl). To use the archived sky, add the exported `oceanShaderPlugin` from [shader-source.mjs](library/marine/shader-source.mjs) to esbuild or pass the WGSL text through `oceanWGSL` before compilation. This renames the reserved word `where`. Supply WebGPU buffers and the noise texture to makeSky. The light, wake, fx-soft and fx-over snippets need the host frame, bindings and helper functions.

[WGSL materials](library/materials) cover fabric, hair, paint, road markings, rain on glass, smoke and atmospheric light. [GLSL ES snippets](library/glsl) cover sky, shore, stone, caverns, planets and post-processing. These are integration sources. Provide GLSL ES 3.00 declarations, matching vertex outputs, uniforms and samplers. Expand `<light>` with atmosphere/light.glsl and `<elsewhere>` with planet/place.plain.glsl. Include bay before sea. Split blot.glsl at `//@move`. Caverns use light, hell and ease in order with vec4 uDay[2]. The surface helpers expect Spot, bay lighting and chip noise. For portable descending ramps in sea and hell, replace reversed smoothstep edges with `1.0 - smoothstep(low, high, x)`.

## Provenance

The historical collection comprises 13 urban modules, 17 GLSL sources, 11 marine sources and five Rust lawn tables. Their bytes match recorded AI outputs. These can be earlier versions than the ones in production. New ports, adapters and exporters have separate signatures. The models and maps are deterministic exports of AI-generated code. Their signatures bind the exported file bytes and library paths. Session records and host applications stay private.

The marine sources retain the MIT terms in the [project licence](../LICENSE). Copyright (c) the authors of the game `cost-of-war`.
