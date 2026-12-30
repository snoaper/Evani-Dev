# Review rounds: garage, garden and street

Each round: render every model whole and close up, compare it with the real object, fix the weakest points, push it on its own.

## Round 1: surfaces and missing parts
- Zinc: camouflage-like crystals replaced by fine spangle, white bloom and water marks.
- Paint: sun-chalked tops, mottling, chips with a dark rim over bare metal or rust.
- Outdoor models: dirt washed down upright faces in runs, rust stains below chips.
- Steel: smudges, fine scratches, pits on older tools; chrome stays clean.
- Concrete: algae and dirt runs. Cast iron: worn, polished high points.
- Outdoor wood: greyer, less orange, checks along the grain. Tool handles: hand grime and nicks.
- Sheet metal and castings: slow swells in the surface so highlights break up. Dents in the dustbin and barrow.
- Chainsaw: body seam, vents, caps, stop switch, curved hand guard, bar markings, warning label.
- Bench grinder: framed eye shields. Parasol: sagging panels, wavy valance, stitching. Hammer: slimmer claw.
- Workbench: pegboard, oil stains, paint drops. Ladder: rating label. Jerrycan: embossed text. Spade, fork, mower wheels: dried soil.

## Round 2: close-ups
- Broken parts found and fixed: twisted bench armrest, spirit level windows cut in the wrong place, chain-link weave that never formed diamonds, wrench adjusting screw hidden in a solid pocket.
- Markings: paint can directions and bar code, drill and grinder rating labels, disc label, stamped sizes on wrenches, etched saw blade, embossed bin and jerrycan text, heavier STOP lettering.
- Fire pit: sawn log ends with rings, darker rust, scattered charcoal. Tool chest: sockets and wrenches in the open drawer, lock and vents.

## Round 3: sharpness up close
- Relief maps doubled to 2048. Texture space moved from hidden faces (butt joints, insides, undersides) to visible ones.
- Dust is now fine grit that gathers in corners, not soft clouds.
- Weathered wood on the picnic table, bins, bench, fence and mailbox is greyer and drier.

Most models were rebuilt once with the changes from rounds 2 and 3 together.

## Round 4: signs of use
- Manhole studs polished by tyres. Barrier: tyre scuffs. Pots: rough potting soil and salt bloom. Picket gate and garden chair: brushed paint with grain, cracks and flakes.
- Lawn mower: grass clippings, soil and labels. Shelving: boards made of pressed wood flakes. Cable reel: rating plate. Parasol: woven fabric and a plainer pole.

## Round 5: texture use and shapes
- Rebuilt how each model's surface is laid out on its texture. Many models used less than half of it and the axe used almost none; most now use about 65 to 85 percent, so everything is sharper at the same file size.
- Ash handles: visible growth rings and a paler, less orange colour.
- Crowbar claw, axe cutting edge and hammer claw reshaped after the real tools.

## Known limits
- Very close up (a hand's width away) the largest models still look slightly soft: one 2048 texture covers the whole fence, shelving, parasol or lamp post.
- The chain-link fence wastes most of its texture, because it is hundreds of thin wires.
- Dirt and wear are generated, so they are believable but not copied from one real object.

## Rebuild status (2026-12-30, 12:25 UTC)
The generators hold every round 4 and 5 change. These models still had their last rebuild to do when this was written; one that has a later commit is done (`git log -1 -- <name>.glb`):

adirondack-chair, adjustable-wrench, angle-grinder, bike-rack, cable-reel, chain-link-fence, claw-hammer, combination-pliers, combination-wrenches, concrete-barrier, cordless-drill, crowbar, fence-panel, fire-pit, garden-fork, garden-spade, hacksaw, hand-saw, hand-truck, kettle-grill, lawn-mower, leaf-rake, mailbox, manhole-cover, metal-toolbox, paint-can, parasol, parking-meter, patio-chair, patio-table, picket-gate, picnic-table, sawhorse, screwdrivers, secateurs, sledgehammer, spirit-level, splitting-axe, step-ladder, stop-sign, storage-shelving, street-lamp, tape-measure, terracotta-pots, tool-chest, watering-can, wheelbarrow, workbench

Rebuild one with `REAL_OUT=.. REAL_RES=2048 python source/build.py <name>` (Python with `bpy`), run from this folder with REAL_OUT set to this folder's full path.
