# What Evani can learn from MapSynth

[MapSynth](https://github.com/xirtus/Mapsynth/tree/f214b8ba8571c7a2834779e0368d5d0a961302d5), formerly Matsynth, is most useful to Evani as a reference for offline material generation, quality checks and precomputed shadows. This study used the source at `f214b8ba` and Evani's own cobble and brick procedures. It introduces no dependency, third-party textures, shader changes or new art.

**First choice for low-resource hardware** is to test how coarse mip levels preserve lighting. A CPU experiment using just one extra number per level reduced the diffuse error in 62 of 66 cases. Eight-direction horizon maps also look promising for a few nearby surfaces, at a higher storage cost.

## What the presets show

The [fitter](https://github.com/xirtus/Mapsynth/blob/f214b8ba8571c7a2834779e0368d5d0a961302d5/src/fit.rs#L119-L132) calibrates color and roughness, then scores brightness and slope spectra, mean tilt and optional directional grain. The [stack checks](https://github.com/xirtus/Mapsynth/blob/f214b8ba8571c7a2834779e0368d5d0a961302d5/src/stack.rs#L180-L223) also test whether normals describe the height field and whether color already contains lighting.

The [120 stored recipes](https://github.com/xirtus/Mapsynth/tree/f214b8ba8571c7a2834779e0368d5d0a961302d5/presets) comprise 22 bark, 35 rock, 35 ground and 28 masonry presets. The texts total 160,498 bytes. All use seed 7. Their stored scores have median brightness and slope distances of 3.32 and 3.91 dB. Using 2 dB as a screening threshold, 16 recipes came under it for brightness and two for both metrics. These are stored fit results for a particular seed and target, with no independent perceptual rating.

For example, [forest ground](https://github.com/xirtus/Mapsynth/blob/f214b8ba8571c7a2834779e0368d5d0a961302d5/presets/forrest_ground_01.preset#L20) records a 1.93 dB brightness distance, 7.34 dB slope distance and 8.56° mean tilt error. A close color match can still light very differently. Check grazing light, tiling and relief after packing at the mips a player will see.

## Experiment 1. What changes the light on Evani's own materials?

The [procedural relief bake](../crates/evani-material-proc/src/relief/bake.rs) derives slopes from heights, averages the slopes and heights separately, and packs two 7-bit slopes, 6-bit height and 4-bit roughness alongside color. This is separate from the [ground texture converter](../tools/evani-convert/src/groundtex.rs#L145-L190), which already accounts for filtered normal length in specular roughness.

An isolated CPU probe generated the default cobble and brick at 128² and 256². Re-encoding all 218,432 texels across 26 levels exactly reproduced the engine data. At 256², slope packing changed normals by 0.71° RMS on cobble and 0.57° on brick. At the 32² mip from that bake, the averaged slopes differed from slopes derived from the averaged heights by 15.45° and 14.23° respectively **before** packing. Differentiating a coarser signal and averaging existing derivatives give different results. This alone does not establish which looks better.

For a lighting reference, average the full-resolution diffuse cosine term `max(0, N·L)` over each output texel. Compare with shading once at the coarser mip across 16 evenly spaced azimuths. At 10° sun on the 32² cobble mip, the RMS difference from filtering alone was 0.07674 on a 0–1 scale. Slope quantization alone changed that mip's result by 0.00784. These diagnostics isolate different effects and should not be added.

### Can one number per mip help?

For each footprint, average the full-resolution **unit normals**, then take the length of that average. A low length indicates varying directions. The cheap version averages these lengths across the mip and quantizes the result to one byte for the level. This costs six values for the six lower mips of the 256² bake, before alignment. The more expensive version stores a byte at each lower-mip texel, 21,840 bytes per material.

The independent test approximates the distribution of the cosine with a uniform interval. With decoded normal cosine `c` and stored length `r`, use center `m = r*c` and half-width `h = sqrt(1.5*(1-r*r)*max(0,1-c*c))`. The average positive part is zero below the interval, `m` where the whole interval is positive, and `(m+h)²/(4h)` where it crosses zero. For zero width use `max(0,m)`. This is a proposed Evani experiment, distinct from MapSynth's implementation.

| 256² bake, 32² mip | Current RMS error | One byte per level | One byte per texel |
| --- | ---: | ---: | ---: |
| Cobble, 10° | 0.0770 | 0.0536 | 0.0404 |
| Cobble, 20° | 0.0756 | 0.0403 | 0.0339 |
| Brick, 10° | 0.0702 | 0.0475 | 0.0360 |
| Brick, 20° | 0.0907 | 0.0577 | 0.0415 |

Across both resolutions, all non-base levels and 10°, 20° and 55° sun, both variants improved 62 of 66 comparisons. Simply attenuating by the local length improved 42. The four regressions for the level-wide approximation were 4² and 8² brick under 20° sun. The largest changed RMS error from 0.0090 to 0.0192. These results omit color, visibility, specular light, motion and the cost of the shader. Validate on a moving camera and different materials before changing rendering.

## Experiment 2. How many horizon directions are useful?

[MapSynth's horizon shader](https://github.com/xirtus/Mapsynth/blob/f214b8ba8571c7a2834779e0368d5d0a961302d5/src/shaders/horizon_sun.wgsl#L5-L15) interpolates two neighboring azimuths and compares the horizon with sun elevation. The [published example](https://github.com/xirtus/Mapsynth/blob/f214b8ba8571c7a2834779e0368d5d0a961302d5/examples/horizon_gpu.rs#L11-L36) measures a compute workload in isolation.

An independent CPU check used Evani's packed 128² heights, physical tile sizes and wrapping. It compared one byte per direction per texel against direct height sampling at 64 off-grid azimuths and two elevations. Each material and elevation gave 1,048,576 hard shadow decisions. Halving the reference step from 1/16 to 1/32 of the shorter texel pitch changed at most 0.017% of them.

| Directions | Storage per 128² tile, no mips | Mean disagreement with direct self-shadowing |
| ---: | ---: | ---: |
| 4 | 64 KiB | 6.35% |
| 8 | 128 KiB | 2.61% |
| 16 | 256 KiB | 0.98% |

At 10° sun on cobble, the eight-direction version shaded 46.08% of samples versus 44.50% for the reference. It added shadows on 2.63% and missed shadows on 1.06%. A 16-direction 1,024² tile would use 16 MiB before mips. Start with one near tile and check temporal stability, transitions between mips, soft edges and GPU time. The table measures self-shadow agreement only.

## Other decisions

- **Prefer offline conversion.** The [exporter](https://github.com/xirtus/Mapsynth/blob/f214b8ba8571c7a2834779e0368d5d0a961302d5/src/material.rs#L73-L96) writes color, OpenGL normals, roughness and normalized 16-bit displacement. Record the physical tile dimensions and height range separately. Ambient occlusion needs an independent source. Recipe bytes exclude generation, intermediate fields and final textures.
- **Keep moving shadows separate.** [Sun-time maps](https://github.com/xirtus/Mapsynth/blob/f214b8ba8571c7a2834779e0368d5d0a961302d5/src/object.rs#L307-L345) retain one interior shadow interval. Multiple crossings can lose detail. Five RGBA8 seasonal layers at 1,024² cost 20 MiB per receiver. The [sphere-and-ground test](https://github.com/xirtus/Mapsynth/blob/f214b8ba8571c7a2834779e0368d5d0a961302d5/tests/object.rs#L116-L155) has a narrower scope than a full moving scene.
- **For loading stability**, first investigate baking Evani's existing [sun cones](../crates/evani-render/src/model/sun.rs#L2078) during conversion. Compare first-visible and tier-switch timings against the [current runtime bake and upload](../crates/evani-render/src/gpu/models.rs#L661). Preserve a fallback for mismatched LODs, poses or versions. No loading or frame-rate improvement is claimed from this suggestion.
