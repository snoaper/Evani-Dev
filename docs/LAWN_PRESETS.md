# Grass presets

Open the `proc-field` web build with the `sgrass` feature in Cinematic Realism (style 24). Append `?lawn=1&pitch=22` to the scene URL for a mown lawn or `?lawn=2&pitch=22` for the same view with taller grass and weeds. Both recipes disable exposed soil and mud. Omitting `lawn` keeps the original grazed pasture.

Use `kit.proc_field.sgrass_lawn` to switch live. Other art styles ignore the selector. Positive pitch looks down, with a range of −30° to 60°. For comparisons, keep the same pitch, graphics tier and viewport. Try `?lawn=15&pitch=5` to see switchgrass against the horizon.

| ID | Preset | Group |
|---:|---|---|
| 0 | Grazed pasture | Original |
| 1 | Mown lawn | Managed |
| 2 | Overgrown lawn | Weedy |
| 3 | Kentucky bluegrass | [Cool-season turf](../crates/evani-procedural-lib/src/lawn_cool.rs) |
| 4 | Perennial ryegrass | [Cool-season turf](../crates/evani-procedural-lib/src/lawn_cool.rs) |
| 5 | Tall fescue | [Cool-season turf](../crates/evani-procedural-lib/src/lawn_cool.rs) |
| 6 | Fine fescue | [Cool-season turf](../crates/evani-procedural-lib/src/lawn_cool.rs) |
| 7 | Creeping bentgrass | [Cool-season turf](../crates/evani-procedural-lib/src/lawn_cool.rs) |
| 8 | Bermuda | [Warm-season turf](../crates/evani-procedural-lib/src/lawn_warm.rs) |
| 9 | St. Augustine | [Warm-season turf](../crates/evani-procedural-lib/src/lawn_warm.rs) |
| 10 | Zoysia | [Warm-season turf](../crates/evani-procedural-lib/src/lawn_warm.rs) |
| 11 | Centipede | [Warm-season turf](../crates/evani-procedural-lib/src/lawn_warm.rs) |
| 12 | Bahia | [Warm-season turf](../crates/evani-procedural-lib/src/lawn_warm.rs) |
| 13 | Buffalo | [Warm-season turf](../crates/evani-procedural-lib/src/lawn_warm.rs) |
| 14 | Seashore paspalum | [Warm-season turf](../crates/evani-procedural-lib/src/lawn_warm.rs) |
| 15 | Switchgrass | [Prairie](../crates/evani-procedural-lib/src/lawn_prairie.rs) |
| 16 | Big bluestem | [Prairie](../crates/evani-procedural-lib/src/lawn_prairie.rs) |
| 17 | Little bluestem | [Prairie](../crates/evani-procedural-lib/src/lawn_prairie.rs) |
| 18 | Prairie dropseed | [Prairie](../crates/evani-procedural-lib/src/lawn_prairie.rs) |
| 19 | Blue grama | [Prairie](../crates/evani-procedural-lib/src/lawn_prairie.rs) |
| 20 | Timothy | [Meadow](../crates/evani-procedural-lib/src/lawn_meadow.rs) |
| 21 | Orchardgrass | [Meadow](../crates/evani-procedural-lib/src/lawn_meadow.rs) |
| 22 | Meadow foxtail | [Meadow](../crates/evani-procedural-lib/src/lawn_meadow.rs) |
| 23 | Sweet vernal grass | [Meadow](../crates/evani-procedural-lib/src/lawn_meadow.rs) |
| 24 | Redtop | [Meadow](../crates/evani-procedural-lib/src/lawn_meadow.rs) |
| 25 | American beachgrass | [Coastal and wetland](../crates/evani-procedural-lib/src/lawn_wild.rs) |
| 26 | Saltmeadow cordgrass | [Coastal and wetland](../crates/evani-procedural-lib/src/lawn_wild.rs) |
| 27 | Tufted hairgrass | [Coastal and wetland](../crates/evani-procedural-lib/src/lawn_wild.rs) |
| 28 | Reed canary grass | [Coastal and wetland](../crates/evani-procedural-lib/src/lawn_wild.rs) |
| 29 | Common reed | [Coastal and wetland](../crates/evani-procedural-lib/src/lawn_wild.rs) |

## How to interpret the profiles

The group links lead to individual parameters and botanical references. Sources include [Penn State’s identification guide](https://extension.psu.edu/the-cool-season-turfgrasses-identification), [University of Florida turf guidance](https://edis.ifas.ufl.edu/publication/LH005/pdf#page=4), [NC State’s switchgrass profile](https://plants.ces.ncsu.edu/plants/panicum-virgatum/), [Native Plant Trust’s timothy description](https://gobotany.nativeplanttrust.org/species/phleum/pratense/) and [USDA’s American beachgrass guide](https://plants.usda.gov/DocumentLibrary/plantguide/pdf/pg_ambr.pdf).

These are visual approximations. A shared blade and seed-head model limits distinctive flower and plume shapes. The colours and bends are artistic choices. Changing the preset keeps the same field and lighting, so coastal and wetland profiles do not add sand or standing water. For a better view of tall reeds, set `kit.proc_field.sgrass_view` to 3 for the aerial camera.

## Build the standalone WebGPU viewer

From the engine root, with Cargo's wasm32-unknown-unknown target and matching wasm-bindgen CLI available, run

```sh
cargo build --manifest-path examples/proc-field/Cargo.toml --target wasm32-unknown-unknown -p evani-proc-field --features sgrass --target-dir target/lawn-study
wasm-bindgen --target web --out-dir target/lawn-study/web target/lawn-study/wasm32-unknown-unknown/debug/evani-proc-field.wasm
node tools/grass/lawn-viewer.mjs target/lawn-study/web Grass-study.html
```

Open Grass-study.html in a WebGPU browser. The standalone viewer starts with the mown lawn and reloads the scene on selection. Allow a few seconds for shaders to load.

## Camera and flower details

Set `eye` in metres from 0.3 to 5.0 or leave it blank for automatic clearance above each species. For example, use `?lawn=19&pitch=22&eye=0.45` to inspect blue grama at knee height. Press H to hide or restore the controls. Tap the field to restore them on a touch screen.

The real-time renderer uses tapered strips. In the presence of nonzero ear width, `material.grass.lawn.head_form` selects the regular panicle (0), three forked racemes (1, big bluestem), or one-sided comb (2, blue grama). These silhouettes simplify the underlying flowers, particularly when distant stems lose mesh segments. Mature profiles trade blade count for extra rows of vertices around the flower. The high-tier test includes ground geometry in its 500,000-triangle ceiling.
