# Mix browser game audio

Import [mixer.mjs](./mixer.mjs) when a game needs independent music, effects and narration controls. Nothing runs until the host calls `createMixer`. Supply the existing audio context after the game’s audio unlock. The mixer creates six gain nodes. It never creates or resumes a context, reads a device, opens storage, schedules a timer or plays a sound.

```js
import { createMixer, readSoundSettings } from "./mixer.mjs";

const mixer = createMixer({
  context,
  destination: limiter, // Omit for context.destination.
  settings: readSoundSettings(save.audio, {
    muted: save.muted,
    voiceEnabled: save.read,
  }),
});

score.connect(mixer.music);
echoReturn.connect(mixer.music);
effects.connect(mixer.sfx);
recordedVoice.connect(mixer.voice);

function changeSound(patch) {
  if (mixer.setSettings(patch)) save.audio = mixer.settings;
}
```

Disconnect previous direct routes to the speakers. Include music delay and reverb returns on the music bus, and route panned warnings, ambience and looping effects through the effects bus. Keep the game’s own level changes and fades upstream of the mixer. A separate ducking gain on each backing bus preserves those changes. The mixer owns its input gains. Retain any output limiter and check loud passages in the host mix.

## Preferences and transport

- `master`, `music`, `sfx` and `voice` are linear gains from 0 to 1. Defaults are 1. Convert a percentage slider with `value / 100`. `muted` and `voiceEnabled` are independent booleans, both false by default. Reading requires an explicit opt-in.
- `readSoundSettings(value, defaults)` reads a parsed record into a fresh object. Only own, valid data fields override the defaults. Zero and false survive. Invalid patches preserve existing levels. Map legacy names explicitly. For example a boolean speaker preference belongs in `voiceEnabled`, while `voice` is a numeric volume.
- `setSettings(patch)`, `setMuted(boolean)` and `setVoiceEnabled(boolean)` report whether anything changed. Save `mixer.settings` as an audio subrecord. The detached snapshot excludes temporary pauses and ducking.
- `pause()` and `resume()` fade the master without changing the saved mute or any volume. Read `paused` and `muted` separately. The host controls source transport, music scheduling and playback position. Leave the audio clock running during the fade. To release the graph, fade out, stop sources and call `destroy()`. Destruction disconnects owned nodes immediately and leaves the destination and context alone.

Settings and transport use `fadeSeconds` (0.02 by default). Speech uses `attackSeconds` (0.05) and `releaseSeconds` (0.22). Durations must be positive. Ramps use the context clock and start at the current interpolated gain, including during a reversal. Mute reaches zero at the end of the ramp.

## Recorded narration

The [story player](./story.md) reports when a clip actually starts or stops. Pass its hook directly to the mixer and feed a fresh recording through the voice bus. The host supplies `openRecording`, which returns a fresh, stopped media element or null.

```js
const story = createStoryPlayer({
  muted: mixer.voiceState.muted,
  onDuck: mixer.setStoryDucking,
  createAudio(src, key) {
    const media = openRecording(src, key);
    if (!media) return null;
    const source = context.createMediaElementSource(media);
    source.connect(mixer.voice);
    const release = media.dispose?.bind(media);
    media.dispose = () => {
      source.disconnect();
      if (release) release();
      else {
        media.removeAttribute("src");
        media.load();
      }
    };
    return media;
  },
});
```

After a preference change call `story.setMuted(mixer.voiceState.muted)`. Pair `story.pause()` with `mixer.pause()` and resume the mixer before the player. Cancel the old story at a chapter boundary. The keyed `setStoryDucking(active, key)` adapter is for one serial player that discards stale events. A release for an older key cannot clear a newer key. The story player also guards replays of the same key.

## Live or overlapping voices

For each actual voice start call `const end = mixer.beginVoice()`. Use that specific `end` on completion, error or cancellation. Every start owns a unique release function, even when a sentence repeats. Late and repeated completions are harmless. Only the last release restores the backing tracks. `clearVoices()` drops all claims during a restart. Muting, disabling narration or taking master or voice gain to zero also invalidates old claims. A paused mixer retains outstanding claims and ignores new starts.

`duckMusic` and `duckSfx` multiply their respective buses by 0.38 and 0.72 by default. Use 1 to preserve a bus at full level, for example when an effect conveys a timing cue. Read `ducked` to see whether a voice currently holds the mix down.

System speech runs outside the audio graph. Read `mixer.voiceState` initially and supply `onVoiceState({ muted, paused, volume })` to receive changes. The host must cancel its own active and pending speech on effective mute, pause or resume only its own session, and set each new utterance’s volume from the supplied master × voice gain. A paused state preserves the intended volume. Never request speech while muted or paused. Keep captions independent.

Run `node --test tools/browser-audio/mixer.test.mjs` from the engine root. The tests use an injected graph, automation timeline and mock media, without opening a sound device.
