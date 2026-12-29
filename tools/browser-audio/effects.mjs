// The host owns the context, destination, samples and mix.
function bound(value, fallback, low, high) {
  return Math.max(low, Math.min(high, Number.isFinite(value) ? value : fallback));
}

function bytes(data) {
  // decodeAudioData may detach its argument. Never give it the caller's storage.
  if (typeof data === "string") return Uint8Array.from(atob(data), c => c.charCodeAt(0)).buffer;
  if (data instanceof ArrayBuffer) return data.slice(0);
  if (ArrayBuffer.isView(data)) {
    return new Uint8Array(data.buffer, data.byteOffset, data.byteLength).slice().buffer;
  }
  throw new TypeError("Provide base64, an ArrayBuffer or a byte view");
}

function entries(record, label) {
  if (!record || typeof record !== "object" || Array.isArray(record)) {
    throw new TypeError("Provide a " + label + " record");
  }
  return new Map(Object.entries(record));
}

/** Decode a host bank once, alternate short takes and control layered loops. */
export function createEffects({
  context, destination, bank, loops = {}, muted = false,
  maxVoices = 12, maxLayers = 16, onError,
} = {}) {
  const methods = ["decodeAudioData", "createBufferSource", "createGain",
    "createStereoPanner", "createBiquadFilter"];
  if (!destination || methods.some(m => typeof context?.[m] !== "function") ||
      !Number.isFinite(context.currentTime) || context.currentTime < 0 ||
      !Number.isFinite(context.sampleRate) || context.sampleRate < 1000) {
    throw new TypeError("Provide an audio context and effects destination");
  }
  if (typeof muted !== "boolean" || (onError !== undefined && typeof onError !== "function")) {
    throw new TypeError("Expected a boolean mute and an optional error callback");
  }
  for (const limit of [maxVoices, maxLayers]) {
    if (!Number.isSafeInteger(limit) || limit < 1) throw new RangeError("Use positive voice limits");
  }
  const samples = entries(bank, "sample"), weights = entries(loops, "loop");
  for (const [name, weight] of weights) {
    if (!samples.has(name) || (weight !== true && typeof weight !== "function")) {
      throw new TypeError("Each loop needs a sample entry and true or a weight function");
    }
  }

  const buffers = new Map(), decoding = new Map(), next = new Map(), channels = new Map();
  const shots = new Set(), layers = new Set();
  let pending = [], destroyed = false;
  const inactive = () => destroyed || muted || context.state === "closed";
  const defaults = { gain: 0.8, rate: 1, pan: 0, tone: 18000 };

  function settings(p, last) {
    return {
      gain: bound(p?.gain, last.gain, 0, 1.4),
      rate: bound(p?.rate, last.rate, 0.35, 2.8),
      pan: bound(p?.pan, last.pan, -1, 1),
      tone: bound(p?.tone, last.tone, 90, context.sampleRate * 0.48),
    };
  }

  function start(buffer, looping, controls, time) {
    const nodes = [], live = looping ? layers : shots;
    const own = node => { nodes.push(node); return node; };
    const voice = { ending: false, fade, finish };
    let source, gain;
    function finish() {
      if (source) source.onended = null;
      live.delete(voice);
      for (const node of nodes.splice(0)) node.disconnect();
    }
    function fade(seconds) {
      if (voice.ending) return;
      voice.ending = true;
      const at = context.currentTime;
      // All previous targets started at or before 'at'. A new target continues
      // from the current envelope, including during an unfinished fade-in.
      gain.gain.setTargetAtTime(0, at, seconds / 7);
      source.stop(at + seconds);
    }
    try {
      source = own(context.createBufferSource());
      const tone = own(context.createBiquadFilter()), pan = own(context.createStereoPanner());
      gain = own(context.createGain());
      source.buffer = buffer;
      source.loop = looping;
      tone.type = "lowpass";
      tone.Q.value = 0.55;
      tone.frequency.value = controls.tone;
      source.playbackRate.value = controls.rate;
      pan.pan.value = controls.pan;
      gain.gain.value = looping ? 0 : controls.gain;
      source.connect(tone);
      tone.connect(pan);
      pan.connect(gain);
      gain.connect(destination);
      source.onended = finish;
      voice.source = source;
      voice.update = (p, level, at) => {
        source.playbackRate.setTargetAtTime(p.rate, at, 0.07);
        pan.pan.setTargetAtTime(p.pan, at, 0.04);
        tone.frequency.setTargetAtTime(p.tone, at, 0.05);
        gain.gain.setTargetAtTime(level, at, 0.045);
      };
      live.add(voice);
      source.start(time);
      return voice;
    } catch (error) {
      finish();
      throw error;
    }
  }

  function loop(name, channel = "main") {
    if (!weights.has(name)) throw new RangeError("Unknown loop");
    if (typeof channel !== "string" || !channel.trim()) throw new TypeError("Provide a channel key");
    if (destroyed) return { set: () => false, stop() {} };
    if (!channels.has(name)) channels.set(name, new Map());
    const group = channels.get(name);
    if (group.has(channel)) return group.get(channel);
    const weight = weights.get(name);
    let current = { ...defaults, gain: 0, tone: 3700 }, playing = [];

    function stop(seconds = 0.12) {
      current.gain = 0;
      if (!destroyed) for (const v of playing) v.fade(bound(seconds, 0.12, 0.02, 2));
      playing = [];
    }
    function set(p) {
      if (inactive()) return false;
      current = settings(p, current);
      const takes = buffers.get(name);
      if (!takes) return false;
      if (!current.gain) { stop(); return true; }
      if (!playing.length && layers.size + takes.length > maxLayers) return false;
      try {
        const at = context.currentTime;
        if (!playing.length) {
          for (const take of takes) playing.push(start(take, true, current, at));
        }
        for (const [index, v] of playing.entries()) {
          const scale = weight === true ? 1 : bound(weight(current, index), 0, 0, 2);
          v.update(current, current.gain * scale, at);
        }
        return true;
      } catch (error) {
        stop();
        onError?.(error, name);
        return false;
      }
    }
    const handle = { set, stop };
    group.set(channel, handle);
    return handle;
  }

  function play(name, options) {
    if (inactive() || weights.has(name)) return false;
    const takes = buffers.get(name);
    const controls = settings(options, defaults);
    if (!controls.gain) return false;
    if (!takes) {
      if (samples.has(name)) {
        if (pending.length === maxVoices) pending.shift();
        pending.push({ name, controls, time: context.currentTime });
      }
      return false;
    }
    // Reserve just one extra source for a stolen voice's short release.
    // A burst within that release cannot grow the graph without bound.
    if (shots.size > maxVoices) return false;
    if (shots.size === maxVoices) {
      const oldest = shots.values().next().value;
      if (!oldest.ending) oldest.fade(0.023);
    }
    const index = next.get(name) ?? 0;
    try {
      start(takes[index], false, controls, context.currentTime);
      next.set(name, (index + 1) % takes.length);
      return true;
    } catch (error) {
      onError?.(error, name);
      return false;
    }
  }

  function stop() {
    pending = [];
    for (const group of channels.values()) for (const handle of group.values()) handle.stop(0.06);
    for (const voice of shots) voice.fade(0.045);
  }
  function setMuted(value) {
    if (destroyed || typeof value !== "boolean" || muted === value) return false;
    muted = value;
    if (muted) stop();
    return true;
  }
  function destroy() {
    if (destroyed) return false;
    destroyed = true;
    for (const group of channels.values()) for (const handle of group.values()) handle.stop();
    pending = [];
    for (const voice of [...shots, ...layers]) {
      voice.source.stop(context.currentTime);
      voice.finish();
    }
    for (const map of [buffers, decoding, samples, next, channels]) map.clear();
    return true;
  }

  function decode(data) {
    if (!decoding.has(data)) {
      decoding.set(data, Promise.resolve().then(() => {
        if (!destroyed) return context.decodeAudioData(bytes(data));
      }));
    }
    return decoding.get(data);
  }
  const names = [...samples.keys()];
  const ready = Promise.all(names.map(async name => {
    const takes = samples.get(name);
    try {
      if (!name.trim() || !Array.isArray(takes) || !takes.length) {
        throw new TypeError("Each sample needs a name and at least one take");
      }
      const decoded = await Promise.all(Array.from(takes, decode));
      if (destroyed) return;
      buffers.set(name, decoded);
      for (const h of channels.get(name)?.values() ?? []) h.set();
    } catch (error) {
      if (!destroyed) onError?.(error, name);
    } finally {
      samples.delete(name);
      const waiting = pending;
      pending = waiting.filter(q => q.name !== name);
      for (const q of waiting) {
        if (q.name === name && context.currentTime - q.time < 0.18) play(name, q.controls);
      }
    }
  })).then(() => {
    decoding.clear();
    return names.filter(name => buffers.has(name));
  });

  return { ready, play, loop, stop, setMuted, destroy };
}
