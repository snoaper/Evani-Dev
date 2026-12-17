# Finding and composing World Engram capabilities

Use the repository root. This development tool reads the existing Commons records in `catalog/procedural/library.json`. It never adds the full catalogue to a browser build.

```sh
cargo run --locked --quiet -p evani-world-engram --example engram -- search waterfall WK01 3
cargo run --locked --quiet -p evani-world-engram --example engram -- search bridge WK08 2
cargo run --locked --quiet -p evani-world-engram --example engram -- plan tools/engram/examples/high-orchard.json
cargo run --locked --quiet -p evani-world-engram --example engram -- compose apps/bright-toon-isles/world.json '{"bridge":{"family":"truss","bays":6},"river":{"width":8},"seed":915}'
```

Search takes term, style or wildcard, level 1 through 4 and optional category. Use level 1 to shortlist by name. Level 2 includes inputs and placement, level 3 adds relationships and examples, level 4 returns the source record. A search match with a null world field does not provide an implemented Engram recipe. Match a generator, inspect its exact style support and limitations, then reuse the narrowest working example. Preserve the seed unless changing the random variation is intentional.

Compose merges individual object fields one level deep. It replaces arrays as a unit. Save its JSON output and check it with `validate FILE` before using the browser procedure in [World generation](WORLD_GENERATION.md). Invalid input returns exit code 2 with JSON diagnostics. If a capability is missing, record the missing behaviour and add the generator and tests before promoting its catalogue status.
