import assert from "node:assert/strict";
import { test } from "node:test";
import { createEffects } from "./effects.mjs";

function graph() {
  const nodes = [], sources = [], decoded = [];
  function parameter() {
    return {
      value: 0, targets: [],
      setTargetAtTime(value, time, constant) {
        assert.ok([value, time, constant].every(Number.isFinite));
        assert.ok(constant > 0);
        this.targets.push({ value, time, constant });
      },
    };
  }
  function node(fields) {
    const n = {
      ...fields, disconnected: 0,
      connect(to) {
        if (to.reject) throw Error("connection failed");
        this.next = to;
      },
      disconnect() { this.disconnected++; this.next = null; },
    };
    nodes.push(n);
    return n;
  }
  const destination = { disconnect() { assert.fail("disconnected the host"); } };
  const context = {
    currentTime: 0, sampleRate: 48000,
    async decodeAudioData(buffer) {
      const data = structuredClone(buffer, { transfer: [buffer] });
      const bytes = [...new Uint8Array(data)];
      decoded.push(bytes);
      if (!bytes[0]) throw Error("bad sample");
      return { bytes };
    },
    createBufferSource() {
      const source = node({
        playbackRate: parameter(), stops: [],
        start(time) {
          assert.ok(this.buffer);
          assert.equal(this.next.next.next.next, destination);
          this.started = time;
        },
        stop(time) { this.stops.push(time); },
        end() { this.onended?.(); },
      });
      sources.push(source);
      return source;
    },
    createGain: () => node({ gain: parameter() }),
    createBiquadFilter: () => node({ frequency: parameter(), Q: parameter() }),
    createStereoPanner: () => node({ pan: parameter() }),
  };
  return { context, destination, nodes, sources, decoded };
}

const gain = source => source.next.next.next.gain;
const pan = source => source.next.next.pan;
const last = param => param.targets.at(-1).value;
const close = (a, b) => assert.ok(Math.abs(a - b) < 1e-9);
const later = () => {
  let resolve;
  const promise = new Promise(r => { resolve = r; });
  return { promise, resolve };
};

test("the host retains its graph and sample storage, repeated takes share one decode", async () => {
  const g = graph();
  const block = Uint8Array.of(1, 2).buffer, view = Uint8Array.of(3, 4, 5).subarray(1, 2);
  const fx = createEffects({ ...g, bank: { a: [block, view, "Bg=="], b: [block, "Bg=="] } });
  assert.deepEqual(await fx.ready, ["a", "b"]);
  assert.deepEqual(g.decoded, [[1, 2], [4], [6]]);
  assert.deepEqual([...new Uint8Array(block)], [1, 2]);
  assert.deepEqual([...new Uint8Array(view.buffer)], [3, 4, 5]);
  assert.equal(g.nodes.length, 0);
  for (const name of ["a", "a", "a", "a", "b", "b"]) assert.equal(fx.play(name), true);
  const takes = g.sources.map(s => s.buffer);
  assert.equal(takes[0], takes[3]);
  assert.equal(takes[0], takes[4]);
  assert.equal(takes[2], takes[5]);
  assert.equal(fx.play("constructor"), false);
  assert.equal(fx.play("a", { gain: 0 }), false);
  for (const source of g.sources) source.end();
  fx.destroy();
  assert.ok(g.nodes.every(n => n.disconnected === 1));
});

