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
| ambulance | 3 of 5 |
| bmx-bicycle | 3 of 5 |
| box-trailer | 3 of 5 |
| box-truck | 3 of 5 |
| camper-van | 3 of 5 |
| caravan | 3 of 5 |
| childs-bicycle | 3 of 5 |
| city-bicycle | 3 of 5 |
| city-bus | 3 of 5 |
| city-car | 3 of 5 |
| classic-saloon | 3 of 5 |
| coach | 3 of 5 |
| compact-suv | 3 of 5 |
| concrete-mixer | 3 of 5 |
| cruiser-motorcycle | 3 of 5 |
| curtain-truck | 3 of 5 |
| dirt-motorcycle | 3 of 5 |
| double-decker-bus | 3 of 5 |
| electric-bicycle | 3 of 5 |
| electric-scooter | 3 of 5 |
| estate-car | 3 of 5 |
| executive-saloon | 3 of 5 |
| family-hatchback | 3 of 5 |
| farm-tractor | 3 of 5 |
| fire-engine | 3 of 5 |
| folding-bicycle | 3 of 5 |
| forklift | 3 of 5 |
| golf-cart | 3 of 5 |
| minibus | 3 of 5 |
| motor-scooter | 3 of 5 |
| mountain-bicycle | 3 of 5 |
| naked-motorcycle | 3 of 5 |
| off-roader | 3 of 5 |
| panel-van | 3 of 5 |
| parcel-van | 3 of 5 |
| pickup-truck | 3 of 5 |
| police-car | 3 of 5 |
| quad-bike | 3 of 5 |
| road-bicycle | 3 of 5 |
| roadster | 3 of 5 |
| rowing-boat | 3 of 5 |
| semi-tractor | 3 of 5 |
| skateboard | 3 of 5 |
| sports-coupe | 3 of 5 |
| sports-motorcycle | 3 of 5 |
| tandem-bicycle | 3 of 5 |
| taxi | 3 of 5 |
| tipper-truck | 3 of 5 |
| wheelbarrow | 3 of 5 |
| wheelchair | 3 of 5 |

Known gaps: cabins are simple, motorcycles and lorries need finer parts, and flat panels are smoother than real pressed steel.

## Where this stands (30 December 2026)

All 50 vehicles have had 3 of their 5 review rounds. Rounds 4 and 5 are paused until usage is back.

Round 4, faults seen in the round 3 pictures:

- `double-decker-bus`: dark patches at the rear corners, and the upper rear window is blank.
- `sports-coupe`: jagged black edge round the top of the rear window.
- `concrete-mixer`: the rear ladder needs brackets.
- `coach`, `city-bus`: plain fronts, dashboards and rear panels.
- `executive-saloon`, `estate-car`: uneven reflections on the boot and rear bumper.

Round 5: tyre sidewalls, wheel bolts and valves, indicators in door mirrors, then a last close look at every vehicle.

Still to run: `draft/solid.py` (last run before round 1) and `cargo xtask check` (never run on this branch). Merge the lead branch's later changes first. `tools/check.py vehicles` passes: 50 models, 0 problems.

To rebuild: `draft/snap.sh <work folder> <ids>`, look at `<work folder>/pics`, then `draft/snap.sh <work folder> take`.
