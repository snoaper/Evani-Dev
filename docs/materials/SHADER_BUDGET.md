# Material shaders: one small shader per material, and the budget

Every catalogue material draws with its own small shader. There is no
all-in-one model shader: one that carried every compiled recipe took the
browser 21–28 s to compile on an RTX 4060 Ti (236.8 KB of WGSL), and every
model pipeline waited for it. A material's own shader is 36–58 KB (the
module the browser gets, measured in the material viewer's ship build) and
compiles in about 0.6–3.7 s, in the background.

## How it works (evani-render `material-split`, on with `material-recipes`)

- **The key.** A material's shader is keyed by (pass, sample count, recipe,
  character kind): the pass is opaque, see-through (blend), refracting glass
  or skinned; the sample count is 1x or 4x MSAA (glass is always 1x); the
  recipe is the block's recipe code, or 0 when the build has no stage case
  for it (no recipe, a character recipe, one the game doesn't list: all of
  them fall through to the lit stage's own values, so they share the
  no-recipe shader); the character kind is plain, skin, eye or hair.
- **The text.** The forward module through the character patch (only that
  kind's branch of `char_shade`), then the recipe patch with only that
  recipe in the stage and only that pass's see-through code, then the slot
  bodies and the engine's patches, then cut down to what the pipeline's
  entry points reach, without comments or indentation
  (evani-material-recipes `split::shake`). The condition
  layers stay the build's whole set behind the runtime mask, so turning a
  layer on never needs a new shader. This is the engine's own WGSL assembly
  (no new dependency); the idea of a bounded permutation key and building
  only the used code follows naga_oil and Bevy's shader cache (both
  MIT/Apache-2.0), with no code taken from either.
- **Built lazily, off the main thread.** A draw asks for its material's
  key; the build queue compiles it with `createRenderPipelineAsync` (up to
  four at once), and until it is in the material draws with the plain
  stand-in (an 11 KB `model_vs` + `model_fs` module) or, for a see-through
  one, opaque. A key no draw has asked for in half a second and not started
  is dropped, so the 1x keys stop once the 4x pass takes over. The 4x pass
  starts only once each finished 1x material has its 4x shader, so nothing
  steps back to the stand-in.
- **Live edits.** A slot edit (rim, fog, tone map, toon ramp...) rebuilds
  the material shaders drawn in the last half second that use the slot,
  together, in the background, from the variant cache when the body was seen
  before (160 pipelines kept); the others are dropped and rebuilt with the
  new body when next drawn. A Look Lab recipe edit rewrites the material's
  block: a new recipe code is a new key, built the same way.
- **The kit shadow pipeline** compiles off the main thread too, cut down the
  same way to what its `vs_main` and `fs_main` reach; until it is in, the
  shadow pass uses the plain mesh shadows (the previous kit pipeline after a
  code change). No pipeline on the web is created with the blocking call
  before its off-thread compile has finished.

## The budget (`cargo xtask check`, area `shaders`)

| Rule | Limit | Why |
|---|---|---|
| Each material shader | under **60 KB** (`split::MODULE_BUDGET`) | about what the browser parses, validates and compiles in well under a second off the main thread |
| Its recipe stage, a plain material | under **32 KB** (`STAGE_BUDGET` = 60 KB minus the 28 KB `TEMPLATE_ALLOWANCE`) | the check sizes each stage exactly as the game builds it; the largest today is 29.6 KB |
| Its stage, a character material (skin, eye, hair) | under **24 KB** (`CHAR_STAGE_BUDGET` = 60 KB minus the 36 KB `CHAR_ALLOWANCE`) | the kind's shading is in the rest of the module; its stage is the no-recipe one, 14.5 KB today |
| Distinct material shaders, a game | at most **12** (`GAME_PERMUTATIONS`) | each is compiled at start-up (once or twice, 1x and 4x); 12 keep a cold start within a few seconds |
| Distinct material shaders, a tool app (`kind = "tool"`) | at most **64** (`TOOL_PERMUTATIONS`) | the material viewer draws the whole catalogue (36 today) |

A permutation is one (recipe or none, recipe piece, character kind, pass); the
check counts the no-recipe shader, each listed stage recipe (each of its
pieces, for a recipe in pieces: stone counts three), each listed character recipe
(skin, hair, eye), and with `blend` the no-recipe and each see-through recipe
(glass, fire, glow, gem, organic) again, and with `refraction` glass once
more. A part (`wood-layouts`) and a condition layer add none.

