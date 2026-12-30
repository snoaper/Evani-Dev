# Kitchenware generators

Every shape and surface here is made by code. `forge.py` has the shape tools, node materials, baking and GLB writer, `surfaces.py` the shared metals, woods, glazes and glass, and `models_*.py` the models. Blender (`bpy`) is only a build tool: no .blend file, scan or photograph is used.

```sh
~/real/bin/pip install -r ../../tools/requirements.txt scikit-image==0.26.0
~/real/bin/python build.py --jobs 3            # all models
~/real/bin/python build.py wine-glass apple    # some models
```

Glass is alpha blended so any reader can draw it, and also carries the optional transmission and IOR extensions.
