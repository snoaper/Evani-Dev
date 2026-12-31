# Surface maps for browser hosts

[surface-maps.mjs](../crates/evani-render/web/surface-maps.mjs) bakes tileable
materials on a WebGPU device the host already owns. A recipe paints colour,
height and roughness in WGSL. The bake derives normals and occlusion from that
height at a real scale and fills every mip level. There are no image files to
download and no dependencies. The two source files come to about 36 KB gzipped.
A bundler leaves them out of an application that does not use them.

## Bake a set of layers

```js
import {surfaceMaps, surfaceRecipes, surfaceLayer} from './surface-maps.mjs'
const maps = await surfaceMaps(device, {size:1024, layers:[
    'moss',
    {recipe:'bark-corded', seed:3, knobs:{cords:9, knots:3}},
    {recipe:'cobbles', colors:[null, null, null, [.1,.16,.05]], metres:1.1},
]})
// Bind maps.albedo and maps.relief as texture_2d_array<f32>
// When the scene closes
maps.dispose()
```

| Texture | Format | rgb | a |
|---|---|---|---|
| `maps.albedo` | rgba8unorm-srgb | Base colour | Height from 0 to 1, linear |
| `maps.relief` | rgba8unorm | Normal x and y as `n * .5 + .5`, then roughness | Ambient occlusion |

Both are 2D arrays with one layer per entry. `maps.size` is their width and
`maps.layers` lists the completed layers, with the tile size and depth each one
was baked for. The layout matches the kit's [ground textures](GROUND_TEXTURES.md).

```wgsl
let base = textureSample(albedo, wrap, uv, layer);
let r = textureSample(relief, wrap, uv, layer);
let xy = r.xy * 2. - 1.;
let n = normalize(tangent * xy.x + bitangent * xy.y
  + normal * sqrt(max(0., 1. - dot(xy, xy))));
let rough = r.z;
let sky = r.w; // for ambient light only
```

Use a repeating sampler with linear filtering between mip levels and some
anisotropy. X points along rising u and Y along rising v (the OpenGL
convention). Recipes are drawn with v pointing up: stains run down, shingles
overlap downwards and planks stand upright. If v runs down on your meshes,
sample at `1 - v` and turn the bitangent round.

Repeat a tile every `metres` of surface to see it at its intended size. The
height in the alpha channel spans `relief` metres, for parallax or for blending
two layers by height. On wide open ground the repeat shows in the distance.
Blend two seeds of a recipe with a slow mask to hide it.

Each mip level averages colour in linear light and normals as vectors. The
length an averaged normal loses becomes roughness, so a distant surface keeps
its sheen and does not sparkle.

## Describe a layer

A layer is a recipe id or an object with any of these fields.

| Field | Meaning |
|---|---|
| `recipe` | An id from the table below |
| `wgsl` | Your own source instead. Together with `recipe` it keeps the knobs and colours of that recipe |
| `seed` | A whole number from 0 to 4294967295. The same layer always bakes the same picture on a device |
| `colors` | Up to four linear RGB colours from 0 to 1. `null` keeps the recipe's own |
| `knobs` | Up to eight numbers in the order of the table, or an object of names. Values outside the range are limited to it |
| `metres`, `relief` | Width of one tile and depth of its height, both in metres. They set how steep the normals are |
| `tiles` | `false` stops normals and occlusion from reading across the border |

`surfaceLayer(layer, changes)` completes and checks a layer without a device.
`surfaceRecipes` lists every recipe with its id, title, colours, WGSL and knobs
(name, default, smallest and largest value), which is enough to build a panel of
sliders. The comment above each recipe in
[surface-recipes.mjs](../crates/evani-render/web/surface-recipes.mjs) names its
four colours.

## Recipes

Knobs run from 0 to 1 unless a range is shown. Whole counts such as cords or
rows are rounded, so a tile has no seam at any setting. `knotSize` in
`bark-corded` and `size` in `pebbles` are shares of the tile width.