test("two independent emitters share each layer and fade only their own channel", async () => {
  const g = graph();
  const fx = createEffects({
    ...g, bank: { motor: ["AQ==", "Ag=="] },
    loops: { motor: ({ tone }, i) => i ? tone / 10000 : 1 },
  });
  const left = fx.loop("motor"), right = fx.loop("motor", "other");
  assert.equal(left, fx.loop("motor", "main"));
  assert.notEqual(left, right);
  assert.equal(left.set({ gain: 0.5, pan: -1, rate: 0.8, tone: 2000 }), false);
  right.set({ gain: 1, pan: 1, tone: 5000 });
  await fx.ready;
  const [a, b, c, d] = g.sources;
  assert.equal(g.sources.length, 4);
  assert.equal(g.decoded.length, 2);
  assert.equal(a.buffer, c.buffer);
  assert.equal(b.buffer, d.buffer);
  assert.ok(g.sources.every(s => s.loop && s.started === 0 && gain(s).value === 0));
  assert.deepEqual(g.sources.map(s => last(gain(s))), [0.5, 0.1, 1, 0.5]);
  assert.deepEqual(g.sources.map(s => last(pan(s))), [-1, -1, 1, 1]);
  g.context.currentTime = 0.02;
  assert.equal(left.set({ rate: 2, gain: 0.9, pan: -0.2 }), true);
  assert.equal(last(a.next.frequency), 2000);
  assert.equal(last(a.playbackRate), 2);
  assert.equal(last(c.playbackRate), 1);
  assert.equal(last(pan(c)), 1);
  assert.equal(g.sources.length, 4);
  left.stop(0.14);
  left.stop();
  for (const s of [a, b]) {
    assert.equal(last(gain(s)), 0);
    close(gain(s).targets.at(-1).constant, 0.02);
    assert.equal(s.stops.length, 1);
    close(s.stops[0], 0.16);
  }
  assert.deepEqual(c.stops, []);
  assert.deepEqual(d.stops, []);
  assert.equal(left.set({ gain: 0.3 }), true);
  a.end();
  b.end();
  assert.equal(left.set({ gain: 0.4 }), true);
  assert.equal(g.sources.length, 6);
  assert.equal(last(gain(g.sources[4])), 0.4);
  fx.stop();
  assert.ok(g.sources.every(s => s.stops.length === 1));
});

test("channel names and sample names cannot collide or control each other", async () => {
  const g = graph();
  const fx = createEffects({ ...g, bank: { a: ["AQ=="], "a/b": ["Ag=="] },
    loops: { a: true, "a/b": true } });
  const one = fx.loop("a", "b/c"), two = fx.loop("a/b", "c");
  one.set({ gain: 0.9 });
  two.set({ gain: 0.25 });
  await fx.ready;
  assert.notEqual(one, two);
  assert.equal(g.sources.length, 2);
  assert.equal(fx.play("a"), false);
  one.stop();
  assert.equal(g.sources.find(s => s.buffer.bytes[0] === 2).stops.length, 0);
  assert.throws(() => fx.loop("a", " "), TypeError);
  assert.throws(() => fx.loop("missing"), RangeError);
});

test("a recent effect and a fresh loop may start after decode, stale taps expire", async () => {
  const g = graph();
  const fx = createEffects({ ...g, bank: { tap: ["AQ=="], wind: ["AQ=="] }, loops: { wind: true } });
  const tap = { pan: 0.12 };
  fx.play("tap");
  g.context.currentTime = 0.15;
  assert.equal(fx.play("tap", tap), false);
  tap.pan = 1;
  fx.loop("wind").set({ gain: 1 });
  g.context.currentTime = 0.2;
  await fx.ready;
  assert.equal(g.sources.length, 2);
  assert.equal(g.sources.filter(s => s.loop).length, 1);
  assert.equal(pan(g.sources.find(s => !s.loop)).value, 0.12);
  assert.equal(g.decoded.length, 1);
});

