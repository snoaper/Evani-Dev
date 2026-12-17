# Exploring the generated islands on foot and by road

The same seed shares the broad terrain, route, watercourse, bridge and settlement plan across these five WebGPU games. Each look controls its regional trees, roadside density, local landmarks, buildings, characters, materials and lighting. Voxel snaps the terrain and architecture to its block grid.

| Game | Look | Authored seed |
| --- | --- | --- |
| `bright-toon-isles` | WK01 Bright Toon | 73019 |
| `anime-isles` | WK04 Anime | 32014 |
| `voxel-isles` | WK08 Voxel | 32197 |
| `watercolour-isles` | WK14 Watercolour | 32197 |
| `silhouette-isles` | WK22 Silhouette & Atmosphere | 32466 |

## Launch

Run `cargo xtask live --game anime-isles` at the repository root. Open the local URL and append `?seed=7` or `?seed=42`. Use `&seed=7` if the URL already has a query. Reload to replay the same world. WASD moves, left and right arrows turn, Space jumps and E mounts or leaves the kart. The number keys select the four reference cameras. Movement returns to the chase camera.

- Omit both `seed` and `world` to play the original authored recipe. The five embedded JSON files and reference poses remain unchanged.
- An explicit `seed` requests a new generation, even when it happens to equal a game's authored seed. Decimal integers from 0 through 4294967295 are valid.
- Use `?world=` with a URL-encoded complete definition to play an edited or saved roll. Supplying both options is an error. Bad launch options appear in the status area and in the debug log.
- `?seed=7&shot=A` stages a reference view of the same world. The position and camera never select a separate terrain, settlement or vegetation build.

## Where to start

Each of the five games accepts the same entry points.

| Query | Location and use |
| --- | --- |
| `?seed=42` | Begin in the valley. Walk to the parked kart, mount with E and follow the bends to the east exit. |
| `?seed=42&start=road` | Begin at the wheel on the east approach, facing the ring and highway. |
| `?seed=42&start=village` | Begin on foot at the centre of district (0,0). The kart remains parked at Sunbend. |

A reference shot takes precedence over an entry point. The entrances select positions in the same survey. Use R for a fresh seed and share the resulting URL to revisit that world. A seed changes terrain, buildings and planting. The protected starting circuit and jump layout remain recognisable.

Drag on the canvas to look. In the kart the mouse orbits without steering and the camera returns behind the kart on release. W accelerates, A/D steer, S brakes. Release S and press again to reverse. Hold Space to use the handbrake. E parks at a clear exit and allows re-entry on foot. Use Shift only where a game lists it. Browser-reserved shortcuts such as Ctrl+W can close the tab.

Sunbend has a seven-metre opening in its outer rail. Follow the road east from X39 through the ring at X65. From X82 onward the route follows the seed's highway. Drive onto open grass to feel the loss of grip, or follow a village lane inland. Trees and walls can stop the kart. Back out before trying another direction. Some terrain and steps are impassable.

## Engine controls

The `expanse` feature includes `evani-kit-kart-racer/touring`. A project can use the touring controller separately by implementing `Ground::contact` and `Ground::clear`. The latter tests the proposed body at its actual yaw. A block world can override `Ground::step_clearance`. Four tyre positions determine grade and camber. The vehicle kit maintains wheel travel, suspension, grip and tyre trails. All local traces and the parked kart follow origin changes. The independent circuit controller remains available to race-only projects.

Set `kit.bright_toon_isles.top_speed` (m/s, default 24) and `kit.bright_toon_isles.acceleration` (m/s², default 16) through the existing parameter registry. The five island looks share those parameter names. A sculpted vehicle can supply `Interpretation::wheel_axis` for its moving parts. Each look retains its own regional facades and vegetation. The optional renderer feature `view-lists` selects separate visible draws per view. Lightweight means optional engine modules. Visual detail and frame timing are evaluated separately.

Cinematic Realism uses its own Valdora kit and terrain. Run `cargo xtask live --game cinematic-isles`. It shares the regional survey and touring system and has its own entries via keys 1–4. Use 2 to drive, 3 to try the mill jump and 4 to explore the market. Click for mouse look and use Esc to release the pointer.

## Regional art and interaction

The island survey feeds the close terrain, distant ridges and collision heights. It uses a different ridge profile for each style, with clear ground around carriageways, paths and house plots. A location can move from distant scenery into the resident window as the player travels. Return to that address on the same seed to regenerate it.

