// Opt-in recorded narration. The caller owns the gesture, UI and mixer.
// A player owns at most one media element and one timer. See story.md.
function describe({ key, src, captions = [], durationMs = 0 }) {
  if (typeof key !== "string" || !key.trim()) throw new TypeError("Expected a story key");
  if (!Number.isFinite(durationMs) || durationMs < 0) throw new RangeError("Invalid durationMs");
  let end = 0;
  const lines = captions.map(({ startMs, endMs, text }) => {
    if (!Number.isFinite(startMs) || !Number.isFinite(endMs) ||
        startMs < end || startMs >= endMs || typeof text !== "string") {
      throw new RangeError("Expected ordered, non-overlapping captions in milliseconds");
    }
    end = endMs;
    return { startMs, endMs, text };
  });
  return { key, src, lines, duration: Math.max(durationMs, end) };
}

export function createStoryPlayer({
  createAudio = src => src ? new Audio(src) : null,
  onCaption = () => {}, onDuck = () => {}, onState = () => {},
  muted = false, stallMs = 3000,
  now = () => performance.now(), setTimer = setTimeout, clearTimer = clearTimeout,
} = {}) {
  if (!Number.isFinite(stallMs) || stallMs <= 0) throw new RangeError("Invalid stallMs");
  muted = !!muted;
  const completed = new Set();
  let current = null, last = null, state = "idle", unlocked = false, destroyed = false;
  let caption = "", ducked = false, generation = 0;

  let waiting = null, pausedBetweenLines = false;

  const phase = () => current?.phase ?? (destroyed ? "destroyed" : pausedBetweenLines ? "paused" : "idle");

  // Keep only the newest request. Do not open its media until the old voice
  // has been released and the host confirms this line is still relevant.
  function drain() {
    if (current || !waiting || pausedBetweenLines || muted || destroyed) return false;
    const item = waiting;
    let valid = false;
    try { valid = item.isStillCurrent(); } catch { /* A scene may have gone away. */ }
    if (waiting !== item) return false;
    waiting = null;
    return !!valid && !current && !pausedBetweenLines && !muted && begin(item.clip);
  }

  function clearQueue() {
    const hadLine = waiting !== null;
    waiting = null;
    return hadLine;
  }

  // Only publish changes. A host may skip or replace a clip from a hook.
  function publish(key) {
    const run = current, next = phase();
    const audible = next === "playing" && !muted;
    const text = run?.line ?? "";
    if (audible !== ducked) {
      ducked = audible;
      onDuck(audible, key);
    }
    if (current !== run || phase() !== next) return;
    if (caption !== text) {
      caption = text;
      onCaption(text, key);
    }
    if (current === run && state !== next && phase() === next) {
      state = next;
      onState(next, key);
    }
  }

  // Invalidate listeners and promise callbacks before pause() or load() can fire.
  function stop(run, release) {
    ++run.attempt;
    clearTimer(run.timer);
    run.detach?.();
    run.detach = null;
    const audio = run.audio;
    if (!audio) return;
    // A host may have disposed its media already. Never strand the handoff.
    try { audio.muted = true; } catch {}
    try { audio.pause(); } catch {}
    if (!release) return;
    run.audio = null;
    try {
      if (audio.dispose) audio.dispose();
      else {
        audio.removeAttribute?.("src");
        audio.load?.();
      }
    } catch {}
  }

  function finish(reason) {
    if (!current) return false;
    const run = current, { key } = run.clip;
    current = null;
    const id = ++generation;
    if (reason && run.once) completed.add(key);
    stop(run, true);
    publish(key);
    if (reason && id === generation && !destroyed) {
      if (run.done) run.done(reason, key);
      else drain();
    }
    return true;
  }

  function silent(run) {
    stop(run, true);
    if (!run.clip.lines.length || run.time >= run.clip.duration) return finish("unavailable");
    run.phase = "captions";
    run.anchor = now() - run.time;
    tick(run);
  }

  // Track the recording's own cursor. A rejected play(), a pending promise
  // and a decoder that stalls after starting all have a bounded fallback.
  function tick(run) {
    const at = now();
    let delay = Infinity;
    if (run.audio) {
      const ms = run.audio.currentTime * 1000;
      if (Number.isFinite(ms) && ms > run.time) {
        run.time = ms;
        run.progress = at;
        run.phase = "playing";
      }
      const left = stallMs - (at - run.progress);
      if (left <= 0) return silent(run);
      delay = Math.min(100, left);
    } else {
      run.time = at - run.anchor;
      if (run.time >= run.clip.duration) return finish("ended");
      delay = run.clip.duration - run.time;
    }
    const lines = run.clip.lines;
    while (lines[run.index]?.endMs <= run.time) ++run.index;
    const line = lines[run.index];
    run.line = line && line.startMs <= run.time ? line.text : "";
    if (line) delay = Math.min(delay, (run.time < line.startMs ? line.startMs : line.endMs) - run.time);
    const id = run.attempt;
    clearTimer(run.timer);
    run.timer = setTimer(() => {
      if (current === run && run.attempt === id) tick(run);
    }, Math.min(2147483647, Math.max(1, Math.ceil(delay))));
    publish(run.clip.key);
  }

  function startAudio(run) {
    const audio = run.audio, id = ++run.attempt;
    const valid = () => current === run && run.attempt === id;
    const playing = () => {
      if (valid() && run.phase === "starting") {
        run.phase = "playing";
        tick(run);
      }
    };
    const failed = () => { if (valid()) silent(run); };
    const ended = () => { if (valid()) finish("ended"); };
    run.phase = "starting";
    run.progress = now();
    audio.muted = muted;
    audio.addEventListener("playing", playing);
    audio.addEventListener("ended", ended);
    audio.addEventListener("error", failed);
    run.detach = () => {
      audio.removeEventListener("playing", playing);
      audio.removeEventListener("ended", ended);
      audio.removeEventListener("error", failed);
    };
    // Keep play() in the same stack as the host's input handler.
    let ready;
    try { ready = audio.play(); }
    catch { failed(); return; }
    ready?.then(playing, failed);
    if (valid()) tick(run);
  }

  function begin(clip, { once = false, gesture = false } = {}, done, replay = false) {
    if (destroyed) return false;
    if (gesture) unlocked = true;
    if (!replay && once && current?.clip.key === clip.key && (!done || current.done)) return false;
    if (!replay && once && completed.has(clip.key)) {
      done?.("already-played", clip.key);
      return false;
    }
    clearQueue();
    pausedBetweenLines = false;
    if (current) finish();
    if (current || destroyed) return false;
    last = clip;
    const run = current = { clip, once, done, time: 0, index: 0, attempt: 0 };
    if (unlocked && !muted) {
      try { run.audio = createAudio(clip.src, clip.key); }
      catch { /* A missing recording still has its captions. */ }
    }
    if (current !== run) {
      stop(run, true);
      return false;
    }
    const audio = run.audio;
    if (audio?.play && audio.pause && audio.addEventListener && audio.removeEventListener) startAudio(run);
    else silent(run);
    return true;
  }

  return {
    get state() { return phase(); },
    get key() { return current?.clip.key; },
    get muted() { return muted; },
    unlock() {
      if (destroyed) return false;
      unlocked = true;
      return true;
    },
    play(clip, options) { return begin(describe(clip), options); },
    queue(clip, isStillCurrent = () => true) {
      if (destroyed || muted || current?.done) return false;
      if (typeof isStillCurrent !== "function") throw new TypeError("Expected a validity check");
      waiting = { clip: describe(clip), isStillCurrent };
      return !!current || pausedBetweenLines || drain();
    },
    clearQueue,
    intro(clip, onDone = () => {}, { gesture = false } = {}) {
      if (typeof onDone !== "function") throw new TypeError("Expected an intro handoff");
      return begin(describe(clip), { once: true, gesture }, onDone);
    },
    replay({ gesture = false } = {}) {
      return !!last && begin(last, { once: current?.once, gesture }, current?.done, true);
    },
    pause() {
      const run = current;
      if (destroyed || phase() === "paused") return false;
      if (!run) {
        pausedBetweenLines = true;
        publish();
        return true;
      }
      if (!run.audio) run.time = now() - run.anchor;
      run.phase = "paused";
      stop(run, false);
      publish(run.clip.key);
      return true;
    },
    resume() {
      const run = current;
      if (pausedBetweenLines) {
        pausedBetweenLines = false;
        if (!drain()) publish();
        return true;
      }
      if (run?.phase !== "paused") return false;
      if (run.audio) startAudio(run);
      else silent(run);
      return true;
    },
    setMuted(value) {
      if (destroyed || muted === !!value) return false;
      muted = !!value;
      if (muted) clearQueue();
      if (current?.audio && current.phase !== "paused") current.audio.muted = muted;
      if (current) publish(current.clip.key);
      return true;
    },
    skip() { return finish("skipped"); },
    cancel() {
      const changed = clearQueue() || pausedBetweenLines;
      pausedBetweenLines = false;
      if (current) return finish();
      if (changed) publish();
      return changed;
    },
    destroy() {
      if (destroyed) return false;
      destroyed = true;
      pausedBetweenLines = false;
      last = null;
      clearQueue();
      completed.clear();
      if (!finish()) publish();
      return true;
    },
  };
}