| Recipe | Shows | Tile and depth | Knobs |
|---|---|---|---|
| `bark-corded` | Thick ropes of bark that merge, part and flow round knots | 1.2 m, 90 mm | cords 7 (3 to 16), wander 0.7 (0 to 1.2), weave 0.5, fibres 0.6, knots 2 (0 to 4), knotSize 0.09 (0.03 to 0.18), wear 0.5, growth 0.25 |
| `bark-plated` | Tall interlocking plates with flaking layers and warm flanks | 1.2 m, 80 mm | plates 6 (2 to 12), stretch 2.4 (1 to 4), gap 0.4, flakes 0.6, warm 0.4, weather 0.5, fibres 0.5, growth 0 |
| `bark-smooth` | Leaf scars round a smooth stem, for palms, vines and beech | 1 m, 50 mm | rings 7 (1 to 40), lip 0.55, waver 0.5, streaks 0.5, pores 0.3, patches 0.5, growth 0.25, flutes 0.5 |
| `bark-peeling` | Pale torn strips over warm inner bark | 1.2 m, 50 mm | strips 6 (3 to 14), cover 0.6, curl 0.6, ragged 0.5, fibres 0.5, dashes 0.4, warm 0.5, sway 0.5 |
| `moss` | Soft cushions with a pile of tiny leaves | 1 m, 90 mm | clumps 4 (2 to 9), depth 0.7, tufts 0.6, sprigs 0.6, fresh 0.4, shade 0.6, drift 0.5 |
| `turf` | Short blades, combed by the wind | 1 m, 50 mm | tufts 14 (8 to 26), length 0.75, width 0.6, comb 0.6, dry 0.08, patches 0.5, shade 0.5, bend 0.6 |
| `forest-floor` | Fallen leaves and twigs over dark soil | 1.4 m, 65 mm | leaves 0.75, size 8 (4 to 14), curl 0.6, twigs 0.5, crumbs 0.6, damp 0.35, colour 0.6, veins 0.6 |
| `soil` | Crumbling clods, root threads and half-buried stones | 1.2 m, 90 mm | clods 6 (2 to 14), crumbs 0.6, stones 0.35, size 0.5, damp 0.4, roots 0.2, variety 0.5 |
| `sand-ripples` | Wind ripples that fork, with grit in the troughs | 1.6 m, 50 mm | ripples 11 (3 to 30), waver 0.5, forks 5 (0 to 8), steep 0.55, grain 0.5, grit 0.4, dunes 0.5, cross 0.35 |
| `snow` | Round drifts and wind-cut tongues. Single crystals glint through the roughness | 2 m, 140 mm | drifts 3 (1 to 8), wind 0.5, scallops 0.5, grain 0.5, sparkle 0.5, shade 0.5, crust 0.3 |
| `ice` | Long fractures with veils, trapped bubbles and scratches | 1.6 m, 12 mm | cracks 2 (1 to 6), veils 0.6, bubbles 0.45, scratches 0.5, frost 0.35, cloud 0.5, melt 0.5 |
| `boulder` | Rounded stone with worn scoops, pits and thin lichen | 1.6 m, 140 mm | bulges 3 (1 to 7), pits 0.35, speckle 0.5, lichen 0.4, seams 0.35, stain 0.4, polish 0.3, chips 0.6 |
| `strata` | Sandstone beds and thin sheets with weathered ledges | 2 m, 200 mm | beds 5 (2 to 12), wave 0.45, ledges 0.6, laminae 0.5, joints 0.4, hollows 0.4, bands 0.6, stain 0.35 |
| `cobbles` | Domed stones with gravel and moss in the joints | 1.4 m, 80 mm | stones 7 (3 to 14), gap 0.4, round 0.6, uneven 0.5, worn 0.5, moss 0.3, variety 0.5, pits 0.35 |
| `pebbles` | Rounded stones of mixed sizes, loose on gravel and sand | 2 m, 130 mm | amount 0.6, size 0.175 (0.08 to 0.35), spread 0.6, sand 0.4, round 0.7, variety 0.6, wet 0.25, veins 0.35 |
| `cut-stone` | Dressed blocks in courses, with bevels, chisel strokes and mortar | 2 m, 50 mm | courses 5 (2 to 12), blocks 3 (1 to 8), joint 0.4, bevel 0.5, tooling 0.5, chips 0.45, variety 0.5, stain 0.4 |
| `planks` | Boards along v with grain bent round knots, butt joints and nail heads | 1.6 m, 30 mm | boards 6 (2 to 14), grain 0.6, knots 0.4, gap 0.4, cup 0.5, nails 0.6, variety 0.5, weather 0.3 |
| `shingles` | Overlapping rows of uneven wooden tiles | 1.6 m, 70 mm | rows 7 (3 to 14), across 8 (3 to 18), uneven 0.5, thick 0.6, grain 0.5, curl 0.5, variety 0.6, moss 0.25 |
| `thatch` | Straw in overlapping courses with ragged ends | 1.6 m, 100 mm | courses 3 (1 to 8), bundles 8 (4 to 18), ragged 0.5, straw 0.6, stray 0.35, weather 0.35, variety 0.5, ties 0 |
| `plaster` | Sweeps of a trowel with hairline cracks | 2 m, 24 mm | strokes 4 (2 to 12), sweep 0.7, cracks 0.3, chips 0.2, grit 0.4, swell 0.5, stain 0.4, mottle 0.6 |
| `knit` | Stocking stitch in plied yarn, with optional stripes | 0.24 m, 7 mm | stitches 16 (6 to 40), rows 20 (6 to 50), thick 0.6, twist 0.6, fuzz 0.5, uneven 0.4, stripes 0 (0 to 8), fleck 0 |
| `leaf-blade` | One whole leaf with its midrib along v and the tip at the top. **Does not tile** | 0.16 m, 9 mm | veins 9 (3 to 20), rise 0.34 (0 to 0.8), blister 0.6, net 0.5, mottle 0.4, edge 0.35, spots 0.06, gloss 0.5 |
| `coral` | Low cups with open polyps | 0.5 m, 28 mm | cups 7 (3 to 16), rim 0.5, tentacles 0.6, arms 11 (7 to 18), depth 0.5, grain 0.5, variety 0.5, swell 0.5 |
| `seabed` | Soft ripples with shells, pebbles and shell grit | 1.4 m, 45 mm | ripples 7 (2 to 20), waver 0.5, shells 0.4, size 0.5, grit 0.5, pebbles 0.35, mounds 0.4, tint 0.5 |
| `fleece` | A short soft coat that lies downwards, with optional markings | 0.5 m, 16 mm | locks 12 (6 to 24), length 0.5, sweep 0.5, strands 0.6, clump 0.5, soft 0.5, variety 0.5, marking 0 |

