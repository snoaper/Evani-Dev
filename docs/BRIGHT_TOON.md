# Bright Toon

The isles pilot loads a versioned [World Engram](WORLD_ENGRAM.md) definition. See [the data format](WORLD_SCHEMA.md) for seed, bridge, river, density and building controls.

Bright Toon is a 3D Evani.Dev look. The base look registers the candy palette, sixteen named material recipes, toon bands, tonemapping and daylight defaults. It accepts a project’s own geometry. The gameplay kit owns simulation, collision, inputs and camera.

## Enable the look

Add the following to the project’s existing Evani manifest.

```toml
look = "bright-toon"
effects = ["shadows", "bloom"]

[modules]
bright-toon = ["geometry", "finish", "textures", "layering", "water", "effects"]
```

Use only the optional parts that the project needs. Omitting the list keeps the base look. The standard Evani effects remain separately selectable.

```toml
[dependencies]
evani-look-bright-toon.workspace = true

[features]
bright-toon-geometry = ["evani-look-bright-toon/geometry"]
bright-toon-finish = ["evani-look-bright-toon/finish"]
bright-toon-textures = ["evani-look-bright-toon/textures"]
bright-toon-layering = ["evani-look-bright-toon/layering"]
bright-toon-water = ["evani-look-bright-toon/water"]
bright-toon-effects = ["evani-look-bright-toon/effects"]
```

Mirror the parts listed by the manifest in the app’s default features if the app also supports direct Trunk runs. Enable the renderer’s `forward` and `meshes` features when the project places custom procedural meshes. Install `RenderModule` before calling `App::with_look(BrightToonLook)` so the renderer has declared its shader slots.

| Part | Public interface | Controls |
| --- | --- | --- |
| Base | `BrightToonLook`, `Finish`, `Recipe` | Colour, emissive, roughness and metallic factors. Standard live `render.light.*`, `render.ambient`, `render.clear_color`, `render.saturation` and shadow tint. Live `toon_ramp`, `tonemap` and `fog` WGSL slots. |
| `geometry` | `geometry::tree`, `curved_roof`, `kart_body`, `render_mesh` | Dimensions in metres, tree seed, bevel and detail. The mesh data includes UVs. |
| `finish` | Renderer slot `mesh_finish` | The slot reads the procedural mesh recipe’s roughness and metallic factors. Its WGSL body controls highlight width, transition, tint and strength. |
| `textures` | `surface::Texture`, `SurfaceControls` | World-space repeat, seam width, contrast and seed. The supplied patterns cover roof tiles, awning stripes and paving. |
| `layering` | `surface::Layering`, `SurfaceControls` | Waterline, wetness width and strength, grass edge tint, and an optional paving-to-dirt boundary with origin, heading and width. |
| `effects` | `effects::glint`, `dust` | Per-instance glint phase and a fading dust trail. |
| `water` | `water::fountain`, `waterfall`, `phase` | Fountain spread and rise, waterfall lip, width and drop, and emitter timing. The caller chooses ribbons, instanced droplets or particles. |

The optional surface controls use Evani’s procedural `KitMaterial` hook. Install them once using `SurfaceControls::install`, then use `apply` to upload changed settings while the app runs. One program owns this hook. For a project with an existing hook, compose its material function with the selected Bright Toon pattern or layer rather than installing a second hook. The primitive path samples these supplied patterns in world space. Keep the UVs when exporting geometry for an authored model or baking it with a texture.

The kit-facing app installs Bloom and Shadows through Evani’s normal effects system. With live mode compiled, the daylight values appear in `schema_get` and the shader bodies are editable through the same live slots as the other engine looks.

## Place a new object

Register the generated parts once with the project’s `MeshLibrary`. During the frame system, issue the two instances through the project’s `RenderWorld`. This example places a tree at any world position without the demo app or kit.