The rest of a module (the forward module, lights, sky, and a character
kind's shading) is held under its allowance (28 KB plain, 36 KB character)
by evani-render's recipe shader test (`tests/recipe_wgsl.rs`,
`this_build_compiles_the_patched_stage`), which builds every real module of
the build it runs in, keeps 4 KB for the light and sky patches the web build
adds (measured 1.4–3.3 KB), checks each module under 60 KB, and validates
each with naga. Each module is cut to exactly the entry points its pipeline
compiles (evani-render `model::recipes::material_entries`, the list the GPU
side uses too): one vertex stage and the drawn stage, so with `skinning` the
skinned pass is its own module (`model_skin_vs`) and every other pass keeps
`model_vs` only. A plain material's module carries no character frame or
coverage mask (`split::char_only`: it reads neither).

Measured 2026-10-30 in the test with every app's options together (what
`cargo xtask check --quick` builds when the renderer changes: recipes,
character kinds, layers, skinning, point lights): the plain part 24.0 KB
(skinned 24.4 KB), a character part up to 31.8 KB (skinned 32.2 KB), the
largest module 54.3 KB, every one under its allowance with the 4 KB margin.
Before, the test cut every module to both vertex stages (1.1–1.5 KB the
engine never compiles) and plain modules kept about 0.75 KB of character
code they never run; with the Low cast shadows (+0.45 KB) that put plain
modules over the 28 KB allowance, in the viewer's own build too.

Measured in the material viewer (2026-10-29, ship build, headless Chrome on
an RTX 4060 Ti): the plain part 23.3 KB, a character part 28.0–30.1 KB, the
largest module 52.9 KB before the web patches; in the browser the material
shaders were 39.3–44.3 KB for the scenes measured. Every scene reaches its
finished look in 5.0–7.9 s from page start (it was 48–75 s with the
all-in-one shader) and in 0.7–1.3 s on a reload (48–75 s); no main-thread
task is over 0.29 s and the device is never lost. The pictures are the same
as before at Low and Ultra in every scene.

Both errors come with a `fix:` line: make the recipe's WGSL smaller (move
rarely used variants into an optional part, like `wood-layouts`; share
helpers through `rc_shared.wgsl`), or list fewer recipes or condition layers
in `[materials]`.

## Recipe pieces: each paint family its own shader (2026-11-24)

The 32 KB stage share is per material shader, and a shader used to hold its
whole recipe: every variant of stone (granular floors, the granite ball's
crystals, the pebbles' water-worn paint) sat in one stage, so each new
Evani.commons rock fought the others for the same 32 KB (the pebbles import
left 36 bytes; medium rocks needed about 3 KB more). A recipe can now be cut
into **pieces**: families of its variants whose paint is its own WGSL file
and draws with its own material shader, so **each piece has its own 32 KB
share**. Nothing about the budget changed: the 60 KB per shader (what the
browser compiles in well under a second) and the 28 KB allowance stand.

- **Files.** `rc_<recipe>.wgsl` is the recipe's common part: its entry
  `rc_<recipe>`, the helpers two pieces share and the structs the entry
  reads. Each piece is `rc_<recipe>_<piece>.wgsl` with a stand-in
  `rc_<recipe>_<piece>_stub.wgsl`: the same functions the entry calls,
  returning nothing (or, for a piece that is a part, a plain look).
- **Which text.** A material's shader is its recipe's common part, its own
  piece and every other piece's stand-in, then cut to what its entry points
  reach (`split::shake`), so the other pieces' code is never in it. The entry
  calls a piece only for that piece's variants, which always draw with that
  piece's shader, so a stand-in never runs. Tests and tools that take the
  whole recipe (`shader::recipe_wgsl`, the all-in-one `stage_wgsl`) get every
  piece and no stand-in: byte for byte the code before the split.
- **The key.** evani-render keys a material's shader by its recipe key
  (`split::key_code(recipe, variant)`): the recipe code (under 32) in the low
  five bits and the piece that draws the block's variant in the top three
  (up to eight pieces a recipe). Piece 0 is the recipe's default (every
  variant no other compiled piece claims) and keeps the bare code, so every
  recipe without pieces, and stone's granular materials, keep the key they
  had. A live edit that changes a material's variant moves it to the other
  piece's shader like any recipe change.
