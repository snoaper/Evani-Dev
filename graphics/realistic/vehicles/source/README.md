# Vehicle sources: work in progress

Drafts only. There are no finished GLBs yet.

| File | What it holds |
| --- | --- |
| `surf.py` | Shells, cuts along a curve, folded lips, turned and swept shapes. Plain Python. |
| `parts.py` | Tyres, alloy wheels, brakes, seats, steering wheel and mirrors. |
| `car.py` | `hatchback()`: shape drafted, about 750,000 triangles. |
| `bike.py` | `city()`: shape drafted, about 128,000 triangles. |

Still to do: photographed surfaces, slimming to 100,000 triangles, export through `tools/real.py`, and about 48 more vehicles. Both drafts use X forward and Z up, so turn them to face -Y before export.

Draft pictures on a Mac, without Blender, from a scratch folder:

```sh
swiftc -O <path>/source/draft/view.swift -o view
python3 <path>/source/draft/shot.py car.hatchback
./view hatchback.bin car.png 40 12 1800
```