- `kit.bright_toon_isles.wayside` switches regional markers and their colliders together at the next simulation update. Marker positions follow road contours. Bright Toon has enamel bollards, Anime has pennants, Voxel has stone lanterns, Watercolour has windsocks and Silhouette has gas lamps. The open gaps allow leaving the road.
- The regional home generator varies roof details and adds frontage bays. The placement data for the garden and market assemblies also defines their ground footprints. Buildings remain exterior scenery with solid walls.
- The optional `Interpretation::PATTERN_ORIGIN` record reserves an XZ texture offset. Keep lighting, camera and collision in local space. Add the offset to material sample positions so the painted surface stays in place during a 64 m origin change. It repeats after 65,536 m to bound floating-point error.
- The closer vegetation and active plot windows are finite. The navigation space extends beyond either window. Terrain retains the same survey across windows, with coarser sampling in the distance.

## Two repeatable walks

| Feature | Seed 7 | Seed 42 |
| --- | --- | --- |
| River centre X and width at Z = 0 | −8.284 m, 10.582 m | −7.306 m, 8.271 m |
| Bridge | Seven-bay arch | Nine-bay truss |
| Deck midpoint height | 0.646 m | 0.130 m |
| Smooth starting ground | 6.064 m | 7.745 m |
| Voxel starting surface | 6.0625 m | 7.8125 m |
| Shared grove trees | 35 | 33 |

Follow the downhill trail to the bridge. Walk against a railing, then cross west. The old straight route ran into the western mesa. The new trail turns north along the bank before climbing onto the ridge. These world-space X,Z waypoints are rounded to centimetres.

| Seed 7 | Seed 42 |
| --- | --- |
| −13.57, 0.00 | −11.44, 0.00 |
| −14.26, 0.38 | −12.41, 0.38 |
| −13.75, 3.32 | −12.95, 3.32 |
| −13.96, 6.42 | −13.90, 6.42 |
| −16.33, 8.05 | −16.47, 8.05 |
| −23.58, 11.73 | −19.37, 11.98 |
| −22.48, 14.50 | −18.20, 14.50 |

Both paths meet at (−16.7, 16.3). Continue to (−14.45, 18.42), then (−12.48, 19). Walk around the pine along Z = 19.98 and line up at (−7.55, 19). Jump east while holding forward. Collect the three pickups, walk up the path to the market and approach the western potter's house. Turn with your back against its wall to check camera clearance.

The western guardrail has two visible foot entrances. Approach the kart at (22.08, −18.68) and press E. After dismounting on the first straight, cross the lane toward (24.7, −9.6) and exit toward (19.25, −9.6). The asphalt follows the rendered road triangles at 0.08 m. The remaining rails stop a walking player.

## Generation and contact

`Definition::generated(seed)` returns a validated version-1 definition. It resolves the river, inlet, bridge, relief, density and four or five building plots in their existing fields. The optional `"generator": "isles_v1"` marker instructs the kit to rebuild the matching terrain, trail network and planting from the saved seed. The resolved measurements stay editable. To reroll the entire layout, use the method or the URL option. The old unmarked JSON format remains valid.

```rust
let recipe = evani_world_engram::Definition::parse(source, "WK04")?;
let world = recipe.generated(7)?;
let crossing = world.crossing();
let paths = evani_kit_bright_toon_isles::plan(&world);
```

The existing `configure` and `build_app` entry points remain available. Native callers can pass `Some(7)` to `build_app_with_seed` or use the kit's `configure_seeded`. The app stores the resolved `Definition` and `seeded::IslesPlan` as ECS resources. Trail control points use local XZ coordinates. Apply `river.warp(x, z)` once to each ribbon edge. Tree roots and building centres are already in world space.

Named PCG streams keep lot selection independent of the trail and planting. Terrain noise reshapes both ridges. Grading protects the circuit, jump and building pad. Buildings use the shared wall footprints, with additional collision on the joined voxel market faces. The bridge solver uses the generated span, width, rail positions and both bank corners. The controller and shadows sample finished paving. Voxel walking uses the tops of the submitted cells and path blocks.

## Leaving the island

Use WASD and the turn controls to walk past the original districts. Outside, the status line gives the type of country underfoot, the straight-line distance to the trailhead, and the direction relative to the way the traveller is facing. Number keys 1–4 retain the original camera poses. The Sunbend kart stays on its closed circuit. Dismount with E to explore the surrounding country.

Four paths lead to a ring road. The western and eastern sections of the ring join the through highway. Village tracks connect to that wider road network. The following two trips use world-space coordinates, in metres.

- **Seed 7, west and back.** From spawn walk to (7, −24), continue along the path through (7, −36) and join the ring at (7, −49). Follow the ring west to (−44, −49) and around its bend to (−57, −36). At the next junction follow the highway west. The native test turns at X = −264, beyond several changes of render origin, then follows the same road home.
- **Seed 42, village and back.** Take the same first path, turn east on the ring at (7, −49), then go around the bend from (52, −49) to (65, −36). Continue past (65, 0) to the terrace near (73, 71). The tested house faces the lane. Walk up to its front wall, turn your back to it, and follow the trailhead bearing home. Voxel positions and wall dimensions follow the local block grid.

## Terrain streaming

