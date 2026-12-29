import assert from "node:assert/strict";
import { test } from "node:test";
import { createMixer, readSoundSettings } from "./mixer.mjs";
import { createStoryPlayer } from "./story.mjs";

const close = (actual, expected) =>
  assert.ok(Math.abs(actual - expected) < 1e-9, actual + " is not near " + expected);

// A deterministic AudioParam. Read from the automation timeline, never .value.
function parameter(nativeHold) {
  let events = [];
  const calls = [];
  function cancel(time) { events = events.filter(e => e.time < time); }
  function add(kind, value, time) {
    assert.ok(Number.isFinite(value) && value >= 0 && value <= 1);
    assert.ok(Number.isFinite(time) && time >= (events.at(-1)?.time ?? 0));
    calls.push(kind);
    events.push({ kind, value, time });
  }
  return {
    calls,
    get value() { throw Error("Reading a scheduled target would jump at a reversal"); },
    setValueAtTime(v, t) { add("set", v, t); },
    linearRampToValueAtTime(v, t) { add("ramp", v, t); },
    cancelScheduledValues(t) { calls.push("cancel"); cancel(t); },
    cancelAndHoldAtTime: nativeHold ? function (t) {
      const value = this.at(t);
      calls.push("hold");
      cancel(t);
      // A host with no running ramp may have nothing to hold.
      if (value !== events.at(-1)?.value) add("set", value, t);
    } : undefined,
    at(time) {
      let last = { value: 1, time: 0 };
      for (const e of events) {
        if (e.time > time) {
          if (e.kind === "ramp") {
            const t = (time - last.time) / (e.time - last.time);
            return last.value + t * (e.value - last.value);
          }
          break;
        }
        last = e;
      }
      return last.value;
    },
  };
}

function graph(nativeHold = true) {
  const nodes = [];
  const context = {
    destination: {}, currentTime: 0,
    createGain() {
      const node = {
        gain: parameter(nativeHold), target: null, disconnected: 0,
        connect(out) {
          assert.ok(this.gain.calls.length, "connected before initialization");
          if (out.reject) throw Error("bad sink");
          this.target = out;
        },
        disconnect() { this.target = null; this.disconnected++; },
      };
      nodes.push(node);
      return node;
    },
  };
  function volume(source) {
    let node = source, value = 1;
    while (node?.gain) {
      value *= node.gain.at(context.currentTime);
      node = node.target;
    }
    return node ? value : 0;
  }
  const at = t => { context.currentTime = t; };
  return { context, nodes, at, volume };
}

test("saved gains keep zero, switches keep false and unrelated settings stay outside the mixer", () => {
  const old = { master: 0.2, voiceEnabled: true, muted: true, best: 100 };
  const saved = readSoundSettings({ music: 0, sfx: 0.9, muted: false, voiceEnabled: false }, old);
  assert.deepEqual(saved, {
    master: 0.2, music: 0, sfx: 0.9, voice: 1, muted: false, voiceEnabled: false,
  });
  assert.deepEqual(readSoundSettings(JSON.parse(JSON.stringify(saved))), saved);
  assert.equal(old.muted, true);
  assert.equal(readSoundSettings().voiceEnabled, false);
});

test("invalid and inherited values, getters and strings cannot silently enable sound", () => {
  const defaults = { master: 0.2, muted: true, voiceEnabled: false, sfx: 0 };
  const strange = Object.create({ muted: false, master: 1 });
  Object.defineProperty(strange, "voiceEnabled", { get() { throw Error("getter ran"); } });
  for (const value of [null, [], "false", strange, { master: -1, muted: 0, voiceEnabled: "true" },
    { master: 20, sfx: NaN, music: Infinity, voice: true, muted: null, voiceEnabled: 1 }]) {
    assert.deepEqual(readSoundSettings(value, defaults), readSoundSettings(defaults));
  }
});

test("a saved mute is in place before connection and independent levels survive a reload", () => {
  const { context, at, volume } = graph();
  const settings = { master: 0.2, music: 0.5, sfx: 0.75, voice: 0.8, voiceEnabled: true, muted: true };
  const mix = createMixer({ context, settings });
  for (const source of [mix.music, mix.sfx, mix.voice]) close(volume(source), 0);
  assert.equal(mix.setMuted(false), true);
  assert.equal(mix.setMuted(false), false);
  at(1);
  close(volume(mix.music), 0.1);
  close(volume(mix.sfx), 0.15);
  close(volume(mix.voice), 0.16);
  mix.settings.master = 1;
  assert.equal(mix.settings.master, 0.2);
  assert.equal(settings.muted, true);
});

