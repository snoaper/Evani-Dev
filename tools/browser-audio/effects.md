# Play sampled browser effects

[effects.mjs](./effects.mjs) plays short effects and layered loops through the game’s audio graph. Importing the module opens nothing. After the game unlocks its audio context, create one player for the bank and route it to the effects input of the [mixer](./mixer.md) or another host node.

## Racing game

Pass your own sample data. A short effect alternates between its takes. A loop starts its layers together. This example gives two cars independent engines from the same two samples. The second layer grows louder as the engine speeds up.

```js
import { createEffects } from "./effects.mjs";

const effects = createEffects({
  context,
  destination: mixer.sfx,
  bank: { impact: [hitA, hitB], motor: [low, high] },
  loops: { motor: ({ rate }, i) => i === 0 ? 1 : Math.min(1, rate / 2) },
  muted: mixer.muted || mixer.paused,
  onError(error, key) { reportMissingSample(key, error); },
});

const player = effects.loop("motor");
const rival = effects.loop("motor", "rival");
const loaded = await effects.ready;

function raceFrame(speed, offset) {
  player.set({ gain: 0.42, rate: 0.7 + speed, tone: 6500 });
  rival.set({ gain: 0.25, pan: offset, rate: 0.9 });
}

function leaveRace() {
  rival.stop(0.2);
  player.stop(0.4);
}
```

## Puzzle game

A second game can share a clip between keys, omit the loop policy for short effects, or use `true` for a loop with equal layer weights.

```js
const sounds = createEffects({
  context,
  destination: mixer.sfx,
  bank: { place: [soft, hard], undo: [soft], timer: [tick] },
  loops: { timer: true },
  maxVoices: 4,
});
await sounds.ready;
const timer = sounds.loop("timer");
timer.set({ gain: 0.14 });
sounds.play("place", { pan: -0.6 });
timer.stop();
```

## Contract

- Supply a context with buffer sources, low-pass filters, stereo panners and gain nodes. Supply the destination explicitly. The host owns unlock, pause, settings, ducking and output limiting.
- Each bank entry holds a nonempty array of base64 strings, ArrayBuffers or byte views. Pass raw base64 without a URL prefix. The player decodes each distinct string or buffer object once per player. Input storage stays intact. Reuse the same object to share binary data.
- `ready` resolves to the successfully decoded keys in bank order. A bad take disables only its entry and reports `onError(error, key)` if supplied. A failed entry will not start a partial loop. The host chooses the fallback.
- `play(key, options)` returns true for an immediate start. During decoding it retains up to `maxVoices` recent requests and returns false. A waiting request expires after 180 ms on the context clock. When a fallback depends on the return value, wait for `ready` first.
- `loop(key, channel = "main")` accepts a declared loop key and a nonblank channel. Repeated calls for the pair return the same handle. Use a small stable set of channel keys. `set(options)` keeps unspecified values and remembers the latest controls during decoding. A positive gain starts the loop. Zero releases it. A layer callback receives the controls and zero-based layer index and returns a gain multiplier from 0 to 2.
- Gain ranges from 0 to 1.4, playback `rate` from 0.35 to 2.8, stereo `pan` from −1 to 1, and low-pass `tone` from 90 Hz to 48% of the sample rate. Short effects default to gain 0.8 and tone 18000 Hz. Loops start silent with tone 3700 Hz. Both start at rate 1 and centre pan.
- Loop controls approach new values smoothly. `handle.stop(seconds)` fades just that channel over 0.12 seconds by default, clamped to 0.02–2 seconds. A fresh positive gain can restart the channel while its previous layers fade.
- Up to `maxVoices` short effects play at once, 12 by default. One additional source can release the oldest over 23 ms. Further requests at capacity are dropped. `maxLayers` separately caps loop sources including releases, 16 by default. If a whole loop cannot fit, `set` returns false. Retry on a later frame.
- Call `stop()` at scene changes. Pair `setMuted(true)` with host mute or pause, including before suspending the context. Both discard pending taps, reset loops and fade active sources. `setMuted(false)` allows fresh requests. Nothing restarts automatically. The mixer retains all volume and ducking policy.
- `destroy()` stops and disconnects owned nodes immediately. Late decodes and old handles cannot start playback. The host context and destination stay connected.

Run `node --test tools/browser-audio/effects.test.mjs` from the engine root. Tests use synthetic bytes and an injected graph with no audio device.
