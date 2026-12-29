// No audio context, devices or storage are opened here. The host supplies the graph.
const base = Object.freeze({
  master: 1, music: 1, sfx: 1, voice: 1, muted: false, voiceEnabled: false,
});

function unit(value) {
  return Number.isFinite(value) && value >= 0 && value <= 1;
}

/** Read only known data fields. Preserve zero, explicit false and the last valid setting. */
export function readSoundSettings(value, defaults) {
  const result = { ...base };
  for (const record of [defaults, value]) {
    if (!record || typeof record !== "object" || Array.isArray(record)) continue;
    for (const field of Object.keys(base)) {
      const entry = Object.getOwnPropertyDescriptor(record, field)?.value;
      if (typeof base[field] === "boolean" ? typeof entry === "boolean" : unit(entry)) {
        result[field] = entry;
      }
    }
  }
  return result;
}

// Only this envelope writes the parameter. Older Web Audio hosts cannot hold
// automation at a time, so remember the linear segment and interpolate it.
function envelope(param, initial, now) {
  let from = initial, target = initial, start = now, end = now;
  param.setValueAtTime(initial, now);
  return (value, at, seconds) => {
    if (target === value) return;
    const fraction = at >= end ? 1 : Math.max(0, (at - start) / (end - start));
    const current = from + (target - from) * fraction;
    if (typeof param.cancelAndHoldAtTime === "function") {
      param.cancelAndHoldAtTime(at);
    } else {
      param.cancelScheduledValues(at);
    }
    // Even after a long quiet interval, each new ramp starts now.
    param.setValueAtTime(current, at);
    from = current;
    target = value;
    start = at;
    end = at + seconds;
    param.linearRampToValueAtTime(target, end);
  };
}

/** Create music, effects and narration inputs on a host-owned audio context. */
export function createMixer({
  context, destination = context?.destination, settings,
  fadeSeconds = 0.02, attackSeconds = 0.05, releaseSeconds = 0.22,
  duckMusic = 0.38, duckSfx = 0.72, onVoiceState,
} = {}) {
  if (typeof context?.createGain !== "function" || !destination ||
      !Number.isFinite(context.currentTime) || context.currentTime < 0) {
    throw new TypeError("Provide an audio context and destination");
  }
  if (onVoiceState !== undefined && typeof onVoiceState !== "function") {
    throw new TypeError("onVoiceState must be a function");
  }
  if (!unit(duckMusic) || !unit(duckSfx)) {
    throw new RangeError("Duck gains must be between zero and one");
  }
  for (const duration of [fadeSeconds, attackSeconds, releaseSeconds]) {
    if (!Number.isFinite(duration) || duration <= 0) {
      throw new RangeError("Fade durations must be positive seconds");
    }
  }

  let levels = readSoundSettings(settings);
  let paused = false, destroyed = false;
  const speakers = new Set();
  const anonymous = Symbol();
  let story = null;

  const output = () => levels.muted || paused ? 0 : levels.master;
  const voiceGain = () => levels.voiceEnabled ? levels.voice : 0;
  const voiceMuted = () => destroyed || levels.muted || !levels.master || !voiceGain();
  function voiceState() {
    const muted = voiceMuted();
    return { muted, paused, volume: muted ? 0 : levels.master * levels.voice };
  }

  // Establish the saved levels before connecting anything to the destination.
  // Independent duck gains keep a slider or a musical fade intact during a line.
  const nodes = [];
  function channel(value) {
    const node = context.createGain();
    nodes.push(node);
    return { node, set: envelope(node.gain, value, context.currentTime) };
  }
  const master = channel(output());
  const music = channel(levels.music), sfx = channel(levels.sfx), voice = channel(voiceGain());
  const musicDuck = channel(1), sfxDuck = channel(1);
  try {
    music.node.connect(musicDuck.node);
    sfx.node.connect(sfxDuck.node);
    musicDuck.node.connect(master.node);
    sfxDuck.node.connect(master.node);
    voice.node.connect(master.node);
    master.node.connect(destination);
  } catch (error) {
    for (const node of nodes) node.disconnect();
    throw error;
  }

  const ducked = () => story !== null || speakers.size > 0;
  function updateDucking() {
    const active = ducked(), at = context.currentTime;
    const fade = active ? attackSeconds : releaseSeconds;
    musicDuck.set(active ? duckMusic : 1, at, fade);
    sfxDuck.set(active ? duckSfx : 1, at, fade);
  }

  function clearVoices() {
    if (!ducked()) return false;
    speakers.clear();
    story = null;
    updateDucking();
    return true;
  }

  // Keep one release function per actual start, including repeated readings
  // of the same line. A late end or error cannot release a newer voice.
  function beginVoice() {
    if (voiceMuted() || paused) return () => false;
    const token = Symbol();
    speakers.add(token);
    updateDucking();
    return () => {
      if (!speakers.delete(token)) return false;
      updateDucking();
      return true;
    };
  }

  // Direct onDuck hook for a single serial story player.
  function setStoryDucking(active, key = anonymous) {
    if (destroyed || typeof active !== "boolean") return false;
    if (key !== anonymous && (typeof key !== "string" || !key.trim())) return false;
    if (active ? paused || voiceMuted() || story === key : story !== key) return false;
    story = active ? key : null;
    updateDucking();
    return true;
  }

  function setSettings(patch) {
    if (destroyed) return false;
    const next = readSoundSettings(patch, levels);
    if (Object.keys(base).every(k => next[k] === levels[k])) return false;
    const before = voiceState();
    levels = next;
    const at = context.currentTime;
    master.set(output(), at, fadeSeconds);
    music.set(levels.music, at, fadeSeconds);
    sfx.set(levels.sfx, at, fadeSeconds);
    voice.set(voiceGain(), at, fadeSeconds);
    if (voiceMuted()) clearVoices();
    const after = voiceState();
    if (before.muted !== after.muted || before.volume !== after.volume) onVoiceState?.(after);
    return true;
  }

  function setPaused(value) {
    if (destroyed || paused === value) return false;
    paused = value;
    master.set(output(), context.currentTime, fadeSeconds);
    onVoiceState?.(voiceState());
    return true;
  }

  function destroy() {
    if (destroyed) return false;
    destroyed = true;
    speakers.clear();
    story = null;
    for (const node of nodes) node.disconnect();
    onVoiceState?.(voiceState());
    return true;
  }

  return {
    music: music.node, sfx: sfx.node, voice: voice.node,
    get settings() { return { ...levels }; },
    get paused() { return paused; },
    get muted() { return levels.muted; },
    get ducked() { return ducked(); },
    get voiceState() { return voiceState(); },
    setSettings, setMuted: muted => setSettings({ muted }),
    setVoiceEnabled: voiceEnabled => setSettings({ voiceEnabled }),
    pause: () => setPaused(true), resume: () => setPaused(false),
    beginVoice, clearVoices, setStoryDucking, destroy,
  };
}