The `expanse` feature of `evani-kit-bright-toon-isles` selects `evani-world-engram/expanse`. The four gallery kits include it through `gallery`. Bright Toon installs the same survey in its own assembly. Both the unmodified recipes and explicit generations extend beyond the island. The original kart track, jump, pickups, bridge and market remain in the central area.

- The retained island covers −44 ≤ X < 52 and −36 ≤ Z < 52. Its terrain meets the regional survey through a graded transition. Signed distances divide the same ground triangles into road, verge, path, paving and field surfaces. In WK08 the walker follows the tops of half-metre cells with 25 cm elevation increments. The buildings and trees reuse the same construction methods as the island districts.
- A four-by-four window keeps sixteen 64 m tiles active. A one-tile border of parcel records lets a neighbouring doorway connect its paving across an ownership boundary. Up to seven replacement tiles are prepared on the CPU in advance. A retiring tile releases its mesh IDs before its replacement is installed. Buildings and trees use shared meshes and are drawn within 90 m of the eye.
- A bounded, coarser survey extends the surrounding terrain to a total width of 896 m. It samples the same absolute coordinates as the walking tiles and joins them at their edge samples. The runtime keeps only the current neighbourhood and its preparation data. Returning to an unloaded area regenerates it from its address and seed.
- Building contacts follow the oriented walls and exposed doorstep triangles. The camera checks these same plots and the finished terrain. The voxel variant uses quarter turns, snapped footprints and its existing stonework, shutters and lanterns. House interiors and individual leaves, branches and trim have no general interaction model.
- `Region::absolute` maps local render positions to world metres. Origin shifts keep local coordinates small, so support and contacts remain precise away from the original terrain. Live playtest coordinates use this absolute frame too. `Region::resident`, `pending`, `generated`, `prepared` and `sites` expose the active survey for native diagnostics.

## Reproduce the checks

```powershell
cargo test -p evani-world-engram --features expanse
cargo test -p evani-kit-bright-toon-isles --features gallery
cargo test -p evani-bright-toon-isles -p evani-anime-isles -p evani-voxel-isles -p evani-watercolour-isles -p evani-silhouette-isles frontier:: -- --nocapture
cargo test -p evani-bright-toon-isles -p evani-anime-isles -p evani-voxel-isles -p evani-watercolour-isles -p evani-silhouette-isles assembled_walks -- --nocapture
```

The generator tests compare all five spatial plans, exercise invalid launch options and round-trip saved recipes. The route and foundation scan covers seeds 0 through 127 and the maximum u32. It samples path segments and landing corners, checks each planting site and tests all four corners of every house. The original controller-only fixture run remains separate.

The assembled test uses each game's actual startup, input, movement, collision and draw systems. It runs the authored world and both new seeds with no pose edits. It inspects submitted walls and deck boards, intersects geometry under the traveller at spawn and on the ridge, drives the kart, presses against the rail, crosses the gap, checks every pickup, verifies market contact and walks into a wall before turning around.

The `frontier::` tests in the five binaries start at the actual spawn. They use keyboard events to walk both trips, verify continuous displacement, intersect submitted ground and doorstep triangles, compare the reloaded terrain and lot list, and check the walls and camera at a generated house. Shared kit tests cover both halves of each sampled terrain cell, negative and large absolute coordinates, changed seeds and independent sampling orders. They also check coverage area and the 1/32 m voxel grid.

Use the same five-app command with the filter `pedestrian_contacts` for separate staged approach probes. They place the player near a feature before walking toward it using key input. They check the remaining rail, both access paths, the launch tree or moon gate, the quay rail, the apricot trunk, the market and cloister piers, and the openings between the piers. Browser rendering and visual evaluation are separate checks.


The `drive_to_the_countryside` test starts on foot in both generated worlds. Real key events guide the player to the vehicle, through the circuit exit and past X224. It checks braking, tyre marks, parked collision, remounting and mouse orbit before leaving the road. The separate `missed_jump_recovers_at_the_launch_bank` probe stages a player near the edge, deliberately misses, checks recovery and retries the jump with keyboard input. The original complete walking route must still cross without falling.

## Native depth diagnostics

Run this outside the ordinary game tests to investigate likely depth conflicts on the road and in a village.

```powershell
cargo test -p evani-bright-toon-isles -p evani-anime-isles -p evani-voxel-isles -p evani-watercolour-isles -p evani-silhouette-isles streamed_depth -- --ignored --nocapture
```

This developer probe stages seed 42, captures the submitted meshes and evaluates the two nearest depth samples at 1280 × 720 with the engine geometry checker. It prints candidate pairs for manual review. A passing test confirms the scan ran and found geometry. Inspect the reported counts and pairs before accepting a visual change. The independent browser run should also cover moving views. The Cinematic Realism app uses its separate `cargo xtask geocheck cinematic-isles --zfight` adapter.
