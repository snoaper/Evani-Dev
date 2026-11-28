# Starter mechanics (code items)

A **mechanic** is how a kind of game plays: walking and jumping, driving, an RPG's stats and interaction. Evani.Dev ships a set of
**starter mechanics** a game can begin from, in the manner of a starter template: each runs on a neutral grey zone with a few grey
rigid boxes to jump on, drive into and knock over, and a primitive placeholder (a simple biped, clearly not a human, or a simple
vehicle). They are **code**, not art: there is no reference picture, the review is a code review, and nothing is ever sent to
Evani.app.

The owner's words (2026-11-18): "We need mechanics inside the Evani Commons, but they're not visual, they're code-based ... the
reviewer for mechanics is not reviewing visual, it is reviewing code", checked by "code review plus an automatic test run in the 3D
viewport", on "a grey zone with a couple of grey boxes to jump on and knock over ... a very simple model ... just so people can pick".

## Where things are

| What | Where |
| --- | --- |
| The list: every starter's id, name, group, stage, summary, scene, placeholder, controls, spec lines and run marks; the five checks of a code review; the scenes | `catalog/mechanics/mechanics.json` (format `evani-mechanics/1`) |
| The code: the shared grey zone, the placeholders, the on-foot controller, the car (Driving and Get in and out), the cameras, one module and one Cargo feature per starter, each starter's own script for the automatic run | `crates/evani-mechanics` |
| The scenes other than the shared grey zone (an airfield, a basin of water, a field of blocks to dig, open space, a running track), each behind the feature of a starter that plays on it | `crates/evani-mechanics/src/scenes.rs` |
| The grey rigid boxes (fall, stack, get pushed, tip over; deterministic) | `evani-physics`, feature `bodies` |
| The app a starter opens in (its own workspace) | `examples/mechanics/apps/mechanics-zone` |
| The automatic run in the 3D viewport | `tools/mechanics/mech-run.mjs` |
| The Evani.commons tab's copy of the list | `tools/evani-commons-tab/mechdata.js`, written by `node tools/mechanics/gen-mechdata.mjs` |
| The tab's side (the Mechanic item type, the code review) | `tools/evani-commons-tab/mechanics.js`; docs/EVANI_COMMONS.md "Mechanics" |