for (const action of ["stop", "mute", "destroy"]) {
  test(action + " cancels waiting effects during decode, even after a rapid unmute", async () => {
    const g = graph(), wait = later();
    g.context.decodeAudioData = () => wait.promise;
    const fx = createEffects({ ...g, bank: { tap: ["AQ=="], wind: ["AQ=="] }, loops: { wind: true } });
    const handle = fx.loop("wind");
    handle.set({ gain: 1 });
    fx.play("tap");
    await Promise.resolve();
    if (action === "mute") {
      assert.equal(fx.setMuted(true), true);
      assert.equal(handle.set({ gain: 1 }), false);
      assert.equal(fx.play("tap"), false);
      assert.equal(fx.setMuted(false), true);
    } else fx[action]();
    wait.resolve({});
    assert.deepEqual(await fx.ready, action === "destroy" ? [] : ["tap", "wind"]);
    assert.equal(g.sources.length, 0);
    assert.equal(fx.play("tap"), action !== "destroy");
    assert.equal(handle.set({ gain: 1 }), action !== "destroy");
    fx.destroy();
    assert.equal(fx.destroy(), false);
  });
}

test("mute fades all active sources and unmute needs a fresh request", async () => {
  const g = graph();
  const fx = createEffects({ ...g, bank: { a: ["AQ=="], b: ["Ag=="] }, loops: { b: true }, muted: true });
  await fx.ready;
  assert.equal(fx.play("a"), false);
  assert.equal(fx.loop("b").set({ gain: 1 }), false);
  fx.setMuted(false);
  assert.equal(g.sources.length, 0);
  fx.play("a");
  fx.loop("b").set({ gain: 1 });
  fx.setMuted(true);
  fx.setMuted(false);
  assert.equal(g.sources.length, 2);
  for (const s of g.sources) {
    assert.ok(s.stops[0] > g.context.currentTime);
    assert.equal(last(gain(s)), 0);
  }
  fx.destroy();
  assert.ok(g.nodes.every(n => n.disconnected === 1));
});

test("busy frames bound waiting taps, release tails and loop layers separately", async () => {
  const g = graph();
  const fx = createEffects({ ...g, bank: { a: ["AQ=="], b: ["AQ==", "Ag=="] },
    loops: { b: true }, maxVoices: 2, maxLayers: 2 });
  for (let i = 0; i < 200; i++) fx.play("a");
  await fx.ready;
  assert.equal(g.sources.length, 2);
  for (let i = 0; i < 200; i++) fx.play("a");
  assert.equal(g.sources.length, 3);
  assert.equal(g.sources[0].stops[0], 0.023);
  assert.equal(g.sources.filter(s => !s.stops.length).length, 2);
  const a = fx.loop("b"), b = fx.loop("b", "other");
  assert.equal(a.set({ gain: 1 }), true);
  assert.equal(b.set({ gain: 1 }), false);
  assert.equal(g.sources.length, 5);
  a.stop();
  for (const s of g.sources) s.end();
  assert.equal(b.set({ gain: 1 }), true);
  assert.equal(g.sources.length, 7);
});

test("a bad take, failed node or invalid configuration cannot take down other effects", async () => {
  const g = graph(), faults = [];
  const input = { ...g, bank: { bad: ["AA=="], empty: [], tap: ["AQ=="] } };
  assert.throws(() => createEffects({ ...input, destination: null }), TypeError);
  assert.throws(() => createEffects({ ...input, maxVoices: 0 }), RangeError);
  assert.throws(() => createEffects({ ...input, loops: { absent: true } }), TypeError);
  const fx = createEffects({ ...input, onError: (_, name) => faults.push(name) });
  fx.play("bad");
  assert.deepEqual(await fx.ready, ["tap"]);
  assert.deepEqual(faults.sort(), ["bad", "empty"]);
  assert.equal(fx.play("bad"), false);
  g.destination.reject = true;
  assert.equal(fx.play("tap"), false);
  assert.equal(faults.at(-1), "tap");
  assert.ok(g.nodes.every(n => n.disconnected === 1));
  g.destination.reject = false;
  assert.equal(fx.play("tap", { gain: 15, rate: -5, pan: 2, tone: Infinity }), true);
  const source = g.sources.at(-1);
  assert.equal(gain(source).value, 1.4);
  assert.equal(source.playbackRate.value, 0.35);
  assert.equal(pan(source).value, 1);
  assert.equal(source.next.frequency.value, 18000);
});
