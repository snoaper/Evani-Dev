# Optional character motion

[Motion](../crates/evani-core/src/motion.rs) advances existing character state
once per simulation tick. Pass finite numbers in metres, seconds and radians.
Use a fixed `dt` of 1/60 second, for example from the
[browser clock](BROWSER_CLOCK.md). A zero, negative or nonfinite tick leaves
state unchanged. The caller keeps inputs, terrain, collision response, animation,
chapter settings and checkpoints. Motion has no renderer, assets or clock.

## Choose what ships

A Rust kit enables the otherwise absent module in its dependencies.

```toml
evani-core = { workspace = true, features = ["motion"] }
```

Import just the operations the kit uses. For example a takeoff sets
`height.velocity` once, then each update calls `height.hop(gravity, dt)`
on an `evani_core::motion::Axis`. The returned impact speed is positive
on the landing tick. No plugin registration or new dependency is needed.

Browser games opt in separately. Skip the build and import to omit motion
entirely. The [packer](../tools/browser-motion/build.mjs) needs a Git checkout
of Evani.Dev, Node 20+ and Rust with `wasm32-unknown-unknown`. Set `ENGINE` to
that checkout and `EVANI_REVISION` to the full engine commit the game records.

```sh
node "$ENGINE/tools/browser-motion/build.mjs" --profiles penguin \
  --revision "$EVANI_REVISION" --format esm --out generated/motion.mjs --types
```

Choose one or more comma-separated profiles. Only their functions, Wasm
exports and optional declarations ship. For example `--profiles lane,hop`
builds two operations. The first call instantiates the embedded Wasm once.
There are no Wasm imports, network requests or per-character allocations.
Preserve the MIT notice and permit Wasm compilation in the host policy.

`--types` writes a matching `.d.mts` beside the `.mjs`. A Node packer can
import `motionTypes(profiles)` to get the same declarations as a string.
Use `buildMotion` for the runtime. For example, call
`buildMotion({ profiles: ["husky"], format: "inline", revision })`
to produce a classic script exposing `globalThis.EvaniMotion`. Both formats
export `revision`. Pinned builds reject dirty inputs or mismatched commits
before replacing outputs. Omit `--revision` for local edits, which add a
`-dirty` suffix. Record the revision with the played check.

## Penguin on foot

Choose `--motion penguin`. Pass the desired direction on the unit disc,
the carrier velocity, the movement settings and the current floor normal.

```ts
stepPenguin(velocity, wish, carry, settings, dt, grounded, slip, dash, floorNormal);
const gait = penguinGait(speedRelativeToCarrier, settings.run);
```

This updates only X and Z velocity. The host integrates position, vertical
motion and collisions. The gait is idle, waddle or run. Apply any airborne,
sliding or hurt pose separately.

## Husky on a trail

Choose `--motion husky`. Apply impulses before the call and keep the prior
distance for swept obstacle tests.

```js
const from = runner.d;
stepHusky(runner, input.x, speedAt(from), dt, steering);
const centre = route.center(runner.d, runner.x);
```

The runner retains 45 percent of base speed while stunned. A zero boost
means ordinary travel. The module reads air, dizziness and boost, then
updates `v`, `d`, `vx` and `x`. The caller owns bank checks, jumps and pose.

## Other profiles

| Profile | Call | Effect |
| --- | --- | --- |
| `trail` | `stepTrail(this, input.x, this.speedNow(this.d), dt, o)` | Runners keep 40 percent of base speed while stunned. A zero boost allows braking to a stop. |
| `hedgehog` | `stepHedgehog(this, input.x, this.speedAt(this.d), dt, o)` | Hedgehog uses `s, vs` for the strip offset, keeps 35 percent of speed when stunned and recovers faster. |
| `scurry` | `stepScurry(this, input, dt, speed, grip)` | Free movement updates `x, z, vx, vz`. A diagonal stick is capped at full speed. Keep speed measurement and yaw in the game. |
| `lane` | `stepLane(this, input, dt, steer)` | Flight or swimming in a bounded corridor. Updates `x, y, vx, vy` using `agility`, `snap`, `hx`, `hy` and `loop`. Coast with `steer=false`. A fifth argument of `true` keeps vertical velocity free. Keep forward pace and item tests in the game. |
| `hop` | `stepHop(this, dt)` | Advance `up, vy` for a free hop using `grav` (default 14). Returns impact speed. Keep scripted arcs separate. |
| `crawl` | `stepCrawl(this, error, strength, dt, always)` | Pass shortest signed bearing error and stick strength after updating coil and leap. Updates heading `a` and effort `go`, then returns distance for the existing trail and collision code. |

## Verification

```sh
node tools/browser-motion/native-test.mjs
cargo test --locked -p evani-core --features motion motion::
node --test --test-concurrency=1 tools/browser-motion/test.mjs
```

The tests check the public API with and without the feature, profile
selection, pin checks, motion limits, replay at 30/60/120 Hz render rates,
Wasm size and memory stability across 120,000 calls.
