# Style engine architecture

## Lightweight means modular

Lightweight describes **which engine capabilities a game includes**. A game can turn individual modules on and off in `evani.toml` and Cargo. Selecting a small set of capabilities places no artistic limit on an enabled look. Visual fidelity is an independent choice driven by the approved reference.

1. Establish the look with a representative playable view at game scale. Match silhouette, anatomy, depth, camera, edge curvature, material transitions, surface detail, lighting and motion where applicable. Use smooth surfaces, custom meshes and detailed shaders wherever the target requires them.
2. Check the real WebGPU output against the reference and the previous best, including close-ups. High triangle totals alone prove nothing. Thousands of repeated primitive shapes may still look crude.
3. Treat stylization as a deliberate choice. Toon needs rounded volumes and crisp highlights, Anime needs expressive contours, and Watercolour needs organic shapes and pigment. Silhouette needs detailed negative space, depth and atmosphere. Voxel uses intentionally stepped geometry and fine blockwork. Reserve a low-poly treatment for an explicit art brief such as Minimal Low-Poly.
4. Once the appearance is established, profile representative hardware and optimize measured bottlenecks. Preserve the approved appearance in matched-camera comparisons. Keep existing safety, packaging and device checks intact. If a target conflicts with a hard platform requirement, report the conflict and resolve it explicitly.

The module switch, visual target and runtime quality tier answer separate questions. Turning off an unused feature should remove its code and data. A lower quality tier is never evidence that the full-fidelity target was reached.

## Geometry and material modules

Each game has its own Cargo target and each look has a separate Rust crate. Production builds can omit the live bridge, shadows, bloom, physics module and style-specific surface features. Inspect `cargo xtask features <game>` before packing. In a project manifest, `[modules]` with `surface = true` selects the optional shader for the four new looks. Mirror that setting in the app's Cargo default features. Bright Toon has its own six switches, documented in [Bright Toon](BRIGHT_TOON.md).

The shared core validates world intent. The isles gameplay kit owns input, movement, collision and the kart simulation. Small kit adapters give games separate registration identities. The optional gallery module assembles the course from a typed interpretation. It contains example-level placement decisions and lives outside the look crates. The Rust renderer consumes the same mesh instances and WGSL slots as other Evani games.

## Extending one look

Each new look exposes `day()` and implements `Interpretation`. A project can derive a custom look by changing the returned Day and passing it to `style::register`. Palette order is fixed by `Role::NAMES`. Reuse or replace the tree, traveller dressing, vehicle shell and landmark functions independently. Place the resulting assembly once with `transform`. A block look can override terrain meshing and finish each instance in its own grid units.

The optional surface function installs a kit material using world position, normal and role. A project with another kit material must combine the functions into a single entry point. The pilot has no automatic WGSL composition layer. WGSL is compiled on the browser device, so the wasm build alone cannot validate a shader.

The Bright Toon adapter predates these four interpretations. It consumes the shared definition, bridge plan and gameplay but retains its richer geometry and material API. A future unified trait would need a material-slot translation. The four newer looks share the same base road, articulated figure and housing footprint. These rendering styles share one physics implementation.


## District detail and placement

The optional `Interpretation::details` hook receives a district and the active definition. It contributes world-space parts when the scene is assembled, independent of which camera will be used. The four districts are Overlook, Bend, Crossing and Market. Static trees and wells pass through `Interpretation::anchor`. The Voxel look snaps these static objects to quarter turns and whole block units, while vehicle and player transforms remain continuous. A look with `CUSTOM_BODY` owns the complete figure. Other looks add clothing to the standard figure. The current poses are static assemblies, with no full running cycle. A look can also implement `walk_floor` to place a traveller and their contact shadow on top of a constructed surface. The Voxel market uses this for its raised pavers.

The Voxel crossing contributes collision bounds from the rock and timber runs it emits. The active lamp positions and Silhouette wet highlights use small per-frame tables. The distant sky and landscape are procedural. No palette, screenshot or reference bitmap is read from the review package by the game.


## Building the representative geometry

The Anime, Voxel, Watercolour and Silhouette pilots expose `sculpt = true` and `surface = true` separately in `[modules]`. Mirror them in the game crate's default features so Trunk and the manifest agree. The former enables the look's custom mesh construction. The latter enables world-space material code. Bright Toon exposes the same distinction through its existing `bright-toon = ["geometry", "finish", "textures", "layering", "water", "effects"]` list. Omit only the parts a particular game does not need.

A look may implement any of these `Interpretation` methods. Each returns `true` when it owns the assembly. Otherwise the game uses the regular builder. Callers register generated shapes with `MeshLibrary` and reuse their IDs in real world space. Keep the existing collision coordinates and route anchors.

| Method | Ownership |
| --- | --- |
| `landscape` | Tree groups, foreground plants and distant landmarks, with a height sampler for ground contact |
| `verge` | Roadside assemblies grounded beside the sampled driveable centreline |
| `sculpt_vehicle` | A complete vehicle in chassis coordinates, facing positive Z |
| `sculpt_actor` | The complete figure about its foot origin for a requested pose |
| `sculpt` | A selected district, including its details. The introduction of a district override must preserve the route |

The `evani-world-engram/sculpt` feature exposes centred filleted solids, interpolated tubes with taper-corrected normals and turned profiles with merged seam normals. This example registers a custom piece once for a selected look.

```rust
use evani_render::mesh::MeshLibrary;
use evani_world_engram::contour;

let mut library = MeshLibrary::default();
let stem = contour::sweep(&[
    ([0.0, 0.0, 0.0], 0.20),
    ([0.17, 0.68, 0.0], 0.14),
    ([0.74, 1.15, 0.1], 0.04),
], 32);
let stem_id = library.try_add(stem)?;
```

For a geometry audit, run `cargo test -p evani-watercolour-isles audit_scene_meshes -- --nocapture` or substitute another pilot. This counts instanced triangles in the whole submitted world before visibility rejection. Inspect the game at its normal camera distance before drawing any conclusion about visible fidelity.
