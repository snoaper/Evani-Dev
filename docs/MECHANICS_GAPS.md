# Starter mechanics: the gap list (2026-11-24)

The owner (Chris): "feel free to invent another 30 or so Mechanics and put them live on Evani, do not over lap and do not make 30
for the sake of 30 just cover more of the game mechanics we need".

This note is the first stage of that: which mechanics the 15 starters do not reach, decided from what the 127 genres of
`catalog/genres.json` and the kits of `ROADMAP.md` need. Every new one is a row of `catalog/mechanics/mechanics.json` (the one
registry, docs/MECHANICS.md) with its spec lines and run marks and `"status": "awaiting round 1"`: it has no Cargo feature and no
module yet, so the tab shows it as "not built yet" and its Evani.commons column builds it in round 1 (docs/MECHANICS.md "Adding
a starter"). Nothing here is built, reviewed, pictured or sent yet.

Built since (each in its own column's round, its catalogue row no longer "awaiting round 1"): `melee` (2026-11-25), `abilities`,
`ballgame`, `fallingblocks` and `enterexit` (2026-11-26).

Overlap between built starters (checked 2026-11-26), so a later one reuses rather than repeats:
- `enterexit` drives Driving's own car (`src/car.rs`, moved there so both share it) and walks with Explore's walker
  and orbit camera: no second car or walk. Flight and the other vehicles have no getting in or out.
- `abilities` and `melee` each have a pool that refills (mana; stamina), a quick move (dash; dodge) and a defence
  (shield; guard). They differ in kind: Abilities casts from slots with cooldowns, aimed from above (`camera::TopDown`,
  shared with Top-down), its dash a fixed distance to the aim and its shield a timed sphere that ignores every push;
  Melee is close up behind the biped, its dodge short with invincible steps and its guard held and only from the
  front, costing stamina per hit. A game wanting both uses both; a later starter with a pool or a dash takes one of
  these, not a third.
- `ballgame`'s ball (`ballgame::Ball`: rolling, bounces, a fast ball moved in parts so it can't pass a post) is the
  ball for `powershot` when that is built, not a second one.
- `fallingblocks` shares nothing with `digging` beyond grey cubes on a grid: one is a falling-piece well, the other a
  field to dig. `pushing` (crates on tiles, with undo) is a third kind and needs neither.

"Distinct" means what the player does and what the code must simulate differ in kind from every existing starter and from every
other new one. A faster car, a kart or a second camera on the same controller is not a new mechanic.

## The 15 starters there are (all built)

| Name | Id | Group | What it is |
| --- | --- | --- | --- |
| Explore (third person) | `explore` | On foot | Walk, run and jump with an orbit camera |
| Driving (arcade car) | `driving` | Vehicles | Throttle, steering, brake, handbrake, chase camera |
| RPG basics | `rpg` | On foot | Health, stamina, experience and level; interact with things nearby |
| Flight | `flight` | Air and space | A powered plane: lift, stall, bank, take-off and landing |
| Submersible | `submersible` | Water | A small submarine: thrust, rudder, ballast |
| Underground digging | `digging` | On foot | Dig blocks away ahead and below, fall into dug space |
| Platformer (side view) | `platformer` | On foot | Run and jump held to one plane, double jump |
| Top-down movement | `topdown` | On foot | Move seen from above, face the aim, dash |
| First person | `firstperson` | On foot | Walk, run, jump and look through the player's eyes |
| Climbing | `climbing` | On foot | Grab ledges, pull up, climb a wall with stamina |
| Boat | `boat` | Water | A floating hull with throttle and rudder |
| Spaceship | `spaceship` | Air and space | Six-direction flight with no gravity |
| Lane runner | `runner` | On foot | Auto-run, change lane, jump and slide |
| Tower view | `strategy` | Command | Pan and zoom, select units, send them somewhere |
| Hover vehicle | `hover` | Vehicles | Floats at a ride height and drifts through turns |

The live page https://evani.app/mechanics (its data file `/mechanics-gallery/mechanics.json`, fetched 2026-11-24) lists the same 15
with the same names and groups, ordered by group. It does not differ from the registry.

## The 27 new ones, in the order to build them

Batches of four, most needed first (the genres each one serves, by catalogue rank, decide the order).

| # | Name | Id | Group | Scope (one line) | Nearest existing | Why it is not that one | Genres it serves |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | Shooting | `shooting` | Combat | Aim and fire a gun: hitscan and projectile shots, ammo, reload, recoil and spread | `firstperson` | First person only moves and looks; this simulates shots, hits, ammo and recoil | tactical and military FPS, battle royale, hero, arena, cover, extraction, boomer, twin-stick, run and gun |
| 2 | Building | `building` | Life and crafting | Place, rotate and remove pieces on a snap grid with a ghost preview and support rules | `digging` | Digging only takes ground away; this places new pieces and holds them to snap and support | creator platform, voxel sandbox, base builders, survival, city builder, tycoon, life sim |
| 3 | Melee combat | `melee` | Combat | Light and heavy attacks in combos, block, dodge with invincible frames, stamina and lock-on | `rpg` | RPG has stats and interact, no combat; this simulates hitboxes, attack timing and defence | open-world RPG, soulslike, character action, 3D and top-down action-adventure, beat 'em up |
| 4 | Gather and craft | `crafting` | Life and crafting | Gather from grey resource nodes into a slot inventory and craft items from recipes | `rpg` | RPG says "no inventory"; this is items, stacks, recipes and gathering | voxel sandbox, survival, battle royale loot, open-world RPG, extraction, survival horror |
| 5 | Abilities | `abilities` | Combat | Ability slots with cooldowns and a mana pool: a projectile, an area blast, a dash and a buff | `topdown` | Top-down has one dash; this is a slot system of cast types, costs and cooldowns | MOBA, hero shooter, loot action RPG, MMORPG lite, action roguelite |
| 6 | Ball game | `ballgame` | Sports | Dribble, pass and shoot a ball at a goal with a teammate and an opponent | `explore` | Explore pushes boxes; this is ball possession, passing, a ball of its own and goals | football, basketball, car soccer, team sports, party games |
| 7 | Falling blocks | `fallingblocks` | Puzzle and rhythm | Pieces fall into a well; move, rotate with wall kicks, drop; full rows clear | `digging` | Digging removes ground blocks; this is a falling-piece grid with a seeded bag and line clears | block puzzle |
| 8 | Get in and out | `enterexit` | Vehicles | Walk up to a car, get in, drive, get out and walk again, the camera handed over | `driving` | Driving starts in the car; this is the hand-over between an on-foot and a vehicle controller | open-world crime, military FPS, battle royale, open-world adventure |
| 9 | Turn-based battle | `turnbattle` | Command | A party meets foes; a turn order, a command each (attack, skill, item, defend), damage from stats | `rpg` | RPG has stats but no fight; this is a turn queue, commands and a damage formula | monster collector, turn-based JRPG, deckbuilder roguelike |
| 10 | Talk and quests | `dialogue` | Life and crafting | Talk to grey NPCs: a branching dialogue from data, choices that set flags, a quest log | `rpg` | RPG says "no quests, dialogue"; this is dialogue trees, flags and quest states | open-world RPG, JRPG, visual novel, point-and-click, cinematic choice, interactive fiction |
| 11 | Grid tactics | `tactics` | Command | Turn-based squads on a grid: move ranges, action points, cover, attacks, an enemy turn | `strategy` | Tower view is real-time select and send; this is turns, tiles, ranges and action points | tactics RPG, squad tactics, turn-based wargame, isometric CRPG, board games, 4X, roguelike |
| 12 | Needs and moods | `needs` | Life and crafting | Grey agents whose needs run down choose what to do next; the player places objects and gives orders | `strategy` | Tower view units only go where they are sent; these choose for themselves by need | life sim, colony sim, virtual pet, tycoon guests |
| 13 | Farming | `farming` | Life and crafting | Till, plant, water and harvest crops on a tile field over in-game days, with energy | `building` | Building places static pieces; this grows crops over a day clock | farming sim, life sim, survival |
| 14 | Grab and throw | `carry` | On foot | Pick up a box, carry it, drop it, stack it and throw it | `explore` | Explore only pushes; this holds a body, carries it and throws it | puzzle platformer, first-person puzzle, immersive sim, physics sandbox, job simulator |
| 15 | Riding | `riding` | Vehicles | Mount an animal, ride it in gaits (walk, trot, gallop) with stamina, jump low boxes, dismount | `driving` | A car has throttle and grip; a mount has gaits, momentum turns, a jump and mount and dismount | 3D action-adventure, open-world RPG and adventure |
| 16 | Aim and power shot | `powershot` | Sports | Aim a direction, set the power on a meter, strike a ball that rolls, slopes and bounces | `topdown` | Top-down aims a body; this is a turn-based stroke of a ball with power, friction and bounces | golf and mini golf, table sports, artillery, physics puzzle |
| 17 | Tower defence | `towers` | Command | Foes walk a path in waves; place towers that pick targets by priority and fire | `strategy` | Tower view sends units; here a wave scheduler, path walkers and tower targeting play out | tower defence, MOBA towers, survivors-like waves |
| 18 | Stealth | `stealth` | Combat | Sneak past guards with vision cones and hearing; crouch, hide in shadow, make a distracting noise | `explore` | Explore has no one watching; this is guard perception and alert states | stealth action, survival and psychological horror, immersive sim |
| 19 | Horde survival | `horde` | Combat | A crowd of chasers closes in; weapons fire on their own; pick up experience and level up | `topdown` | Top-down is one body; this is many chasers, auto-fire and level-up picks | survivors-like, twin-stick waves, action roguelite |
| 20 | One-on-one fighting | `fighting` | Combat | Two fighters on one line: frame data, hitstun and blockstun, an input buffer with motion commands | `melee` | Melee is free 3D combat against many; this is a frame-exact duel with motion inputs | 2D and 3D fighting, platform fighter, boxing |
| 21 | Tank | `tank` | Vehicles | Tracks steer by speed difference; the turret turns on its own; the gun elevates and fires shells in an arc | `driving` | A car steers its front wheels and has no turret; this is track steering and an aimed gun | tank combat, military FPS vehicles, mech combat |
| 22 | Two-wheeler | `bike` | Vehicles | Ride a bike with lean and balance: lean into turns, wheelie, land jumps, fall when off balance | `driving` | A car cannot fall over; this simulates balance and rider lean | physics driving, open-world, skate and extreme sports |
| 23 | Block pushing | `pushing` | Puzzle and rhythm | Step tile by tile, push crates onto target squares, undo any move | `explore` | Explore pushes free boxes by physics; this is a grid state with rules and undo | logic puzzle, top-down action-adventure block puzzles, dungeon crawler |
| 24 | On the beat | `rhythm` | Puzzle and rhythm | Move and strike on a fixed beat; each input judged against the beat, a combo for staying on it | `topdown` | Top-down moves freely; here every action is timed to a beat clock and judged | rhythm action, tap rhythm, note-highway rhythm |
| 25 | Fishing | `fishing` | Water | Cast with power, wait for a bite, keep the line's tension in a band while reeling in | `boat` | The boat sails; this is a cast, a bite and a tension game on a line | fishing, open-world side activities |
| 26 | Gliding | `gliding` | Air and space | Open a glider in a fall, trade height for speed, ride updrafts, land and close it | `flight` | Flight is a powered plane from a runway; this is unpowered, from on foot, always coming down | open-world adventure, 3D platformer |
| 27 | Skateboard | `skate` | Sports | Push, ollie, grind a rail, manual, land tricks into a combo with a multiplier | `runner` | The runner runs on rails of lanes; this is free board momentum, grinds and a trick combo | skate and extreme sports, speed platformer |

### Batches

1. `shooting`, `building`, `melee`, `crafting`
2. `abilities`, `ballgame`, `fallingblocks`, `enterexit`
3. `turnbattle`, `dialogue`, `tactics`, `needs`
4. `farming`, `carry`, `riding`, `powershot`
5. `towers`, `stealth`, `horde`, `fighting`
6. `tank`, `bike`, `pushing`, `rhythm`
7. `fishing`, `gliding`, `skate`

## Considered and left out

- **Not a new mechanic** (an existing one, or a rule layer on it): a kart or arcade racer (Driving; drift-boost is a parameter),
  laps, checkpoints and AI racers (a race rule layer on Driving or Hover), anti-gravity racing (Hover), click-to-move and
  point-and-click walking (Tower view's move order), grid-step dungeon movement (Block pushing), cover and vaulting (a later
  Shooting round), a wanted level, traffic or a shrinking zone (game rules, not how the player moves or acts).
- **Real, but less needed than the 27** (no catalogue genre names them as core): swimming on foot, grapple and swing, helicopter,
  zero-gravity movement on foot, rail or train, pinball flippers, a paddle and ball, racket timing. Each can be added later the same
  way.
- **Not a grey-zone mechanic as the catalogue defines one.** Every starter's automatic run must move its player on the grey zone and
  knock a box over (the `run` check). Card play (deck, hand, piles), word games, idle numbers and swap-and-match grids have no body
  in a 3D zone, and giving them one only to pass that check would be dishonest. They need either a board format of their own (run
  marks without boxes) or to stay kits (match-3 is kit 003). That is the owner's call; nothing here weakens the check for them.

## How each new row is shaped

The same fields as the 15 (id, name, group, stage, summary, feature, scene, placeholder, controls, spec lines, run marks), plus
`"status": "awaiting round 1"`. Their spec lines carry what the column author and reviewer need, in words: the behaviour, the
camera, the parameters to register (`<prefix>.<id>.<name>`), what the automatic run's script does, and what is not in it. Every new
one plays on a scene that is already there (`shared`, `water` or `airfield`), with blocks and props of its own added in `reset`,
as Climbing adds its wall.
