# Genre kits

Ready-made 3D models for many kinds of game, grouped by theme in [library/kits](library/kits). Every model is a plain glTF 2.0 GLB that needs no extension, so it imports with or without the engine. [index.json](library/kits/index.json) lists each one with its genres, search words, size in metres, triangle count and movable parts.

```sh
python3 graphics/library.py find kits sword
python3 graphics/library.py find kits tower-defense
```

## What is in a file

- **Scale and direction.** Units are metres, Y is up, the front faces +Z and the model rests on y = 0.
- **Materials.** Each GLB has PBR materials named for what they are, such as `oak` or `cloth#8c3b3b`. Textured ones embed small tileable greyscale detail and normal maps. The colour is in `baseColorFactor`, so changing that value recolours the part.
- **Vertex colour.** `COLOR_0` holds baked ambient occlusion and, on plants and creatures, the colour itself. Multiply it with the base colour, as glTF asks.
- **Texture coordinates.** Textured materials are mapped in metres, so a different tileable texture keeps the right scale.
- **Movable parts.** Wheels, doors, lids, turrets and similar parts are separate named nodes with their origin at the pivot.
- **Limits.** Models have one level of detail and no skeleton or animation. `cargo xtask convert <file.glb>` makes the engine's tiers.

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
