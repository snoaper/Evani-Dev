# Voxel style: rules for any voxel model or environment

Read this every time you build voxel work (block worlds, voxel models, voxel scenes). Every number is in `catalog/voxel-standard.json` with where it came from (`basis`). A rule whose basis is `code` fails your work; `measured` and `proposed` give a warning until a second project confirms them. Rule ids (P1, L5, ...) are the standard's. Worked example and proof: the game Satoshi's Deep (its `concept/voxel-quality-standard.md`).

**State (2026-12-10).** In the engine: this guide, the numbers, the palette check and the `evani-voxel` crate's block path (sizes, palette, block record, face surface, mesher; "Voxel blocks as Evani.commons items" below). Still planned: the shared world code (chunks, light, remeshing), the render hooks, the `voxel` look and the test card scene (`catalog/looks.json` says so). Until they land, the light, surface and glow rules are tested in your own kit, as Satoshi's Deep does.

**Open points.** The player viewpoint (first and third person) is being researched: F3 holds for a three-quarter camera only. The speed budget is set after the optimisation pass.

**The Voxel art style (WK08) follows this guide (2026-12-09).** The owner reset the Evani.commons Voxel style to the Satoshi's Deep block style: its block sizes are the four below, its own catalogue area is `catalog/materials/voxel_palette.json` (60 ramps that pass the palette check; the 48-material palette still applies to Voxel as to every style), and its light, fog and tone are `voxel_style` in `catalog/voxel-standard.json` (summary below). One part is not on the fixed sizes yet: Asset Studio's voxeliser still sizes cubes relative to each model (`geometry.cell`, radius-1 units) until real-size assets carry their metre size. New Voxel reference pictures come out in this look once the style's public preview (`catalog/styles/refs/WK08.webp`, the image input of every Voxel reference) is redone with `tools/style-previews` (its WK08 words are already this style's); replacing that live preview is the owner's call.

### The Voxel style's light, fog and tone