## Use textures you already own

Pass `albedo`, `relief` or both to fill the host's textures. Each needs the format
from the first table, the requested size, at least as many layers as the list
and `RENDER_ATTACHMENT | TEXTURE_BINDING` usage. The bake writes from layer 0 and
fills the mip levels the texture has, so allocate a full chain. The two textures
must have the same number of levels. `dispose()` never destroys a host texture.

## Write a recipe

```js
const tiles = await surfaceMaps(device, {layers:[{
    title:'Glazed tiles', seed:5, metres:.6, relief:.004, knobs:[6],
    colors:[[.5,.48,.44], [.03,.12,.2], [.08,.3,.38]],
    wgsl:`fn surface(uv: vec2f, s: Spec) -> Surface {
      let column = slot(uv.x, s.knobs[0].x, 0., 1u);
      let row = slot(uv.y, s.knobs[0].x, 0., 2u);
      let id = dice(vec2i(column.index, row.index), 3u);
      let edge = corner(vec2f(column.edge, row.edge) - .02, .08);
      let glaze = mix(s.colors[1].rgb, s.colors[2].rgb, id.x) * (1. + .1 * fbm(uv, vec2f(9.), 4, 4u));
      let face = smoothstep(0., .02, edge);
      return Surface(mix(s.colors[0].rgb, glaze, face), .2 + .7 * shoulder(edge, .1), mix(.9, .16, face), 1.);
    }`,
}]})
```

`surface` returns linear colour, height, roughness and openness. Leave the last at
1, or lower it where a gap hides more light than the height shows. It runs four
times for every texel. `s` holds `colors[0..3]`, the eight knobs as
`knobs[0].xyzw` and `knobs[1].xyzw`, `metres` and `relief`. A source that does not
compile rejects with the line and column in your own text.

| Helper | Gives |
|---|---|
| `noise(uv, count, salt)`, `fbm(uv, count, octaves, salt)` | Smooth noise from about -1 to 1 |
| `cells(uv, count, jitter, corner, salt)` | Irregular cells: offset and distance to the centre, distance to a rounded border, three random numbers |
| `cushions(uv, count, jitter, crease, salt)` | Soft domes that press together |
| `facets(uv, count, wear, salt)` | Shallow scoops that meet in worn ridges |
| `spots(uv, count, share, small, large, salt)` | Scattered round spots |
| `slot(x, count, jitter, salt)` | Uneven divisions along one axis, such as boards or courses |
| `bands(uv, count, forks, salt)` | Level bands that fork, like combed sand |
| `dice(cell, salt)`, `wrapped(cell, size)` | Three random numbers for a lattice cell, and the cell it repeats |
| `fade(count)` | Weight that removes detail too fine for the bake |
| `shoulder`, `terrace`, `corner`, `bell`, `smin`, `smax`, `turned`, `nearest`, `temper` | Small shaping functions, described in the source |

Counts are cells per tile. To change the size of a pattern change its count and
leave `uv` unscaled. You may bend `uv` with another noise first. With its own
`salt` for every use, the result varies and still tiles.

Write a square as `x * x`. WGSL leaves `pow` of a negative number undefined, so one
graphics card returns the square and another leaves a hole.

## Cost

A layer takes 11 MB of graphics memory at 1024 and four times as much at 2048,
both textures and all mip levels included. A bake at 1024 borrows about 40 MB
more until it ends. Layers are submitted one at a time, so the host's own
frames fit in between.

On an Apple M5 Max in headless Chromium, with other graphics work running, all
25 recipes at 1024 took 0.4 s the first time and 0.3 s once the programs were
ready. Single layers took 5 to 20 ms, with `pebbles` and `boulder` the slowest.
Safari's engine was about as fast. Other devices have not been measured, so bake
behind a loading screen. Programs are kept per device. A new seed, colour or knob
compiles nothing.

## Checks

`node --test crates/evani-render/web/surface-maps.test.mjs` covers validation,
ownership, mip levels and reuse. On a secure origin with WebGPU, run
`await (await import('./surface-maps.check.mjs')).checkSurfaceMaps(device)`. It
compares known shapes with values worked out by hand and bakes into textures the
host owns. At the usual, smallest and largest settings a repeating recipe must
have no seam, and no recipe may use `pow`, `sqrt`, `log` or `asin` outside the range
WGSL defines.