```rust
use evani_look_bright_toon::{
    BrightToonLook, Finish,
    geometry::{render_mesh, tree},
};
use evani_render::{
    RenderModule,
    mesh::{MeshId, MeshLibrary, MeshLimitError},
    world::{MeshInstance, RenderWorld},
};

fn register_tree(library: &mut MeshLibrary) -> Result<[MeshId; 2], MeshLimitError> {
    let [trunk, crown] = tree(74, 3.8, 1.65, 12);
    Ok([
        library.try_add(render_mesh(trunk))?,
        library.try_add(render_mesh(crown))?,
    ])
}

fn place_tree(render: &mut RenderWorld, ids: [MeshId; 2], position: [f32; 3]) {
    for (id, finish) in ids.into_iter().zip([Finish::Bark, Finish::Foliage]) {
        let mut part = MeshInstance::new(id, position);
        part.material = finish.slot();
        render.draw_mesh(part);
    }
}

let mut app = evani_core::App::new("sunny-garden")
    .with_module(RenderModule::new())
    .with_look(BrightToonLook);
```

`Finish::slot` assumes Bright Toon supplies the app’s first material table. If the project layers multiple looks, resolve the material by `Finish::name()` against the active `LookData` table. The texture and layering preset expects the Bright Toon table layout.

## Run Bright Toon Islets

From the repository root with the usual Evani Rust and Trunk prerequisites:

```powershell
cargo xtask check
cargo xtask build bright-toon-isles --no-diff
python -m http.server 8769 --bind 127.0.0.1 --directory target/evani-sizes
```

Open [Bright Toon Islets](http://127.0.0.1:8769/bright-toon-isles-full/) in a WebGPU browser. Walk with WASD, turn with the left and right arrows, jump with Space, and use E near the red kart to enter or exit. Drive with W and S and steer with A and D or the arrows. The red bridge joins the two banks and the gold coins mark the jumping route. Keys 1–4 select the four comparison cameras. Move to restore the gameplay camera.

The demo copies no renderer code. Its kit uses the existing Evani kart step, and the app consumes the same style, material, geometry, surface and water APIs listed here.

### Terrain and path geometry

With `bright-toon-geometry` enabled, `geometry::terrace(seed, detail)`
returns two matching meshes. Place them at the same origin and scale them by
`[width, height, depth]`. Apply `Finish::Soil` to the cliff and `Finish::Grass`
to its rounded cap. The cap reaches the declared height. The seed varies the
edge and detail controls the ring resolution.

`geometry::path_ribbon(&points, width, steps)` produces a continuous
horizontal trail mesh through world-space control points. `width` uses metres,
and `steps` sets subdivisions per span. Use the actual walkable surface heights
for the controls. Both generators leave gameplay collision with the kit.

### Rolling orchards

The `geometry` feature also exports `meadow` and `grove`. Each generator
returns standard Evani mesh data with positions, normals, UVs and indices.
Use `geometry::render_mesh` to register each result once in `MeshLibrary`.
Instances reuse the registered mesh. All dimensions use metres.

```rust
use evani_look_bright_toon::{grove, meadow};
let height = |x: f32, z: f32| 0.6 * (0.32 * x).cos() * (0.22 * z).sin();
let hill = meadow::hillside([-12.0, -8.0], [12.0, 8.0], [80, 52], height);
let path = meadow::trail(
    &[[-6.0, 0.0, -7.0], [0.0, 0.0, -2.0], [4.5, 0.0, 7.0]],
    1.4, 24, height,
);
let [wood, leaves] = grove::orchard_tree(28, 3.2, 1.55, 11);
let root = [4.0, height(4.0, -3.0), -3.0];
```

Place the hill and path at world origin. Give them the grass and plaster
finishes. Place the two tree instances at `root` with bark and foliage. Use
the same height function for walking and ground cover. `meadow::grass_clumps`
accepts a list of `[x, y, z, height]` roots, so the caller can leave trails
and shallow water clear. `grove::blade` controls leaf curvature and detail.
`grove::river_stone` takes a stable seed and three dimensions.

With `layering`, stamp soft prop shadows into a `surface::GroundShade`
grid. Its origin and extent use world-space XZ, and each stamp specifies a
centre, two radii and a strength. Install the grid once after installing the
surface controls. Later `SurfaceControls::apply` calls retain the grid.

With `textures`, set `SurfaceControls::sky` to `Some(PaintedSky::default())`
and submit the instance from that same sky's `dome` method. The exposed
horizon and zenith colours are linear RGB. With `water`, sample
`water::curtain` across the full width from side −0.5 to 0.5 and along the
flow from phase 0 to 1. The lip, normalized XZ direction, drop and reach
jointly locate the sheet, moving spray and splash point.