for (const native of [true, false]) {
  test("reversing mute is continuous with " + (native ? "native hold" : "the linear fallback"), () => {
    const { context, at, volume, nodes } = graph(native);
    const mix = createMixer({ context, fadeSeconds: 0.1 });
    at(20);
    mix.setMuted(true);
    close(volume(mix.music), 1);
    at(20.025);
    close(volume(mix.music), 0.75);
    mix.setMuted(false);
    close(volume(mix.music), 0.75);
    at(20.075);
    close(volume(mix.sfx), 0.875);
    mix.pause();
    close(volume(mix.sfx), 0.875);
    at(20.175);
    close(volume(mix.music), 0);
    assert.ok(nodes.some(n => n.gain.calls.includes(native ? "hold" : "cancel")));
  });
}

test("pause and mute compose, including slider changes and toggles at one audio time", () => {
  const { context, at, volume, nodes } = graph();
  const mix = createMixer({ context, settings: { master: 0.7, music: 0.8, voiceEnabled: true } });
  mix.pause();
  const calls = () => nodes.flatMap(n => n.gain.calls).length;
  const before = calls();
  assert.equal(mix.pause(), false);
  mix.setMuted(true);
  assert.equal(calls(), before);
  at(0.2);
  mix.setSettings({ master: 0.5, music: 0.4 });
  mix.resume();
  at(0.5);
  close(volume(mix.voice), 0);
  mix.pause();
  mix.setMuted(false);
  at(1);
  close(volume(mix.sfx), 0);
  mix.resume();
  at(2);
  close(volume(mix.music), 0.2);
  close(volume(mix.sfx), 0.5);
  close(volume(mix.voice), 0.5);
});

test("a speech envelope multiplies the current score and effect gains without lowering voice", () => {
  const { context, at, volume } = graph();
  const mix = createMixer({
    context, settings: { music: 0.8, voiceEnabled: true, voice: 0.4 },
    duckMusic: 0.25, duckSfx: 0.75, attackSeconds: 0.1, releaseSeconds: 0.4,
  });
  const end = mix.beginVoice();
  at(0.05);
  close(volume(mix.music), 0.5);
  close(volume(mix.voice), 0.4);
  mix.setSettings({ music: 0.2, sfx: 0.6 });
  at(0.1);
  close(volume(mix.music), 0.05);
  close(volume(mix.sfx), 0.45);
  end();
  at(0.3);
  close(volume(mix.music), 0.125);
  at(0.5);
  close(volume(mix.music), 0.2);
  close(volume(mix.sfx), 0.6);
});

test("overlap, double completion, cancellation and stale callbacks cannot unduck another line", () => {
  const { context, at, volume } = graph();
  const mix = createMixer({ context, settings: { voiceEnabled: true } });
  const a = mix.beginVoice(), b = mix.beginVoice();
  at(0.2);
  assert.equal(a(), true);
  assert.equal(a(), false);
  close(volume(mix.music), 0.38);
  assert.equal(mix.clearVoices(), true);
  const c = mix.beginVoice();
  assert.equal(b(), false);
  at(1);
  close(volume(mix.music), 0.38);
  assert.equal(c(), true);
  assert.equal(c(), false);
  at(2);
  close(volume(mix.music), 1);
});

test("late release while a second line starts mid-fade cannot leave a scheduled rise", () => {
  const { context, at, volume } = graph(false);
  const mix = createMixer({ context, settings: { voiceEnabled: true }, duckMusic: 0.2, releaseSeconds: 1 });
  const old = mix.beginVoice();
  at(1);
  old();
  at(1.25);
  close(volume(mix.music), 0.4);
  const next = mix.beginVoice();
  close(volume(mix.music), 0.4);
  old();
  at(3);
  close(volume(mix.music), 0.2);
  next();
  at(4);
  close(volume(mix.music), 1);
});

test("voice off never unmutes the master, silence clears existing claims and settings survive pause", () => {
  const { context, at, volume } = graph();
  const mix = createMixer({ context });
  const ignored = mix.beginVoice();
  assert.equal(ignored(), false);
  assert.equal(mix.setStoryDucking(true, "line"), false);
  mix.setVoiceEnabled(true);
  const end = mix.beginVoice();
  mix.pause();
  assert.equal(mix.beginVoice()(), false);
  at(1);
  close(volume(mix.music), 0);
  mix.resume();
  at(2);
  close(volume(mix.music), 0.38);
  mix.setMuted(true);
  assert.equal(mix.ducked, false);
  mix.setVoiceEnabled(false);
  mix.setVoiceEnabled(true);
  assert.equal(mix.muted, true);
  mix.setMuted(false);
  const next = mix.beginVoice();
  assert.equal(end(), false);
  assert.equal(mix.ducked, true);
  mix.setSettings({ voice: 0 });
  assert.equal(next(), false);
  assert.equal(mix.ducked, false);
  at(3);
  close(volume(mix.music), 1);
  close(volume(mix.sfx), 1);
  close(volume(mix.voice), 0);
});