| Part | Value (from Satoshi's Deep) |
|---|---|
| Key and shade, outdoors (`town`) | Sun (1.0, 0.87, 0.63) at 1.05 from 51 degrees up; ambient (0.22, 0.26, 0.42); violet shadow tint 0.35; sunlit top to shaded side 3.8 to 1 (L2) |
| Underground (`caves`, `depths`) | No sun; a shaped fill (top 1.00, sun side 0.74, front 0.52, turned away 0.30, L4); cool blue fill in caves, mauve in the depths; block light warm (lava 15, lantern 14) |
| Fog | A light haze from 70 m, density 0.006, at most 0.45, towards the area's sky colour |
| Tone | PBR Neutral, no Fresnel offset, whitening 0.05 from 0.15: colours under 0.76 linear unchanged (P6); saturation after it 1.0 (P9); no screen-space shading (L8) |
| Halo | Glow only (G3); bloom 0.6 outdoors, 1.3 caves, 1.0 depths |

### A block or texture that isn't there yet

When a Voxel scene or asset needs a block or texture the style's catalogue area lacks, it is built as its own Evani.commons item first and then used; it is never faked or stood in for (the owner, 2026-12-10). The round asks the orchestrator for it; it becomes a child item of the scene or asset (a `new_blocks` entry, then a catalogue row or library entry, then its own Voxel column: docs/ASSET_STUDIO_GUIDE.md "Missing blocks (voxel too)"), built to this guide's numbers (a ramp that passes P1 to P5, one block size, 16 texels to the metre, no light painted in) and to a default seed, re-seedable. Its ramp joins `catalog/materials/voxel_palette.json` when its round is folded.

### Voxel blocks as Evani.commons items (2026-12-10)

The engine path for a voxel block item. The crate `crates/evani-voxel` (no dependencies; a game downloads it only when it lists a voxel block) holds the four sizes, the palette rules P1 to P5 (the one copy: `cargo xtask check` uses it too), the block record `evani_voxel::Block`, the face surface (Satoshi's Deep's, ported: at a block's default seed it gives that game's texels exactly) and the greedy mesher.

A block is **one file of plain data** in the procedural library, `crates/evani-procedural-lib/src/voxel_block_<name>.rs`:

```rust
// evani-block mod: feature = "voxel-block-<name>"
// evani-block voxel: voxel_block_<name>::BLOCK
//! <Name> (voxel block): what it is and where it came from.
use evani_voxel::{Block, Look, Size};
pub const BLOCK: Block = Block { key: "voxel-block-<name>", id: "block-<name>", name: "<Name>", seed: <default seed>,
    ramp: [0x..; 4], size: Size::Large, looks: [Look::MOTTLE; 3], glow: 0.0, light: 0, dark: false };
```

plus two `Cargo.toml` feature lines (`voxel-block-<name> = ["cat-voxel", "voxel-blocks"]` and its name in `voxel = [...]`) and its entry in `catalog/procedural/library.json` (category `voxel`, `styles.native` `["WK08"]`, `cargo` `["voxel-blocks"]`, `count` one more). Nothing else: a Commons round of a block changes exactly those, which pass the strict package rules (no `include*`, `env!`, `macro_rules`, `unsafe`, `extern`, block comments or `stripped!()`). The library registers it (build.rs), draws its painted shell (16 texels a metre, 32 for Tiny; no light painted in) with params `across`, `high` and `seed`, and its tests hold it to the standard (`voxel_blocks::tests`: P1 to P5, key and id, light and glow, seed and re-seed, size and budget, P8, the package rules). The first block is Stone (`voxel-block-stone`, from Satoshi's Deep). All 24 of Satoshi's Deep's look families are ported (2026-12-11), with every look extra: the accent (`Look.accent`, the look's second material's ramp), the overlays (`Look.overlay`: cracks, moss, soot and the stamp, whose 16 by 16 mark the record carries as `mark`), the lip (`Look.lip`, and `Block.lip`: the block its sides show below it) and the host rock of ores, crystals and a bookshelf's other books (`Block.host`). Every ramp is inline in the record (no reference to another file), so a block stays one file of plain data. A Medium or Fine block takes the small look as the game does (Molten keeps its own); a Tiny block draws its record's looks on its own 32-texel grid (grass blades' Gills). All 121 of the game's block records drawn this way match its own surface code texel for texel (5,018,112 texels, Large, Medium and Fine): `internal/voxel-crosscheck`, and `crates/evani-voxel/tests/satoshis_deep_texels.rs` holds one block a family or extra to the game's checksums. The game's belt turning and detail sliders are left out (full detail, unturned).

### Only the four sizes, never scaled (hard rule, 2026-12-11)

The owner (2026-12-10): a voxel cube is **1 m, 25 cm, 6.25 cm or 3.125 cm**, and never scaled. Any other cube, or a cube of one of the four sizes scaled up, down or stretched, is refused for good; it is not a review point.

- A block file holds only `use evani_voxel::...;` lines and its one `pub const BLOCK: Block = Block { ... };` of plain values, with `size: Size::Large` (1 m), `Medium` (25 cm), `Fine` (6.25 cm) or `Tiny` (3.125 cm), named once. No arithmetic, function, cast, number suffix, `static` or other item: nothing in the file can size or move a cube (`evani_voxel::record::file_problem`). A look may be spelled out field by field (`Look { tone: 0.3, ..Look::MOTTLE }`).
- A block's cubes are drawn only by the engine (`mesh::shell`, through `voxel_blocks.rs`), and every shell is whole cubes of its size on its own texel grid (`mesh::grid_problem`). A round may not change `voxel_blocks.rs`.
- `cargo xtask commons pack` refuses a round that breaks either with **`voxel-size`**; it goes back to its author (docs/ASSET_STUDIO_GUIDE.md Part 5). The library's tests (`voxel_blocks::tests`, run by `cargo xtask check`) hold every block in the engine to the same.

### The voxel registry (hard rule, 2026-12-11)

`catalog/voxel-registry.json` lists every voxel block id (`voxel-block-<name>`) and every Voxel palette material id (`catalog/materials/voxel_palette.json`) the engine and Evani.commons take. It began as the Voxel palette's 60 materials and the 121 blocks of Satoshi's Deep's `commons/REGISTER.md` (`via: "seed"`).

- `cargo xtask commons pack` refuses a round of a block that isn't listed, or a round that adds an unlisted block file, with **`voxel-unregistered`**. `cargo xtask check` (area `voxel registry`, an ERROR; `tools/evani-guide/src/voxel_registry.rs`) refuses an unlisted block in the library or its files, or an unlisted palette material.
- **A new block or material id comes in only through Evani.App's `block.needed` call**: it runs `cargo xtask commons block-needed --kind block|material --id <id> --by <project or column> --why <words> [--name <Name>] --json` on the main branch, which adds the id with `via: "block.needed"`; running it twice is once. Never add an id by hand, and never take a registered id for a different block. A round can't change the registry (it is outside the paths a version may carry).

## Before you start

1. **Name the reference picture** for each area (R1). Measure colours from it: a box of pixels, sorted by brightness, cut into four bands (R2). Never pick colours by eye.
2. **Pick the block size** for each model (F1): Large 1 m, Medium 25 cm, Fine 6.25 cm or Tiny 3.125 cm (half of Fine, for detail seen close up and for heroes that need it). One size per model. Every size is a power of two of the metre, so all four nest exactly.
3. **Write the block table** (below), so `cargo xtask check` tests your palette.

## The block table (checked)

`voxel-blocks.json` in the app folder, or `data/voxel-blocks.json` in the kit crate:

```json
{
  "format": "evani-voxel-blocks/1",
  "blocks": [
    { "id": "grass", "ramp": ["#344c22", "#4c662b", "#6b8033", "#989e42"] },
    { "id": "lava",  "ramp": ["#993117", "#d95411", "#ff7708", "#ffb219"], "glow": 1.0 },
    { "id": "bedrock", "ramp": ["#27222b", "#352d38", "#463b47", "#594b57"], "dark": true }
  ]
}
```

- `ramp`: four sRGB colours, darkest first: shade, base, lit, highlight.
- `glow` (optional, above 0): the block gives its own light; the brightness and saturation limits don't apply to it.
- `dark` (optional): deliberately dark (bedrock, coal); the lit step may be under 0.40.

`cargo xtask check` reads it for any game that has one (area `voxel palette`) and checks P1 to P5 below. A game without the file is not checked.

## Form (test: grid check, planned; review item)

- **F1.** One size per model; whole cubes; tight box (every side touched, bottom layer filled); pivot bottom-centre on the model's own grid (odd width: half a cube towards -x / -z); quarter turns only; at most 256 cubes a side. Every corner of every size is a whole number of 1/32 m; a Tiny model's pivot sits on the Fine grid (1/16 m).
- **F3.** Anything that must read at the default zoom is at least 4 screen pixels: work it out from the camera (pixels a metre at that distance times the cube edge). A single Tiny cube is about 1 pixel there: Tiny detail is for close views and smoother outlines, never the only thing that tells a model apart.
- **F4.** Silhouette first: a black-fill picture at the default zoom is recognisable. A 1.8 m person is about 29 Fine cubes or 58 Tiny cubes tall.
- Never paint light, shadow or corner darkening into a model. The look adds them.

## Colour (test: `cargo xtask check`, area `voxel palette`)

| Rule | Must hold |
|---|---|
| P1 | Every material is a 4-step ramp: shade, base, lit, highlight. Paint with the lit step. At most 128 materials a world, 255 colours a model. |
| P2 | Each step is 4.5 to 26 points (0.045 to 0.26 screen value) lighter than the one below. Glowing ramps may hold value and move in hue only. |
| P3 | Lighter is warmer: hue moves 8 to 60 degrees towards yellow over the ramp, never more than 1 degree colder between neighbours. |
| P4 | Unless it glows: saturation at most 0.70, value at most 0.90. |
| P5 | Nothing but glow is both bright (value over 0.8) and strongly coloured (saturation over 0.5). No neutral greys, no primaries. The lit step is at least 0.40 in value unless the material is deliberately dark (`dark`). |
| P6, P9 | The tone curve returns colours under 0.76 linear unchanged; no saturation is added after it (`render.saturation` 1.0). |
| P7 | A sunlit top face shows the lit step within 6 points a channel. |
| P8 | Surface variation moves along the ramp (hue too), never only brightness: the darkest and lightest texels of a face differ by at least 3 degrees of hue. |

## Light and shading (test: your kit's unit tests; the test card, planned)

| Rule | Must hold |
|---|---|
| L1 | One warm key, one cool ambient. In shade, blue is at least 1.5 times red. |
| L2 | Sunlit top to shaded side 3 to 5 to 1 in linear light. |
| L3, L4 | Every face direction the camera sees differs from its neighbour by at least 5 points, with or without a sun. |
| L5 | Darkest inner corner, as a share of the open face on screen: L 0.55, M 0.68, F 0.80, T 0.84; middle levels 38 and 73 percent of the way up; stored in linear light. Smaller cubes shade less. |
| L6, L7 | A darkened corner leans 0.6 of the way to the shade step's colour. A model is 0.6 as bright at its foot, back to full over 1 (L), 2 (M), 4 (F) or 5.7 (T) cubes: the square root of the edge in metres. |
| L8 | Corner and soft shade are in the meshes. No screen-space shading pass (leave `ssao` off). |
| L9, L10 | Light per cell, 0 to 15: sky light straight down without loss, both lights one less a step sideways, solid blocks stop them. Light is worked out from the blocks: never saved, never sent. |
| L11, L12 | After an edit only what it can reach is relit, and the result equals a fresh fill. Faces merge only when kind and all corner light numbers are equal. |
| L14, L15 | One preset per area in data, every field a parameter. A pit never goes black: its floor stays at least 0.06 screen value. |

## Surface (test: test card crops, planned; surface-code compile test)

| Rule | Must hold |
|---|---|
| S1 | 16 texels to the metre for the world and L, M, F: a 1 m face is 16 x 16, a 25 cm face 4 x 4, a 6.25 cm face one texel. A 3.125 cm (T) face is half a texel, so T faces are drawn on their own 32-to-the-metre grid, one texel each: models may be finer than the world's surface. |
| S2 | Every cell has its own tone, a lighter upper-left edge and a darker lower-right seam. In ramp steps: L tone 0.5, edge 0.6, seam 1.2 (one texel); M 0.4, 0.3, 0.9 (half a texel); F and T tone 0.45 only. On screen the seam is at least 8 points darker than both blocks, the top edge at least 3 lighter. |
| S3 | A 60 x 40 pixel crop of one flat face has a brightness spread of 0.015 to 0.07. Under 0.01 is a flat face and fails. |
| S4, S7 | Each material names one pattern, drawn on 1 m blocks only. Smaller cubes are their own detail. |
| S5, S6 | Detail fades from full at 2.5 screen pixels to nothing at 1, so nothing shimmers: one pixel of camera movement changes no far pixel by more than 4 points. No derivative functions in surface code (the shadow pass compiles it alone). |

## Glow

| Rule | Must hold |
|---|---|
| G1 | What glows is drawn unlit: in shade within 3 points of the same glow in the open. |
| G2, G3 | Glow is 1.0 to 1.5 times white (brightest channel); lit surfaces stay under the halo threshold (0.80). Only glow gets a halo. |
| G4 | Every glowing thing also lights its surroundings through the cell light, and walls stop it: rock 1 block away is at least 20 points brighter than rock 10 away. |
| G6 | At most 7 point lights, the ones nearest the player, with short ranges (they cast no shadows). |

## Darkness and faults (test: look guard bands, fixed-spot pictures)

| Rule | Must hold |
|---|---|
| D1 | A face turned away from every light still shows its fill at 0.35 screen value or more. |
| D2 | At most 5 percent of pixels under 0.04 (crushed) and at most 5 percent over 0.98 (clipped). |
| D3 | Mean screen value of a fixed picture: outdoors 0.40 to 0.65, underground 0.17 to 0.45 (proposed); brightest and darkest area at least 0.15 apart. |
| D4 | A lit place is at least 1.3 times brighter than the same rock away from light. |
| X1 | No test runs on a face's own plane and no two drawn surfaces share a plane: a face is hidden or cut with its block (test a point 1/64 m inside it: half a Tiny cube). Passes `cargo xtask geocheck <id> --zfight`. |
| X2 | Solid ground never shows the background: faces seen from behind are one flat underground colour. |

## Lowest tier

The look must hold with no shadow map, no halo and no point lights (Lite and Low tiers): everything above except the halo and point-light shapes lives in the meshes and the surface code. Take the pictures with the live `capture_frame` and its `tier` set to `lite` (docs/LIVE_API.md).

## How to check your work

1. Run `cargo xtask check` (the palette) and your kit's unit tests for the light, mesher and surface code.
2. Take your fixed views (the test card scene once it exists) and read the boxes in `catalog/voxel-standard.json`.
3. Make 3 to 5 close-up crop pairs against the reference (R3); list what still differs.
4. A number outside its band is a defect, or a written exception with its reason.
