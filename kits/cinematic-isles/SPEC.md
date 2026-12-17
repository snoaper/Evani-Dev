# Valdora • WK24 Cinematic Realism

The live reference is https://evani.app/style-gallery/img/WK24.webp, SHA256 bbd2e3ca3acf7147cb35f69a3c6e4dc7763eeb21de65b779a8f0b9a8c9f4ac63. It supersedes the older alpine trail and apartment block for this test only. Use the full live panel PNGs supplied to workers. Never put these images in assets, on meshes, or in a game package.

The objective is a naturalistic European river valley under late-afternoon light. Real perspective, visible material response, purposeful placement, mass, occlusion and an explorable 3D space matter more than polygon totals. All shots belong to one level. A and D use the explorer's eyes. B follows a driveable vintage grand tourer. C follows the same explorer as an airborne third-person figure. Full-detail defaults. Build switches control which capabilities are included. No hidden screenshot substitutes, camera-conditioned scenery or painted-in subjects.

## Shared art contract

The reusable look is in `looks/evani-look-cinematic-realism`. Work in metres, Y up. For **all** comparisons the view points toward negative Z, so increasing X is screen right. Use sRGB hex values for normal-lit colour. The global sun comes from above left and behind the subject. Cool shadow detail, restrained warm highlights and a misty horizon. Materials assigned through `atelier::Mat`, using real relief and different roughness per surface. Use actual silhouette geometry for tiles, cloth folds, chain links, branches, framing, etc. Group case-specific meshes via `atelier::Batch`. Keep fewer than about 110 unique material/colour combinations per static district and 50 for an articulated assembly to fit Evani's limit of 1,024 separate custom mesh IDs in a scene. This is a material count, not a triangle budget. Batch groups compute centre-relative transforms on installation.

A district's coordinates are local to its anchor. Write ground relative to the anchor height. The engine offsets the assembly into the live world. Do not copy the other pilots' approach of a colour change over the same base meshes.

## A • The Cambria overlook

Anchor [0,16,0], eye [0,1.64,0] looking at [0,-0.10,-12], vertical FOV 44 degrees, aspect 1.799. Character eye view. Tall gnarled oak framing the left and sweeping across the top. Sun peeks between forks in the upper left. Broken dry stone wall recedes toward the path bend. The pale stony trail runs through flowered grass, snaking from low centre to a large winding river and small stone bridge between successive hills. High village clustered on the right skyline. Layered distances and rocks nearest the viewer. Keep the southeast connector toward the road free of collision.

## B • The lakeside bend

Anchor [60,5,-14], eye [-0.125,1.83,7.86] looking at [-0.125,0.40,-5.4], vertical FOV 32 degrees. Rear of the car faces positive Z in the image. Red touring coupé, engine below the rear glass, twin exhausts, round lenses, chrome, worn edges, matte dark tread. Two-lane asphalt curves to the right, timber rail and bright water on the left, exposed rock, roots and scrub on the right. Road surface y=0 local. Preserve the actual course. The car's local modelling coordinates face negative Z, X to the right, tyres touching y=0, width ~1.88 m, length ~4.02 m, roof ~1.33 m. On-road speed 0 at rest, B starts from a rolling sample for the repeatable shot.

## C • The mill race

Anchor [0,0,66]. Camera at [-0.26,1.20,9.20] aiming at [-0.26,0.59,0], vertical FOV 34 degrees. Explorer moves to the right. Left mossy stone lip ends x=-1.22, top y=0. Right timber deck begins x=1.22 with top y=0.26. Both walk surfaces span z=-1.55 to +1.55. A real ravine drops away. A working old cogwheel on left, timber posts, chained suspended crate, practical lantern on right, spray, falling water, wet rock and high stone viaduct in the background. Use different depths, leave the moving figure clear. Feet origin at jump apex about x=0.02,y=0.46,z=0. Natural running leap, arms, clothing, straps and legs must read.

## D • Bell yard

Anchor [55,0,73]. Camera [0,2.08,0] toward [0,1.0,-11.8] vertical FOV 45 degrees. Eyes on a small rustic square. Round roofed stone well slightly left at x=-0.55,z=-5.85. Old plaster, fieldstone, tiled timber inn with glowing open arch on the left, awning with visible folds and produce on the right, planted pots and barrels, irregular paving, puddles, steps, receding bell tower. Front entry from the west is via the near apron z = 0. Open the lane at x=+1.5. Occlusion, transitions and overlap sell depth.

## Control and handoff

The integration lead owns projection, collision, shared lighting and materials, gameplay wiring, all reviews, final selection, tests and documentation. No paid models. Astra workers supply isolated local commits with explicit ownership. A dedicated Playwright worker on a capped L4 performs only captures, measurements and input testing. The lead makes both decisions. Compare each area against its named panel and previous best under frozen settings, then check an offset view and a continuous gameplay route. Keep the full better world and preserve rejected versions and evidence outside the game.