A starter is **built** when `crates/evani-mechanics` has its Cargo feature. The catalogue may list starters that are not built yet
(a later stage): the tab shows them as "not built yet", and they can't start a game or be loaded. Such a row says
`"status": "awaiting round 1"` and a built one does not (`cargo xtask check` holds both ways). Twenty-three starters are built; 19
more, chosen from what the catalogue's genres need, are listed awaiting their round-1 build in an Evani.commons column
(docs/MECHANICS_GAPS.md: each one's scope, its nearest built starter and why it is not that one, and the order to build them). A starter goes into the crate only when its tests pass, its run does what its script says and
its automatic run in the 3D viewport passes twice with the same numbers.

## The scenes

Every starter plays on the **shared grey zone** unless it needs ground of another kind (the catalogue's `scene`). A scene of its own
is built the same way (flat grey, a grid, grey boxes) and is compiled in only with a starter that plays on it, so a game started
from Explore carries none of the airfield. Every scene stays at or above the ground (y >= 0).

| Scene | What is there | Played on by |
| --- | --- | --- |
| `shared` | A 60 m grey square with a grid and a kerb; a ramp up to a platform, three steps; free boxes: a low wide one to jump on, a tall thin one that tips, a row of cubes, a stack of three, a small pyramid | explore, driving, rpg, platformer, topdown, firstperson, climbing (with a climbing wall, a big box and a tall box of its own), strategy, hover, building (its low wide box starts on a deck of its own pieces), melee (with two training dummies of its own: a tall box on a low fixed stand), crafting (with its three resource nodes in the open ground behind the boxes), abilities, ballgame (with a pitch marked on the open side, z under -4: goal lines at x = -21 and 21, a goal of fixed blocks on each, and a stack of three light boxes beside the goal at +x), fallingblocks (with its upright well of its own near the far kerb, open toward the middle: a plinth, two walls and a back panel; the zone's own boxes are behind its camera and never touched), enterexit |
| `airfield` | The zone made larger (300 m), a runway strip, box stacks beside it and a row of stacks across the take-off line past its end. Its edge is a wall of air: the plane is held in | flight |
| `water` | A basin 6 m deep. A free box's weight against water decides what it does: sunken ones lie on the floor (a tall one that tips, a stack, a row), floating ones ride at the surface (cubes, a raft, two tall buoys). The water lifts and slows whatever is in it | submersible (in it), boat (on it) |
| `dig` | A field of 1 m blocks, 8 by 8 and 4 layers deep, standing on the ground with a ramp up to its top. The lowest layer is bedrock; any other block can be dug away, and what rested on it falls. A tall box stands at the rim | digging |
| `space` | No ground and no pull: a volume 120 m across, from 3 m to 45 m above a grid of lines that marks the level (there is nothing under the grid). Grey boxes hang still until something hits them, then drift and spin: a gate of two cubes, a tall thin box, a wall of nine, a ring of eight, a stair of slabs and a loose cloud. Nothing casts a shadow | spaceship |
| `track` | A straight grey strip of three lanes, 144 m long, with a cross line every 10 m: low boxes to jump, stacks of cubes and tall thin boxes to run into, and bars to slide under (each a beam over two lanes, its underside 1.1 m up and its top over a standing biped's head, on a post at each end). Past its end a run starts again from the near end with every box back | runner |

**Knocked over** is counted the moment a free box tips past 45 degrees, and stays counted (`Zone::step`). On the ground that
means it fell. A floating box has no face to rest on: the boat's buoy is knocked flat, then comes back up while the hull pushes
it on, and it still counts. A box spun flat about its own up axis never counts.

## The starters built so far

| Starter | Placeholder | What it adds | Keys |
| --- | --- | --- | --- |
| `explore` | biped | Walk, run, jump (coyote time, jump buffer), an orbit camera that comes in front of a box, the ramp or a step between it and the biped (never inside one, never under the ground); on touch a look pad and a turn stick | W A S D, Shift, Space, mouse or arrow keys |
| `driving` | vehicle | Throttle, brake and reverse (each pedal brakes a car going the other way first), steering that eases in and turns less at speed, a handbrake that locks the rear so it swings out and slides, the ramp's slope pulling it back (the handbrake holds it), four corner spheres that push boxes over and stop at every block and step, a chase camera with a smooth lag | W S, A D, Space |
| `rpg` | biped | Health, stamina, experience and level as data; sprint drains stamina; interact with a shrine, a chest, a lever | W A S D, Shift, E, Space |
| `flight` | plane | Lift that grows with speed, a stall, a bank that turns, take-off and landing; the throttle is a lever that stays where it is left | W S pitch, A D roll, Q E rudder, Shift and Z (or R and F) throttle |
| `submersible` | submarine | Thrust, a rudder that bites with speed (and turns it the other way astern), ballast that rises, sinks and trims itself back to neutral, water drag that brings it to a stop once the thrust ends; a hull of four spheres (bow, middle, stern, tower) that tips with it as drawn, levels off at the floor and the surface and never leaves the water; it pushes and tips sunken boxes and lifts floating ones | W S, A D, Space rise, C dive |
| `digging` | biped | Dig the block ahead (feet first, then head) or the one underfoot after a dig time; fall into dug space; a cutaway so the camera sees into a tunnel | W A S D, E dig, C dig down, Space |
| `platformer` | biped | Run and jump held to one plane, seen from the side: a short press is a short hop, coyote time, a jump buffer, one double jump | A D, Space or W |
| `topdown` | biped | Move seen from above, face the aim point, a dash with a cooldown that knocks a free box over | W A S D, mouse aim, Space dash |
| `firstperson` | biped | Explore's walk, run and jump through the player's eyes: mouse look by the pointer lock (asked for only after a click), a look pad on touch | W A S D, mouse, Shift, Space |
| `boat` | boat | A hull that floats and bobs, a throttle, a rudder that turns it only while it moves, water drag and drift | W S, A D |
| `spaceship` | ship | Thrust on all six directions, turning about all three axes, a flight assist that slows it to a stop when the controls are let go | W S, A D, Space and C, mouse or arrow keys, Q E roll |
| `climbing` | biped | Grab a ledge and pull up onto it (how it gets onto a box too high to jump on); take hold of the climbing wall and move up, down and sideways on it with stamina that runs down; let go and fall | W A S D, Shift, Space, E grab |
| `runner` | biped | Runs forward by itself at a pace that rises slowly; lanes change with a short glide; a jump clears a low box, a slide passes under a bar; a knock shoves what it ran into at the top (a tall box tips, a stack comes apart) and costs pace, which comes back | A D, Space or W, S slide |
| `strategy` | biped (three units) | A tower-view camera that pans and zooms inside the zone; select a unit or all; send the selected units somewhere: they walk side by side, round the fixed blocks (blocks that stand together are one obstacle) and through the free boxes | W A S D pan, wheel or = and - zoom, click, Q all, right click or E send |
| `hover` | hover craft | A craft held at its ride height by two lift cushions (springs); it turns on the spot and keeps its slide through a turn (a drift); a boost for a short time, then a wait | W, S brake, A D, Space boost |
| `shooting` | biped, two grey guns | First person's walk and look, with two guns: a hitscan rifle (the first box, block or ground on the line is hit at once) and a launcher of grey balls that fly and fall. A hit pushes a free box at the point struck along the shot (a fixed block keeps its place and a mark); each gun has its own magazine, fires nothing empty and reloads over a reload time; each shot kicks the view up and it settles back; spread grows walking and firing fast and shrinks still; aiming down the sight narrows it and zooms in; a centre crosshair opens with the spread. The gun is held in the camera's own space (evani-render's view model) | W A S D, mouse, left click fire, right click aim, R reload, Q switch, Shift, Space |
| `building` | biped | Floors, walls, ramps and pillars on a 1 m snap grid, put where Explore's orbit camera aims (over the shoulder) with a see-through preview, light where the piece fits and dark where not; it snaps to the edges of placed pieces (a stair from a ramp's top), is held up only through pieces that reach the ground within the support depth and never goes inside a block, a box or the biped; removing a piece takes what it alone held and wakes the boxes on it; the biped walks up and stands on what it built | W A S D, mouse, left click place, right click remove, R turn, 1 2 3 4 pick |
| `melee` | biped | Attacks as data (wind-up, active window, recovery in steps; a hit area ahead, live only in the active window): three light attacks that chain within a combo window and a slower, harder heavy one; a guard that stops hits from the front; a dodge with invincible steps; stamina for all of them that refills when idle; lock-on to the nearest standing box, the biped facing it and the Explore orbit camera framing both, let go out of range. Hits push free boxes away from it (training dummies tip off their stands); a box that runs into it is a hit (a game hands its enemies' hits to `Melee::take_hit`) | W A S D, left click attack, right click heavy, Shift block, Space dodge, Tab lock |
| `crafting` | biped | Grey resource nodes (a tall post for wood, a low block for stone, a small cube for fibre) give items after a gather time, a few uses each; a used-up post tips over as a free box. A bag of slots (one item kind each, up to the stack size; a full bag gathers nothing) drawn as a grey panel, and recipes that take their inputs, wait the craft time and give their outputs, or are refused in plain words. Items, nodes and recipes are its own JSON data (`crates/evani-mechanics/data/crafting.json`); Explore's walk and camera | W A S D, E gather (hold to go on), I bag, C craft, Q and E, < and >, or a tap or click on a recipe: choose |
| `abilities` | biped | Four slots, each an ability from data (`abilities::LOADOUT`): a bolt that flies level toward the aim and pushes the box it hits at the point struck, a blast round the aim point (brought within its reach) that pushes every free box in its radius outwards and a little up, a dash of its distance toward the aim, and a shield: a sphere round the biped as heavy as a wall for a short time, so what runs into it stops against it, what it walks into gives way, and pushes and hits are ignored. Each slot has a cooldown and a mana cost and is refused while it cools, while another cast or a dash is under way, or without the mana; mana refills over time. A cast time comes before each effect, the biped walking on meanwhile at a share of its speed. The Top-down camera (`camera::TopDown`, shared with Top-down movement), the aim under the pointer or the right stick, and each slot's cooldown a grey bar at the top of the picture with the mana under them | W A S D, mouse or arrow keys aim, 1 2 3 4 cast |
| `ballgame` | biped (three: the player, its teammate, the opponent) | A ball of its own that rolls with friction and bounces off the ground, the goals' blocks and the boxes (`Zone::roll`, evani-physics' `Bodies::bounce_sphere`) and pushes a free box it hits; a biped close to a loose ball takes it and dribbles it ahead at its feet; a pass along the ground to the teammate, led to where it runs; a shot toward the goal, harder the longer the button is held, its aim moved along the goal line by the stick (all the way: wide); two goals of grey blocks at the ends of a marked pitch, a ball wholly past a goal line scores and the ball goes back to the centre spot; an AI teammate that runs into space ahead and plays the ball back (a one-two), an AI opponent that goes for the ball, takes it when close, steps round a biped in its way and shoots; E switches to the other biped of the side; a side-on broadcast camera that follows the ball | W A S D, Shift sprint, Space pass, left click (held) shoot, E switch |
| `fallingblocks` | blocks (the falling piece) | An upright well of 1 m cells (10 by 20, both parameters) on a plinth; the seven pieces of four cubes dealt from a seeded bag of all seven (`Pcg32`); a piece falls a cell each fall interval, moves (a cell a press, sliding on once held past the move delay) and turns a quarter clockwise only into empty cells, a blocked turn tried a cell toward the middle and then away (a wall kick); one that can't fall locks after the lock delay (a dropped one too, so it can still be slid under an overhang); a full row's cubes are thrown out of the open face as free boxes that tumble onto the zone, and after the clear time the rows above come down. A piece locking over the top, or one with no room, empties the well (no fail state). A fixed camera in front, a little above, as far back as the whole well needs on the screen's shape. No scoring, levels, preview, hold or versus | A D, W turn, S faster, Space drop |
| `enterexit` | biped and vehicle | Walk up to the car, get in, drive, get out and walk on: on foot Explore's walk, jump and orbit camera, in the car Driving's car (`car.rs`, shared with Driving) and chase camera, one set of inputs that E hands from one to the other. E works within reach of the driver's door (on the car's left); the biped walks to the door by itself, steps in and is hidden; getting out puts it at the first clear spot beside the car (driver's door, passenger side, behind, in front, further out), never inside a block, a box or the car, or keeps it in when there is none. A car left behind coasts on with its speed to a stop and its handbrake holds it there; the biped is kept out of it. The camera swings from the orbit to the chase camera and back over the blend time, never under the ground. Where the biped and the car start, or the biped seated, is the starter's `Layout` | W A S D or left stick (walk, or throttle, brake and steer), Shift, Space (jump, or the handbrake), E or Enter |

Flight's throttle is not on Ctrl: in a browser Ctrl with W closes the tab.

## Picking a starter for a new game

    cargo xtask new-game <your-game-id> --mechanic <starter id> [--look <look>] [--app-dir <folder>]

It makes the game's kit and app from a template (`tools/evani-guide/templates/mechanic/`): the kit calls
`evani_mechanics::build(kit, "kit.<id>", "<starter>")`, so the game starts as the starter and is changed from there
(`build_with` takes the game's own changed copy of a starter). `--mechanic` cannot be combined with `--genre` or `--effects`; a
starter that is not built is refused in plain words, with the starters there are. The game's `evani.toml` says `physics = "none"`:
the rigid boxes are kit code that comes with evani-mechanics (the way evani-combat uses evani-physics), not a module the game lists.

In the Evani.commons tab the same line is on every built starter (the Tree's Mechanics tab: right-click a starter; and in its
column), and agents read it from the tab's `mechanics` read (`new_game`).

## What every starter must do

- Run on the fixed 60 Hz step with the seeded `Pcg32` only: no `rand` crate, no wall-clock time. The same script gives the same
  telemetry every time.
- Placeholder visuals only: neutral grey, primitive shapes. No art, textures or models.
- Register every value worth tuning as a parameter under the kit's prefix, with a range, a unit and a description.
- Give every key-driven action a touch control on the same action (`TouchLayout`), and a pause button.
- Support free roam, depend on no look crate, WebGPU only, no `unwrap` or `expect` outside tests.
- Meet its spec lines in the catalogue, and its **run marks**: its own script moves at least `moved_m` metres, knocks over at
  least `boxes_knocked` boxes, stands on a box when `landed_on_box` is true.

## The automatic run in the 3D viewport

    node tools/mechanics/mech-run.mjs --mechanic <starter id> --out <folder>

It builds the zone app for the web with that one starter, plays the starter's own script in a hidden, muted browser on the graphics
card (its own free port, never the Evani.dev tab's), saves frames and the numbers (`run.json`: `moved_m`, `boxes_knocked`,
`landed_on_box`, both plays and whether they gave the same numbers), plays it twice and holds it to the catalogue's marks. It exits
0 only when the marks are met and both plays agree. The zone app run natively ends with an `evani-load {json}` line carrying the
same telemetry; the web build keeps it on `window.__mechanics`. `kit.mechanics.autoplay` 1 plays the script, 0 leaves the controls
to the player.

## Loading a starter in the Evani.dev tab

    cargo xtask commons load-plan --mechanic <starter id>      # writes evani/commons/out/mechanic.<id>@code.load.json
    cargo xtask commons load <that plan>                       # builds and runs it, and holds the run to the marks

The plan (`evani-commons-load/1`, item kind `mechanic`, style `code`) names the zone app and the starter's one feature.
`commons load` builds the zone app natively with exactly that feature, plays the starter's own script headless and reads the
`evani-load` line. It prints the run beside the marks (`commons load: mechanic:<id>: automatic run: moved … m (mark …), boxes
knocked over … (mark …), checksum …`), then `loaded`, or `NOT loaded:` with what fell short (the starter not compiled in, the script
not played to its end, a mark missed, an error logged); it exits 0 only when every plan loaded. A catalogue starter that is not
built yet gets a plan that says so (`"ok": false`, "in the catalogue but not built yet", with the starters built), and
`commons load` refuses it in the same words without building anything, also when an older plan of it still says ok. In the tab,
**Load in Evani.dev** on a built starter opens it; when the plan is not there yet, the press has a small helper write it on this
computer first (nothing is sent), then opens it.

## From an installed Evani.App (the engine pack)

An install has no engine checkout and may have no Microsoft C++ Build Tools, so the engine pack (0.3.0 and later) carries every built
starter ready to open: `<pack>/starters/<id>/` is the mechanics zone with that one starter, built with the standard Evani loader in its
page (manifest `starters[]`). Opening one serves that folder: nothing is compiled. Making a game from a starter
(`evani new-game <your-game-id> --mechanic <id> --app-dir <folder>`) builds like every game and needs the Build Tools. The automatic run
works from the pack too: `node <pack>/engine/tools/mechanics/mech-run.mjs --mechanic <id> --dist <pack>/starters/<id> --no-build --out <folder>`.
docs/ENGINE_PACK.md 4.12 has the contract.

## The code review (Evani.commons)

A Mechanic column has an author and its own independent reviewer, like any column, but:

- No reference picture is ever made. The column shows the spec lines and the run marks where the picture would be.
- The author posts each round with its commit and the automatic run's numbers; the tab holds the numbers to the marks itself.
- The reviewer reads the code at that commit and posts a score (0 to 5), **findings** (`severity` blocker, major or minor, `file`,
  `line`, `problem`, `fix`) and **checks**: the catalogue's five (`run`, `deterministic`, `params`, `touch`, `rules`), each passed
  or not. The round card shows these instead of a picture pair.
- A failed check, a blocker finding or a failed automatic run caps the score at 2.5, below every goal.
- A round counts (the Tree shows the starter done) only when its reviewer is a trusted model by the tab's own record, the review
  was made against the catalogue's current spec (a hash of the starter's spec lines, run marks and the checks, kept with each
  review: change any of them and a new round is needed), the run passed, every check passed and no blocker stands.
- A mechanic is never packed, sent, shared or approved: it stays in the project.

DECISIONS.md, "Mechanics are code items", says how the trusted-reviewer, certified-prompt and locked-reference rules were adapted.

## Adding a starter

A starter is named in five places; `cargo xtask check` fails, with the fix, when they disagree:

1. Its row in `catalog/mechanics/mechanics.json` (id, name, group, stage, summary, `feature` `evani-mechanics/<id>`, scene,
   placeholder, controls, at least two spec lines, run marks). A row listed before its code says `"status": "awaiting round 1"`;
   the round that writes the code removes that line (never the spec lines or run marks).
2. Its Cargo feature in `crates/evani-mechanics/Cargo.toml`, also listed in `all`.
3. Its module `crates/evani-mechanics/src/<id>.rs`, declared in `lib.rs` behind `#[cfg(feature = "<id>")]`, with its arm in `make`.
4. Its row in `STARTERS` (the built starters, in the catalogue's order).
5. The tab's copy: run `node tools/mechanics/gen-mechdata.mjs`.

A starter that needs a scene of its own adds it to `scenes.rs` and a `zone::Scene` variant, both behind its feature (a feature must
exist in `Cargo.toml` before a `cfg` names it). Two starters that share a scene name both: `any(feature = "a", feature = "b")`.

Then: its script must meet its run marks (`cargo test -p evani-mechanics --features all`), `mech-run.mjs` must exit 0 for it, and
clippy must be clean with the starter alone (`cargo clippy -p evani-mechanics --lib --features <id> -- -D warnings`), with none and
with `all`: an import or a variable used under one feature only fails otherwise.

## The grey boxes

`evani-physics` feature `bodies` is a small deterministic solver for boxes, not a general physics engine. Two things a starter
relies on:

- **Sleep.** A box slower than `Config::sleep_speed` for `Config::sleep_time` falls asleep and is skipped. It is woken by a push
  (`apply_impulse`, which a mover's sphere gives) and by a moving box that touches it: one too fast to fall asleep, judged before
  the step's pull is added. A box that only rests on a sleeper lets it sleep, so a stack comes to rest whichever box dozes off
  first.
- **A pull of the game's own** (water's lift, wind, a thruster) is given as `Body::accel` each step, never by adding to `vel`:
  the step adds it with gravity once and clears it. A box that a pull and a contact hold still then counts as at rest.
- **A mover that bounces** (a ball) asks `Bodies::bounce_sphere` (the zone's `Zone::roll`) instead of `push_sphere`: a free box
  it closes on takes `1 + bounce` times the push that would leave the two at one speed, so the mover's recoil throws it back off at
  `bounce` times the speed it came in at and momentum is kept. With `bounce` 0 it is `push_sphere`, bit for bit. Off the ground, a
  fixed box and the edge the mover bounces by itself (the ball game reflects its velocity along the way it was put out).

## Tests

`cargo test -p evani-mechanics --features all`, `cargo test -p evani-physics --features bodies`, `cargo test -p evani-guide mechanics`
(the catalogue check and `new-game --mechanic`), `cargo test -p evani-xtask commons_load`, `node --test "tools/mechanics/*.test.mjs"`,
`node tools/studio/commons-tab-test/mechanics.mjs` (the tab, against the mock).

Working on one starter: `MECH_ONLY=<id>[,<id>]` runs the crate's shared tests for the named starters only (unset, none is left
out), and `MECH_TRACE=<id>[,<id>] cargo test -p evani-mechanics --features all print_a_run -- --ignored --nocapture` prints a
starter's automatic run every few steps (`MECH_TRACE_EVERY=<steps>`, 5 unless given) with its final numbers. Meeting the marks is
not the run doing what its script says: read the printed run against the script's comment, and give the starter one test of its
run's own story (`tests.rs`: `the_<id>_run_...`).
