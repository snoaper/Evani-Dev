# Realistic set

Models that aim to look like real life, grouped by category. Each is a plain glTF 2.0 GLB. `<category>/index.json` lists its size, triangle count, search words and every outside source.

These files sit outside [library](../library) on purpose. A library receipt states that a file is AI-generated output, and a model carrying a photographed surface isn't wholly that.

## Rules for every model

| Subject | Rule |
| --- | --- |
| Place | `graphics/realistic/<category>/<id>.glb`, lower-case ids with dashes. Builders go in `<category>/source/`, pictures in `<category>/previews/`. |
| Scale | Real sizes in metres. Look the size up when unsure. |
| Direction | In the GLB, Y is up, the front faces +Z and the model rests on y = 0. In Blender, model with Z up and the front facing -Y. |
| Triangles | 5,000 to 60,000 as a rule and 100,000 at most. |
| File size | About 2.5 MB on average and 8 MB at most. |
| Textures | 2048 px main colour for a hero surface and 1024 px otherwise. The exporter halves normal and occlusion/roughness/metal maps. |
| Extensions | None required. Glass uses transmission and IOR as optional extensions. |
| Leaves, lace and mesh | Alpha test (`cutout=True`), never blending. |
| Moving parts | Doors, drawers, wheels and lids are separate named objects with the origin at the hinge or axle. |
| Brands | No logos, brand names or copies of a recognisable product design. |
| People | None. |

## Outside sources

- Surfaces: Poly Haven only, through `real.haven_maps()`, which checks the download and records the title, authors, link and CC0 licence.
- Your own baked or painted textures are fine. Add `"own_textures": true` to the entry if a model has no outside source.
- Finished models from outside, CC0 or not, need the project owner's yes because AGENTS.md says all content is original. Build your own geometry until this line changes.

## Make a model

Use Python 3.13.

```sh
python3 -m venv ~/real && ~/real/bin/pip install -r graphics/realistic/tools/requirements.txt
~/real/bin/python graphics/realistic/<category>/source/<file>.py
~/real/bin/python graphics/realistic/tools/render.py <category> <id>          # picture of the finished file
~/real/bin/python graphics/realistic/tools/render.py <category> <id> --close  # detail, saved in /tmp
python3 graphics/realistic/tools/check.py <category>
```

```python
import real
real.reset()
oak = real.material('oak', maps=real.haven_maps('oak_veneer_01'), tint=(.8, .7, .6))
# build with bpy, give every object a real.material()
real.box_uv(top, metres=1.2)
real.export('bedroom', 'oak-nightstand', 'Oak nightstand', ['nightstand', 'bedside', 'oak'])
```

Search surface names at `https://api.polyhaven.com/assets?type=textures`.

## What makes it look real

- Match a real object's construction: panel gaps, seams, stitching, screws, feet, thickness. Nothing is a bare box.
- Round every edge. `real.bevel()` uses 1 to 5 mm on most furniture.
- Keep texture scale true. Wood grain follows the length of each board, and boards differ in offset.
- Let soft things sag, wrinkle and compress. Cloth simulation works well for bedding and cushions.
- Break up perfection with small rotations, uneven gaps, wear on touched edges and dust in corners.
- Compare the full and close renders with photographs of the real thing, and redo what looks computer-made.

## Working in parallel

Branch from `claude/project-thread-5p0sz5`. Change only your category folder. If a shared tool needs a change, message the plants thread. Merge that branch into yours to pick up updates. Make sheets with `render.py <category> --sheet`.