test("a keyed serial reader and independent simultaneous lines cannot clear each other", () => {
  const { context } = graph();
  const mix = createMixer({ context, settings: { voiceEnabled: true } });
  const duck = mix.setStoryDucking;
  assert.equal(duck(true, "first"), true);
  assert.equal(duck(true, "second"), true);
  assert.equal(duck(false, "first"), false);
  assert.equal(duck(false), false);
  assert.equal(duck(true, NaN), false);
  const end = mix.beginVoice();
  assert.equal(duck(false, "second"), true);
  assert.ok(mix.ducked);
  end();
  assert.equal(mix.ducked, false);
  assert.ok(duck(true) && duck(false));
});

test("external speech receives effective state on mute, pause, volume, cancellation and teardown", () => {
  const { context } = graph();
  const changes = [];
  const mix = createMixer({ context, onVoiceState: state => changes.push(state) });
  assert.deepEqual(mix.voiceState, { muted: true, paused: false, volume: 0 });
  mix.setSettings({ master: 0.8, voice: 0.25, voiceEnabled: true });
  mix.setSettings({ music: 0.7 });
  mix.pause();
  mix.setMuted(true);
  mix.resume();
  mix.setMuted(false);
  mix.destroy();
  assert.deepEqual(changes.map(s => [s.muted, s.paused, s.volume]), [
    [false, false, 0.2], [false, true, 0.2], [true, true, 0],
    [true, false, 0], [false, false, 0.2], [true, false, 0],
  ]);
});

test("story player hook follows actual playing and ignores late ends even for the same clip", () => {
  const { context } = graph();
  const mix = createMixer({ context, settings: { voiceEnabled: true } });
  const callbacks = [];
  const story = createStoryPlayer({
    onDuck: mix.setStoryDucking,
    now: () => 0, setTimer: () => 0, clearTimer() {},
    createAudio() {
      const listeners = {};
      callbacks.push(listeners);
      return {
        currentTime: 0, play() {}, pause() {}, dispose() {},
        addEventListener(event, fn) { listeners[event] = fn; },
        removeEventListener() {}, // Deliberately retain stale callbacks.
      };
    },
  });
  story.play({ key: "line" }, { gesture: true });
  assert.equal(mix.ducked, false);
  callbacks[0].playing();
  assert.equal(mix.ducked, true);
  story.play({ key: "line" });
  callbacks[1].playing();
  callbacks[0].ended();
  assert.equal(mix.ducked, true);
  story.pause();
  assert.equal(mix.ducked, false);
  story.resume();
  callbacks[1].playing();
  assert.equal(mix.ducked, true);
  story.destroy();
  assert.equal(mix.ducked, false);
});

test("destruction disconnects only owned nodes and invalidates late readers", () => {
  const { context, nodes } = graph();
  const destination = { disconnect() { throw Error("external graph was modified"); } };
  const mix = createMixer({ context, destination, settings: { voiceEnabled: true } });
  assert.equal(nodes.filter(n => n.target === destination).length, 1);
  const release = mix.beginVoice();
  assert.equal(mix.destroy(), true);
  assert.equal(mix.destroy(), false);
  assert.equal(mix.setSettings({ music: 0.1 }), false);
  assert.equal(mix.setStoryDucking(true), false);
  assert.equal(release(), false);
  assert.ok(nodes.every(n => n.disconnected === 1));
});

test("no partial graph leaks after a bad sink or invalid configuration", () => {
  assert.throws(() => createMixer(), TypeError);
  const { context, nodes } = graph();
  for (const options of [{ duckMusic: 5 }, { duckSfx: NaN }, { attackSeconds: -1 },
    { fadeSeconds: 0 }, { releaseSeconds: Infinity }, { onVoiceState: true }]) {
    assert.throws(() => createMixer({ context, ...options }));
  }
  assert.equal(nodes.length, 0);
  assert.throws(() => createMixer({ context, destination: { reject: true } }), /bad sink/);
  assert.ok(nodes.every(n => n.disconnected === 1));
});

test("rapid settings, speech and pause changes never step the gain, even on the same tick", () => {
  for (const native of [false, true]) {
    const { context, at, volume } = graph(native);
    const mix = createMixer({ context, settings: { voiceEnabled: true } });
    const levels = () => [mix.music, mix.sfx, mix.voice].map(volume);
    let release;
    for (let i = 0; i < 360; i++) {
      at(Math.floor(i / 2) / 120);
      const before = levels();
      if (i % 9 === 0) release = mix.beginVoice();
      if (i % 9 === 4) release();
      if (i % 13 === 0) mix.setMuted(!mix.muted);
      if (i % 29 === 0) mix.pause();
      if (i % 29 === 3) mix.resume();
      mix.setSettings({ music: (i % 11) / 10, sfx: (i % 5) / 4, master: (i % 7) / 6 });
      levels().forEach((value, j) => close(value, before[j]));
    }
    mix.setMuted(true);
    at(3);
    levels().forEach(value => close(value, 0));
  }
});
