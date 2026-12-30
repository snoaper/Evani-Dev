# Living and dining room

55 pieces of furniture made entirely from code: meshes, folds, wood grain, leather, cloth and marble all come from the Python files in [source](source). Nothing here uses a modelling program, a photograph or an outside model.

```sh
python3 -m pip install -r source/requirements.txt
python3 source/build.py                          # every model; add ids to build only those
THREE_DIR=/path/to/three node source/view.mjs previews 480 oak-bookcase.glb   # picture (needs playwright and three)
```

| File | Holds |
| --- | --- |
| `core.py` | Vectors, smooth normals, the cloth solver, baked occlusion and the GLB writer |
| `surfaces.py` | Seamless colour, normal and roughness maps for 24 materials |
| `kit.py` | Joinery, turning, upholstery, books and other props |
| `seating.py`, `chairs.py`, `tables.py`, `storage.py`, `hearth.py` | The models |

Doors, drawers, lids, wheels, clock hands and similar parts are separate nodes with the origin at the hinge or slide. `COLOR_0` holds baked occlusion, to be multiplied with the base colour.

## Where they fall short of real life

- The fireplaces have embers and logs but no flames; add fire as an effect in the scene.
- The mirror reflects only the environment light, not the room, unless the engine adds a reflection.
- Cushions are softer and smoother than sat-on cloth; there are few sharp creases.
- Fireplaces are meant to stand against a wall. Their backs are plain.
