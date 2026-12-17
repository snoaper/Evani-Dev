# World Engram pilot

**Lightweight means modular.** Enable only the capabilities the game uses. Build the enabled style to match the approved reference first, then optimize with measured evidence. Never infer low-poly geometry or simplified materials from a request for a lightweight engine. See [style engine architecture](STYLE_ENGINE_ARCHITECTURE.md#lightweight-means-modular).

Five separately compiled games exercise four moments in a connected miniature world. The Rust API lives in `crates/evani-world-engram`. Its versioned definitions feed the existing Evani ECS, kit, material slots, mesh library and forward renderer. Source descriptions stay in the Commons procedural library. The local review evidence belongs outside the player download.

| Gallery | Look ID | Browser app | Main interpretation |
| --- | --- | --- | --- |
| WK01 | bright-toon | bright-toon-isles | Rounded groves, layered soil, lacquer, hard glints, arch and truss |
| WK04 | anime | anime-isles | Cel bands, purple crowns, traveller with cape, gilded stone |
| WK08 | voxel | voxel-isles | Stepped earth, block trees, exterior light preset, lantern packs |
| WK14 | watercolour | watercolour-isles | Noise at three pigment scales, cream shadows, blossom and fountain |
| WK22 | silhouette-atmosphere | silhouette-isles | Deep foreground values, height-sensitive fog and isolated lights |

Start at the repository root with `cargo xtask live --game anime-isles`. Substitute any app in the table. For a direct Trunk session, change to its app directory and run `trunk serve --open`. Use a WebGPU browser on localhost. Use WASD to move, left and right arrows to turn, Space to jump or drift, E to mount or leave the kart, Esc to pause, and 1 through 4 to change cameras. Moving returns to chase. The camera keys preserve position. Add `&framing=prior` to a shot URL for the round 13 camera. Add `?shot=C` to stage the character above the gap for inspection. Input resumes physics.

## Match the style before optimizing

The full geometry and material modules are enabled in the proof games. The optional switches determine what is compiled. Preserve reference-specific shapes and surface quality as the default. See [building the representative geometry](STYLE_ENGINE_ARCHITECTURE.md#building-the-representative-geometry) before adding procedural hero objects.

## Make a new styled object

An existing Evani app needs `evani-world-engram` and the selected look as workspace dependencies, plus the normal forward mesh renderer. Register the look with `.with_look(AnimeLook)`. For the four new looks enable the optional look feature `surface` and call its `surface(&mut app)` after renderer setup for the material pattern. In a draw system, pass the current frame's mesh list to the following function.

```rust
use evani_look_anime::AnimeLook;
use evani_render::world::MeshInstance;
use evani_world_engram::style::{Interpretation, Role, block, transform};

fn garden_gate(out: &mut Vec<MeshInstance>, at: [f32; 3]) {
    let first = out.len();
    AnimeLook::landmark(out, 1.0);
    block(out, Role::Trim, [0.0, 0.1, 0.0], [3.0, 0.2, 1.3]);
    transform(&mut out[first..], at, 0.0, 0.8);
}
```

For a Bright Toon game use the existing Bright Toon public finish and geometry API in [Bright Toon](BRIGHT_TOON.md). Its material numbering differs from the semantic roles above. Never feed an arbitrary material index into another look.

## Implementation notes

- [Generation and data editing](WORLD_GENERATION.md)
- [Data format and limits](WORLD_SCHEMA.md)
- [Style engines and switches](STYLE_ENGINE_ARCHITECTURE.md)
- [Terrain, vegetation and water](PROCEDURAL_NATURE.md)
- [Structures and collision](PROCEDURAL_ARCHITECTURE.md)
- [Finding capabilities](AI_CAPABILITY_DISCOVERY.md)
- [Pilot acceptance](STYLE_VALIDATION.md)
- [Runtime measurement](WORLD_GENERATION_PERFORMANCE.md)

This pilot is limited to the isles layout and its variations. The world format does not yet describe an unrestricted road graph, settlement foundations on arbitrary slopes, interiors, creatures or streaming terrain. The 24-style progress inventory is in `catalog/world-pilots.json`.
