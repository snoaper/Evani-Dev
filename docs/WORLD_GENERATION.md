# World generation

The five pilots use the same Rust `Definition`. The app's embedded `world.json` is the fallback. An explicit browser definition takes precedence after validation. A malformed override stops generation and reports the error in the Evani overlay. Use `?debug` to see the overlay.

## Iterate without recompiling Rust

Run `cargo xtask live --game bright-toon-isles`. Copy the local browser URL it prints. From the repository root in PowerShell, preview the alternative High Orchard data.

```powershell
$origin = Read-Host 'Local game URL'
$world = Get-Content -Raw tools/engram/examples/high-orchard.json
$payload = [uri]::EscapeDataString($world)
Start-Process ($origin.Split('?')[0] + '?shot=A&world=' + $payload)
```

The example reroutes and narrows the river, selects a flat truss, increases relief, changes the planting seed and places a tower, shop and cottage. Use `high-orchard-voxel.json` with `voxel-isles` to compare exactly those spatial inputs under the Voxel renderer. Only the style field changes. The isles road and space for the jumping course remain fixed. This example does not prove a new independent landform or road layout.

The preview rebuilds the scene on page load. `Definition::changes` identifies regions that need regeneration. The current runtime still recreates all regions. For a permanent default, save the validated definition in the app and rebuild. New generators, new look crates and turning compiled features on or off require a build.

Read [the schema](WORLD_SCHEMA.md) and [the capability query guide](AI_CAPABILITY_DISCOVERY.md) before generating variants.