- **The check.** `cargo xtask check` sizes each piece's stage on its own
  against the share and counts each piece as a shader (a game that lists
  `stone` builds up to three; only the pieces it draws are compiled, lazily).
  evani-render's recipe shader test builds every piece's module.
- **Downloads.** A piece's text is in a game only when its feature is on.
  The three stone pieces that existed before the split (granular, crystalline,
  water-worn) come with `recipe-stone`, so every game and library block that
  lists `stone` draws exactly as before. **Every new piece is a part of its
  own** (`[materials] recipes = ["stone-<piece>"]`, feature
  `recipe-stone-<piece>`, `PieceSrc.part`), so a game that doesn't list it
  never downloads it; without it its variants draw with the default piece
  and the new piece's stand-in. A model whose material needs the part is a
  check ERROR with a fix, as for `wood-layouts`.

Stone, measured 2026-11-24 (the worst case the check sizes: every condition
layer, the cut-out and the style step):

| Stone shader | Stage before | Stage after | Room in the 32,768 B share |
|---|---|---|---|
| one shader, every variant | 32,732 B | (gone) | 36 B |
| granular (0-8, 10) | | 26,982 B | 5.8 KB |
| crystalline (9) | | 26,733 B | 6.0 KB |
| water-worn (11) | | 25,887 B | 6.9 KB |
| a new piece | | about 23,000 B + its own paint | about 9.7 KB for its paint |

Bytes a game downloads: the stone text it carries (stripped, as in the
wasm) was 12,694 B; it is now 12,798 B of common part and pieces plus 543 B
of stand-ins (+647 B raw; gzip -9 of the texts together 4,647 B without the
stand-ins, 4,704 B with them, so about +0.1 KB gzip of shader text, plus the
small piece table and key routing in code, in a game that lists `stone`;
nothing for a game that doesn't). A new piece adds its own text only to a
game that lists its part.

### Adding a piece (a new stone paint)

1. Write `shaders/rc_stone_<piece>.wgsl` (`// evani.shader.rc.stone.<piece>`
   first, helpers named `rc_stone_*`) and its stand-in
   `rc_stone_<piece>_stub.wgsl`; call its functions from `rc_stone` only
   under `b.variant == <its variant>u`. Shared helpers go in `rc_stone.wgsl`.
2. Add its `PieceSrc` (next free `id`, its `variants`, `part:
   Some("stone-<piece>")`) to `shader::ALL_PIECES`, a
   `#[cfg(feature = "recipe-stone-<piece>")]` row to `shader::PIECES`, its
   `StubSrc` to `shader::STUBS`, the feature
   `recipe-stone-<piece> = ["recipe-stone"]` to evani-material-recipes'
   Cargo.toml, and the variant's name to the stone schema and
   `catalog/materials/recipes.json`.
3. Add one line, `"recipe-stone-<piece>",`, to the list of the umbrella
   feature `recipe-stone-all` in evani-material-recipes' Cargo.toml (right
   under the feature table's `recipe-stone-all = [`). Nothing else turns the
   piece on in the viewers: see "The stone umbrella" below. Tests/stone_umbrella.rs
   fails, naming the line, when a `recipe-stone-<piece>` feature or a stone
   piece that is a part is not in it.
4. List `stone-<piece>` in the `[materials]` of every game that draws it.
   `cargo xtask check` sizes the new piece and counts it.

### The stone umbrella (`recipe-stone-all`)

A viewer app that must draw every library item (Evani.commons' render app,
`examples/proc-field/apps/commons-render`; the material view; the proc-field
dev scenes) enables **`evani-material-recipes/recipe-stone-all`** once, in its
dependency or feature line: `recipe-stone` and every stone piece that is a part
of its own. A new piece joins by the one line in step 3, which is in the crate's
own `[features]` table, the only part of a Cargo.toml a commons package may
change (`cargo xtask commons` refuses any other change), so a package never
edits an app's manifest and the viewers draw the new piece the moment it is
folded. In the material view the app's `recipe-stone` feature carries the
umbrella as an extra entry (the check still finds the token it needs).

It is never a default feature and never listed by a game: a game still lists
`stone` and only the `stone-<piece>` parts it draws in `evani.toml`, so its
download is exactly what it was (the umbrella changes no code, only which
features a viewer turns on; measured: nothing for a game).
