# Vehicle sources

Everything here is made by code with the Python standard library: shapes, surfaces and the GLB files. No Blender, no downloads.

| File | What it holds |
| --- | --- |
| `surf.py` | Shells, cuts along a curve, folded lips, turned and swept shapes |
| `parts.py` | Tyres, alloy wheels, brakes, seats, steering wheel and mirrors |
| `slim.py` | Cuts the triangle count and keeps the dense surface's shading |
| `finish.py` | Materials, surfaces drawn in code, the GLB writer and `index.json` |
| `car.py` | Builds anything with a car-like shell from a design: `python3 car.py family-hatchback` |
| `car_designs.py`, `van_designs.py`, `truck_designs.py`, `bus_designs.py` | The designs that `car.py` builds |
| `bike.py`, `moto.py` | Bicycles, motorcycles and the scooter |
| `misc.py` | Tractor, forklift, quad, golf cart, trailer, boat and small things |
| `draft/` | `view.swift` draws a finished GLB on a Mac, `look.sh` takes four pictures, `count.py` counts triangles, `solid.py` tests that shapes face outward, `all.sh` rebuilds everything |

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

All 50 first drafts are built.

| Vehicle | Review rounds done |
| --- | --- |
| ambulance | 1 of 5 |
| bmx-bicycle | 1 of 5 |
| box-trailer | 1 of 5 |
| box-truck | 1 of 5 |
| camper-van | 1 of 5 |
| caravan | 1 of 5 |
| childs-bicycle | 1 of 5 |
| city-bicycle | 1 of 5 |
| city-bus | 1 of 5 |
| city-car | 1 of 5 |
| classic-saloon | 1 of 5 |
| coach | 1 of 5 |
| compact-suv | 1 of 5 |
| concrete-mixer | 1 of 5 |
| cruiser-motorcycle | 1 of 5 |
| curtain-truck | 1 of 5 |
| dirt-motorcycle | 1 of 5 |
| double-decker-bus | 1 of 5 |
| electric-bicycle | 1 of 5 |
| electric-scooter | 1 of 5 |
| estate-car | 1 of 5 |
| executive-saloon | 1 of 5 |
| family-hatchback | 1 of 5 |
| farm-tractor | 1 of 5 |
| fire-engine | 1 of 5 |
| folding-bicycle | 1 of 5 |
| forklift | 1 of 5 |
| golf-cart | 1 of 5 |
| minibus | 1 of 5 |
| motor-scooter | 1 of 5 |
| mountain-bicycle | 1 of 5 |
| naked-motorcycle | 1 of 5 |
| off-roader | 1 of 5 |
| panel-van | 1 of 5 |
| parcel-van | 1 of 5 |
| pickup-truck | 1 of 5 |
| police-car | 1 of 5 |
| quad-bike | 1 of 5 |
| road-bicycle | 1 of 5 |
| roadster | 1 of 5 |
| rowing-boat | 1 of 5 |
| semi-tractor | 1 of 5 |
| skateboard | 1 of 5 |
| sports-coupe | 1 of 5 |
| sports-motorcycle | 1 of 5 |
| tandem-bicycle | 1 of 5 |
| taxi | 1 of 5 |
| tipper-truck | 1 of 5 |
| wheelbarrow | 1 of 5 |
| wheelchair | 1 of 5 |

Known gaps: cabins are simple, motorcycles and lorries need finer parts, and flat panels are smoother than real pressed steel.
