# Recorded stories in browser games

Import [story.mjs](./story.mjs) only in games that use recorded narration. Importing the module allocates no media, installs no listeners and starts no timers. It has no dependencies. It never uses system speech, browser storage or a shared audio context.

Create one player for a session. Share it across menus and chapters so only one voice can play. The host supplies recordings, captions and accessibility choices. It also owns input, any existing narration system, the music bus and transitions into play. Disable any other reader for the same lines.

```js
import { createStoryPlayer } from "./story.mjs";

const story = createStoryPlayer({
  createAudio: (_, key) => recordings[key] ? new Audio(recordings[key]) : null,
  onCaption: text => { subtitle.textContent = text; },
  onDuck: active => mixer.setStoryDucking(active),
  muted: soundOff,
});

const opening = {
  key: "opening",
  captions: [
    { startMs: 0, endMs: 1400, text: "Morning." },
    { startMs: 1550, endMs: 3000, text: "Ready?" },
  ],
};

// Call directly from the host's first deliberate start action.
function start() {
  story.intro(opening, enterGame, { gesture: true });
}
```

## Ownership and input

- Pass `src` on the clip to use a private HTML audio element. Alternatively supply a synchronous `createAudio(src, key)` that returns a fresh, stopped element or `null`. The player needs `play()`, `pause()`, `muted`, `currentTime` in seconds and event listeners for `playing`, `ended` and `error`. It pauses the element and calls an optional `dispose()` on release. Otherwise it removes the source and calls `load()`. Own any object URLs in the adapter.
- Use `{ gesture: true }` on a deliberate key, pointer, touch or controller action, or call `story.unlock()` from an earlier action. This permits attempts for this player. The browser can still decline playback, particularly on a polled gamepad. Unlocking does not start silent media or interrupt captions already on screen.
- Use a stable nonempty string `key`. Each optional caption has a nonnegative inclusive `startMs`, an exclusive `endMs` and string `text`. Keep cues ordered without overlap. Set `durationMs` to extend the silent timeline beyond the last caption. The actual recording follows its media clock. Time spent paused never advances the silent timeline.
- With no permission, sound off at start, or missing media, captions run alone. A rejected start, media error or stalled clock also falls back to captions at the last media position. `stallMs` defaults to 3000. Without captions the player hands off immediately on failure. It never requires a second input to escape.

## Chapter lines

Use `story.queue(clip, () => visibleLine === clip.key)` when the chapter shows a new line. The predicate is optional. The current sentence finishes first. A single waiting slot keeps the newest clip, and the player checks the predicate immediately before starting it. A false result or a missing scene discards the line. Queueing never interrupts an intro or delays its handoff.

Use `story.clearQueue()` to drop only the waiting line. Pausing between lines defers the newest request until resume. Muting clears waiting text and rejects new queue requests. Explicit play, intro and replay replace the current story and discard its waitlist.

## Playback

| Method | Behaviour |
| --- | --- |
| `play(clip, { once, gesture })` | Replaces the current story. Both flags default to false. |
| `intro(clip, onDone, { gesture })` | Plays once per key in this player. Calls `onDone(reason, key)` after cleanup. Reasons are `ended`, `skipped`, `unavailable` and `already-played`. Handoff can be synchronous. A repeated request during the same intro leaves its first callback in charge. |
| `replay({ gesture })` | Restarts the last clip. While an intro is active it keeps its single handoff. Later replay only tells the story. |
| `pause()` and `resume()` | Freeze and continue the current recording or caption timeline. The host forwards visibility and game pause changes. |
| `setMuted(value)` | Silences a running recording while captions continue. Unmuting a caption-only presentation keeps it silent until replay or the next clip. |
| `skip()` | Ends the clip and completes a pending handoff. |
| `cancel()` | Clears the waiting line and stops the clip without consuming its once flag or calling the handoff. Use this when leaving a scene. |
| `destroy()` | Releases the session, cancels callbacks and rejects further play. |

Methods return a boolean indicating whether the operation was accepted. An already completed intro returns false **and** invokes its handoff. Use the callback as the single route into play. Manual replay, replacement and late media events cannot repeat that callback.

Read `state`, `key` and `muted` on the player. Optional hooks receive `onState(state, key)`, `onCaption(text, key)` with an empty string to clear, and `onDuck(active, key)` on changes. States are `idle`, `starting`, `playing`, `captions`, `paused` and `destroyed`. Apply ducking as a separate multiplier on the host's current music gain. The hook releases it on mute, pause, failure and exit.

Run `node --test tools/browser-audio/story.test.mjs` from the engine root. Tests use injected `now`, `setTimer`, `clearTimer` and fake media. No device, recording or browser is needed.
