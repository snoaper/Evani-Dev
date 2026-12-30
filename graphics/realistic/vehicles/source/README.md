# Vehicle sources

Everything here is made by code with the Python standard library: shapes, surfaces and the GLB files. No Blender, no downloads.

| File | What it holds |
| --- | --- |
| `surf.py` | Shells, cuts along a curve, folded lips, turned and swept shapes |
| `parts.py` | Tyres, alloy wheels, brakes, seats, steering wheel and mirrors |
| `glyph.py` | Made-up number plates and lit route numbers |
| `cabin.py` | Dashboard, dials, screen, vents, gear lever, door trims and pedals |
| `fittings.py` | Bolts, hoses, catches, straps and lamps for the vehicles in misc.py |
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
| ambulance | 2 of 5 |
| bmx-bicycle | 2 of 5 |
| box-trailer | 3 of 5 |
| box-truck | 2 of 5 |
| camper-van | 2 of 5 |
| caravan | 2 of 5 |
| childs-bicycle | 2 of 5 |
| city-bicycle | 2 of 5 |
| city-bus | 2 of 5 |
| city-car | 2 of 5 |
| classic-saloon | 2 of 5 |
| coach | 2 of 5 |
| compact-suv | 2 of 5 |
| concrete-mixer | 2 of 5 |
| cruiser-motorcycle | 3 of 5 |
| curtain-truck | 2 of 5 |
| dirt-motorcycle | 3 of 5 |
| double-decker-bus | 2 of 5 |
| electric-bicycle | 2 of 5 |
| electric-scooter | 3 of 5 |
| estate-car | 2 of 5 |
| executive-saloon | 2 of 5 |
| family-hatchback | 2 of 5 |
| farm-tractor | 3 of 5 |
| fire-engine | 2 of 5 |
| folding-bicycle | 2 of 5 |
| forklift | 3 of 5 |
| golf-cart | 3 of 5 |
| minibus | 2 of 5 |
| motor-scooter | 3 of 5 |
| mountain-bicycle | 2 of 5 |
| naked-motorcycle | 3 of 5 |
| off-roader | 2 of 5 |
| panel-van | 2 of 5 |
| parcel-van | 2 of 5 |
| pickup-truck | 2 of 5 |
| police-car | 2 of 5 |
| quad-bike | 3 of 5 |
| road-bicycle | 2 of 5 |
| roadster | 2 of 5 |
| rowing-boat | 3 of 5 |
| semi-tractor | 2 of 5 |
| skateboard | 3 of 5 |
| sports-coupe | 2 of 5 |
| sports-motorcycle | 3 of 5 |
| tandem-bicycle | 2 of 5 |
| taxi | 2 of 5 |
| tipper-truck | 2 of 5 |
| wheelbarrow | 3 of 5 |
| wheelchair | 3 of 5 |

Known gaps: cabins are simple, motorcycles and lorries need finer parts, and flat panels are smoother than real pressed steel.
