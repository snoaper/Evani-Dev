# Genre kits

Ready-made 3D models for many kinds of game, grouped by theme in [library/kits](library/kits). Every model is a plain glTF 2.0 GLB that needs no extension, so it imports with or without the engine. [index.json](library/kits/index.json) lists each one with its genres, search words, size in metres, triangle count and movable parts.

```sh
python3 graphics/library.py find kits sword
python3 graphics/library.py find kits tower-defense
```

## What is in a file

- **Scale and direction.** Units are metres, Y is up, the front faces +Z and the model rests on y = 0.
- **Materials.** Each GLB has PBR materials named for what they are, such as `oak` or `cloth#8c3b3b`. Textured ones embed 512-pixel tileable maps: near-neutral colour, normal, and occlusion, roughness and metalness packed together. The main colour is in `baseColorFactor`, so changing that value recolours the part. Materials named `wear#...` are thin alpha-tested skins that show bare metal through chipped edges.
- **Vertex colour.** `COLOR_0` holds baked ambient occlusion, light grime and, on plants and creatures, the colour itself. Multiply it with the base colour, as glTF asks.
- **Texture coordinates.** Textured materials are mapped in metres, so a different tileable texture keeps the right scale.
- **Movable parts.** Wheels, doors, lids, turrets and similar parts are separate named nodes with their origin at the pivot.
- **Plants, moss and fire.** `foliage()` places cut-out twigs (`spray`, or `needles` for narrow leaves), `cards()` lays any of these pictures by hand, `flame()` uses the glowing `fire` picture, and `moss()` drapes a cushion over whatever was built before it, so call it after the rock or log it grows on.
- **Fur, hair, feathers and eyes.** Build and colour the body first, then call `fur(L, flow, where=...)`: it combs cut-out clumps of hair over the last part and takes its colours. `hair(guides, w, col, centre)` lays locks along guide lines over a plain cap, `plumage(P, D, N, L, W, col, ends)` lays feathers (`feather`, or `barred`), and `eyeball(p, look, r, iris, lid=...)` makes a white, iris, pupil and lids.
- **Cloth.** Besides `cloth` and `canvas` there are `knit`, `denim`, `velvet` and `silk`; `jelly` is a clear `liquid`. Creases in skin, food and wax darken warm, not grey.
- **Limits.** Models have one level of detail and no skeleton or animation. `cargo xtask convert <file.glb> --min-distance <m>` makes the engine's four tiers. Convert only the models a game uses: one takes about four minutes, and without a camera distance its textures come out at full screen size, tens of MB per model.

## Previews

| Batch | Sheet |
| --- | --- |
| 1 | [100 models](previews/kits-01.jpg) |
| 2 | [100 models](previews/kits-02.jpg) |
| 3 | [100 models](previews/kits-03.jpg) |
| 4 | [100 models](previews/kits-04.jpg) |
| 5 | [100 models](previews/kits-05.jpg) |
| 6 | [100 models](previews/kits-06.jpg) |
| 7 | [100 models](previews/kits-07.jpg) |
| 8 | [100 models](previews/kits-08.jpg) |
| 9 | [100 models](previews/kits-09.jpg) |
| 10 | [100 models](previews/kits-10.jpg) |

## Rebuild or extend

The generators are in [library/kits/source](library/kits/source). Use Python 3.13 with the pinned [requirements](library/kits/source/requirements.txt).

```sh
cd graphics/library/kits/source
python3 build.py --only knight-longsword   # one model
python3 build.py --check                   # compare every file with its generator
python3 render.py OUT_DIR 5 200 ../fantasy/*.glb
```

`forge.py` has the shapes, materials and exporter, `shapes.py` the shared sub-assemblies and `batch_*.py` the models. The build reports empty or oversized models and faces of different materials that lie in the same plane. All models are original designs under the [MIT licence](../LICENSE).

### Detail and budgets

The toolkit adds most of the surface quality by itself, so batch files keep using the same functions:

- **Two passes.** `build.py` runs each model once to learn its size, then again with more sides, finer skins and rounder edges where they show. Builders must therefore be repeatable: use `rand` and `pick`, never outside state.
- **Rounded edges.** `box`, `extr`, `cyl` and `lathe` round their own edges. Pass `b=` for a wider or tighter edge and `b=0` for a sharp one.
- **Wear.** `box` and `extr` parts in `enamel`, `metal`, `iron` or `rust` (and aliases such as `gunmetal`) get chipped edges when large enough. Use `paint` for a clean finish.
- **Curves.** Counts of 12 sides or more are raised on large parts. Counts below 12 stay as written, for nuts and faceted shapes.
- **Detail scale.** Patterns have a real size in metres. Write a scale after the kind to change it, as in `leather~.5#6b4226`. Use `hair` for hair and `skin` for skin.
- **Shading.** Large faces are split so occlusion and grime have points to live on, within the triangle budget.
- **Limits.** The build flags more than 60,000 triangles or 3 MB. The 1,000 kits average 35,000 triangles and 2.0 MB, about 2.0 GB in all.
