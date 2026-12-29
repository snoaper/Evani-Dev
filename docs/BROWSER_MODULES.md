# Optional browser modules

A host that already owns its rendering or game loop can select individual Evani components. No module is required. An empty selection writes only a build manifest. Choosing a single JavaScript helper brings in no Rust, WebAssembly, worker, graphics device, media or media service. The moving-body sweep includes its small contact helper. The manifest separates your requests from required dependencies. A game that needs physics or rendering can keep using its normal Evani kit alongside these modules.

## Select at build time

Use a Git checkout and Node 22 or newer. For the clock or character movement, also install the Rust target described in [Browser clock](BROWSER_CLOCK.md). Pick one clock for your game. A host with a fixed-step loop can use any of the movement profiles without adding another clock.

```sh
node tools/browser-modules/build.mjs --list
node tools/browser-modules/build.mjs --modules controls,route,story --motion husky --types --revision "$(git rev-parse HEAD)" --out target/my-game/modules
```

Bundle the selected files with your game. The command emits `controls.mjs`, `route.mjs`, `story.mjs`, `motion.mjs`, the matching motion declaration, and `evani-modules.json`. The manifest records the full commit, selection, byte count and SHA-256 of each emitted file. Omit `--revision` during local development. A release pin rejects changed inputs or the wrong checkout.

Remove a name and repeat the command to remove that component. Running with only `--out target/my-game/modules` restores the empty selection. Keep this directory dedicated to generated files. The writer rejects edited files, unrelated contents and symlinks. It stages a complete replacement in the same filesystem and restores the previous selection if the final rename fails.

## Pick each capability independently

| Name | Responsibility | Reference |
| --- | --- | --- |
| `clock` | Run fixed simulation ticks with a bounded catch-up and interpolation fraction | [Fixed step](BROWSER_CLOCK.md) |
| `controls` | Read controller axes, directions, fresh presses and releases without starting haptics | [Controls](../tools/browser-input/controls.md) |
| `haptics-reset` | Request a motor reset at a boundary or when a device connects, with no vibration start path | [Reset controller vibration](../tools/browser-input/haptics-reset.md) |
| `menu` | Navigate menus by direction and repeat at a bounded pace with the controller labels supplied by the host | [Menu input](../tools/browser-input/menu.md) |
| `replay` | Record and replay logical inputs at fixed ticks | [Replay](../tools/browser-input/replay.md) |
| `lifecycle` | Protect transitions from stale asynchronous loads, handle pause and release scene resources | [Lifecycle](../tools/browser-gameplay/lifecycle.md) |
| `route` | Sample banked trails and curved forks, including horizontal or surface distance | [Routes](../tools/browser-gameplay/route.md) |
| `ride-transfer` | Jump between two moving supports using live contact points, a buffer and a retry point | [Moving supports](../tools/browser-gameplay/ride-transfer.md) |
| `contacts` | Check capsule clearance, sweep a movement and sample orbits | [Contacts](../tools/browser-gameplay/contacts.md) |
| `body-clearance` | Sweep two segments with moving endpoints and changing radii using the contacts helper | [Moving bodies](../tools/browser-gameplay/body-clearance.md) |
| `tether` | Find grip positions, constrain a rope and retain the velocity of a moving pivot on release | [Tethers](../tools/browser-gameplay/tether.md) |
| `group` | Separate moving neighbours with host-controlled radii and pair priorities | [Groups](../tools/browser-gameplay/group.md) |
| `guidance` | Wait for a deliberate action and adapt help after a miss | [Guidance](../tools/browser-gameplay/guidance.md) |
| `progress` | Preserve best results and keep a pickup bank through retries | [Progress](../tools/browser-gameplay/progress.md) |
| `framing` | Fit multiple subjects to the camera or calculate lens and waterline geometry | [Framing](../tools/browser-camera/framing.md) |
| `batches` | Group instance matrices without owning a renderer | [Batches](../tools/browser-scene/batches.md) |
| `mixer` | Connect music, effects and narration to a host audio graph with smooth level changes | [Mixer](../tools/browser-audio/mixer.md) |
| `effects` | Share decoded samples across one-shots and independent loop channels | [Sampled effects](../tools/browser-audio/effects.md) |
| `story` | Queue recorded speech, follow timed captions and hand off a skippable introduction | [Story player](../tools/browser-audio/story.md) |

Movement is a separate selection. `--motion penguin` supplies ground acceleration and gait selection. `--motion husky` supplies lateral steering and downhill travel. The other profiles are `trail`, `hedgehog`, `scurry`, `lane`, `hop` and `crawl`. Only requested profiles and their shared helpers are compiled. Rust kits may opt into the `motion` Cargo feature directly. See [character motion](MOTION.md) for units, examples and the fields each profile updates.

## Integrate in a packer

```js
import { buildModules } from "./tools/browser-modules/build.mjs";
const { files, manifest } = buildModules({
  modules: ["controls", "mixer", "story"],
  motion: ["penguin"],
  revision: process.env.EVANI_REVISION,
  types: true,
});
for (const [file, source] of files) await packer.add(file, source);
await packer.record(manifest);
```

The builder runs in Node. The emitted runtimes are browser ES modules. Use the full reviewed commit for a release and preserve each emitted licence notice. The host handles settings, motion tuning, asset selection, story text, chapter pacing and rendering. No audio or artwork ships here. A story player can pass `onDuck: mixer.setStoryDucking` to a selected mixer or provide its own gain callback. No voice service or device listener is started at import.

## Verify a selection

```sh
node --test --test-concurrency=1 tools/browser-modules/test.mjs tools/browser-*/*.test.mjs
node --test --test-concurrency=1 tools/browser-clock/test.mjs tools/browser-motion/test.mjs
```

The selection tests import each standalone file from an otherwise empty directory, check the inventory, exercise output replacement and verify the exports for a single profile. Test the pinned game build separately using input, camera and audio events that exercise the chosen modules.
