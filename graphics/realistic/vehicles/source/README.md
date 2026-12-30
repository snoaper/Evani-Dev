# Vehicle sources

Everything here is made by code with the Python standard library: shapes, surfaces and the GLB files. No Blender, no downloads.

| File | What it holds |
| --- | --- |
| `surf.py` | Shells, cuts along a curve, folded lips, turned and swept shapes |
| `parts.py` | Tyres, alloy wheels, brakes, seats, steering wheel and mirrors |
| `slim.py` | Cuts the triangle count and keeps the dense surface's shading |
| `finish.py` | Materials, surfaces drawn in code, the GLB writer and `index.json` |
| `car.py`, `bike.py` | The vehicles. Run a file to build what it holds. |
| `draft/` | `view.swift` draws a finished GLB on a Mac, `look.sh` takes four pictures, `count.py` counts triangles |

While modelling, X points forward, Y left and Z up. The writer turns that into the set's front +Z and Y up.

```sh
python3 car.py
swiftc -O draft/view.swift -o ~/view
VIEW=~/view draft/look.sh family-hatchback /tmp
~/view ../family-hatchback.glb ../previews/family-hatchback.jpg 38 10 960
python3 ../../tools/check.py vehicles
```

## Status

Goal: about 50 vehicles, then five full review rounds over every one, pushing after each update.

| Vehicle | Built | Review rounds done |
| --- | --- | --- |
| family-hatchback | yes | 0 of 5 |
| city-bicycle | yes | 0 of 5 |

Known gaps: the hatchback's cabin floor and boot are open underneath, the seats are plain, and its paint has no dirt or wear. The bicycle's hoses run loosely and its joints have simple weld beads.
