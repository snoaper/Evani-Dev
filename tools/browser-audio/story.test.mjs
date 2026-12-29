import assert from "node:assert/strict";
import { test } from "node:test";
import { createStoryPlayer } from "./story.mjs";

const clip = {
  key: "opening",
  src: "local.mp3",
  captions: [
    { startMs: 0, endMs: 300, text: "Morning." },
    { startMs: 400, endMs: 600, text: "Ready?" },
  ],
};

function deferred() {
  let resolve, reject;
  const promise = new Promise((ok, fail) => { resolve = ok; reject = fail; });
  return { promise, resolve, reject };
}

class Recording extends EventTarget {
  currentTime = 0;
  starts = 0;
  stops = 0;
  disposed = 0;
  play() { ++this.starts; return this.promise; }
  pause() { ++this.stops; }
  dispose() { ++this.disposed; }
  emit(event) { this.dispatchEvent(new Event(event)); }
}

function setup(options = {}) {
  let time = 0, id = 0;
  const timers = new Map();
  const captions = [], ducks = [], states = [], recordings = [], exits = [];
  const player = createStoryPlayer({
    now: () => time,
    setTimer(fn, delay) { timers.set(++id, { fn, at: time + delay }); return id; },
    clearTimer(key) { timers.delete(key); },
    createAudio(src, key) {
      const audio = Object.assign(new Recording(), { src, key });
      recordings.push(audio);
      return audio;
    },
    onCaption: text => captions.push(text),
    onDuck: active => ducks.push(active),
    onState: state => states.push(state),
    stallMs: 500,
    ...options,
  });
  function advance(ms) {
    const until = time + ms;
    while (timers.size) {
      const [key, timer] = [...timers].sort((a, b) => a[1].at - b[1].at)[0];
      if (timer.at > until) break;
      timers.delete(key);
      time = timer.at;
      timer.fn();
    }
    time = until;
  }
  return { player, timers, captions, ducks, states, recordings, exits, advance,
    done: (reason, key) => exits.push([reason, key]) };
}

test("unlocked only by the host, captions progress across gaps with no recording", () => {
  const { player, recordings, captions, ducks, timers, advance, done, exits } = setup();
  assert.equal(player.state, "idle");
  player.intro(clip, done);
  assert.equal(player.state, "captions");
  advance(299);
  assert.deepEqual(captions, ["Morning."]);
  advance(1);
  assert.equal(captions.at(-1), "");
  advance(100);
  assert.equal(captions.at(-1), "Ready?");
  advance(200);
  assert.equal(captions.at(-1), "");
  assert.deepEqual(exits, [["ended", clip.key]]);
  assert.equal(player.state, "idle");
  assert.equal(recordings.length + ducks.length + timers.size, 0);
});

test("a prior unlock works for subsequent input including a gamepad action", () => {
  const { player, recordings, captions, ducks, states, exits, done, advance } = setup();
  player.unlock();
  assert.ok(player.intro(clip, done));
  const [a] = recordings;
  assert.equal(a.starts, 1);
  assert.equal(a.src, clip.src);
  assert.equal(a.key, clip.key);
  assert.equal(ducks.length, 0);
  a.emit("playing");
  a.currentTime = .42;
  advance(100);
  assert.equal(captions.at(-1), "Ready?");
  a.emit("ended");
  assert.equal(a.disposed, 1);
  assert.equal(a.muted, true);
  assert.deepEqual(ducks, [true, false]);
  assert.deepEqual(states, ["starting", "playing", "idle"]);
  assert.deepEqual(exits, [["ended", clip.key]]);
  assert.equal(player.intro(clip, done), false);
  assert.deepEqual(exits.at(-1), ["already-played", clip.key]);
  assert.equal(recordings.length, 1);
  assert.equal(setup().player.intro(clip, done), true);
});

test("play() rejection, thrown starts and missing files leave a playable caption timeline", async () => {
  for (const createAudio of [
    () => null, () => ({}), () => { throw Error("missing"); },
    () => Object.assign(new Recording(), { play() { throw Error("blocked"); } }),
    () => Object.assign(new Recording(), { promise: Promise.reject(Error("blocked")) }),
  ]) {
    const { player, done, exits, advance, ducks, timers } = setup({ createAudio });
    player.intro(clip, done, { gesture: true });
    await Promise.resolve();
    assert.equal(player.state, "captions");
    advance(600);
    assert.deepEqual(exits, [["ended", clip.key]]);
    assert.equal(ducks.length + timers.size, 0);
  }
});

test("no media or captions, including a never-resolving play(), always hands off", () => {
  const { player, done, exits, timers, advance } = setup({
    createAudio: () => Object.assign(new Recording(), { promise: new Promise(() => {}) }),
  });
  player.intro({ key: "silent" }, done);
  player.intro({ key: "pending" }, done, { gesture: true });
  advance(499);
  assert.equal(player.state, "starting");
  advance(1);
  assert.deepEqual(exits, [["unavailable", "silent"], ["unavailable", "pending"]]);
  assert.equal(timers.size, 0);
});

test("a frozen media clock falls back from the last cursor and releases ducking", async () => {
  const pending = deferred();
  const a = Object.assign(new Recording(), { promise: pending.promise });
  const { player, advance, ducks, exits, done, captions } = setup({ createAudio: () => a });
  player.intro(clip, done, { gesture: true });
  a.currentTime = .45;
  advance(100);
  assert.equal(player.state, "playing");
  advance(500);
  assert.equal(player.state, "captions");
  assert.equal(a.disposed, 1);
  assert.deepEqual(ducks, [true, false]);
  pending.resolve();
  await Promise.resolve();
  a.emit("playing");
  a.emit("ended");
  advance(149);
  assert.equal(exits.length, 0);
  assert.equal(captions.at(-1), "Ready?");
  advance(1);
  assert.equal(exits.length, 1);
});

test("pause freezes caption time and mute at start allocates no audio", () => {
  const { player, advance, captions, timers, recordings, exits, done } = setup({ muted: true });
  player.intro({ ...clip, durationMs: 1000 }, done, { gesture: true });
  advance(200);
  assert.ok(player.pause());
  assert.equal(player.pause(), false);
  advance(5000);
  assert.equal(timers.size, 0);
  assert.equal(captions.at(-1), "Morning.");
  player.setMuted(false);
  assert.ok(player.resume());
  assert.equal(player.resume(), false);
  advance(200);
  assert.equal(captions.at(-1), "Ready?");
  advance(600);
  assert.equal(exits.length, 1);
  assert.equal(recordings.length, 0);
});

test("media pause, resume and mute leave no duck or stale pending promise", async () => {
  const first = deferred();
  const a = Object.assign(new Recording(), { promise: first.promise });
  const { player, timers, ducks, advance } = setup({ createAudio: () => a });
  player.play(clip, { gesture: true });
  player.pause();
  advance(5000);
  a.promise = Promise.resolve();
  player.resume();
  first.reject(Error("old attempt"));
  await Promise.resolve();
  assert.equal(a.starts, 2);
  assert.equal(player.state, "playing");
  player.setMuted(true);
  assert.equal(a.muted, true);
  assert.equal(a.stops, 1);
  player.pause();
  player.setMuted(false);
  assert.ok(a.muted);
  player.resume();
  await Promise.resolve();
  assert.equal(a.muted, false);
  a.emit("error");
  assert.equal(player.state, "captions");
  assert.deepEqual(ducks, [true, false, true, false]);
  player.cancel();
  assert.equal(timers.size, 0);
});

test("replay preserves an active handoff, skip consumes it once, later replay is independent", () => {
  const { player, recordings, done, exits } = setup();
  player.intro(clip, done, { gesture: true });
  assert.equal(player.intro(clip, done), false);
  player.replay();
  assert.equal(recordings[0].disposed, 1);
  recordings[0].emit("ended");
  assert.equal(exits.length, 0);
  assert.equal(player.skip(), true);
  assert.equal(player.skip(), false);
  assert.deepEqual(exits, [["skipped", clip.key]]);
  player.replay();
  recordings[2].emit("ended");
  assert.equal(exits.length, 1);
});

test("a cancelled or replaced introduction never launches the game late", async () => {
  const { player, recordings, done, exits, timers } = setup();
  const stale = deferred();
  player.intro(clip, done, { gesture: true });
  player.cancel();
  assert.equal(player.intro(clip, done), true);
  recordings[1].promise = stale.promise;
  player.pause();
  player.resume();
  player.play({ key: "next" });
  stale.resolve();
  await Promise.resolve();
  recordings[1].emit("ended");
  assert.equal(player.key, "next");
  assert.equal(player.state, "starting");
  assert.equal(exits.length, 0);
  assert.ok(player.destroy());
  assert.equal(player.destroy(), false);
  assert.equal(player.replay(), false);
  assert.equal(player.play(clip), false);
  assert.equal(player.state, "destroyed");
  assert.equal(timers.size, 0);
  assert.ok(recordings.every(a => a.disposed === 1));
});

test("a handoff can start the next line immediately, after releasing the previous voice", () => {
  const { player, recordings, timers } = setup();
  player.intro(clip, () => {
    assert.equal(recordings[0].disposed, 1);
    player.play({ key: "next" }, { once: true });
  }, { gesture: true });
  recordings[0].emit("ended");
  assert.equal(player.key, "next");
  recordings[1].emit("ended");
  assert.equal(player.play({ key: "next" }, { once: true }), false);
  assert.equal(timers.size, 0);
});

test("bad descriptors leave the current story intact", () => {
  const { player } = setup();
  player.play(clip);
  assert.throws(() => player.play({}), TypeError);
  assert.throws(() => player.play({ key: "other", durationMs: NaN }), RangeError);
  assert.throws(() => player.play({ key: "other", captions: [...clip.captions].reverse() }), RangeError);
  assert.throws(() => createStoryPlayer({ stallMs: 0 }), RangeError);
  assert.equal(player.key, clip.key);
  player.destroy();
});

test("a synchronously skipped caption can replace a recording with no stale timer or speech", () => {
  const { player, recordings, timers, exits } = setup({
    onCaption(text) { if (text === "Morning.") player.skip(); },
  });
  player.intro(clip, reason => {
    exits.push(reason);
    player.play({ key: "replacement" });
  }, { gesture: true });
  assert.equal(player.key, "replacement");
  assert.deepEqual(exits, ["skipped"]);
  assert.equal(recordings[0].disposed, 1);
  recordings[0].emit("playing");
  assert.equal(player.state, "starting");
  assert.equal(timers.size, 1);
  player.destroy();
  assert.equal(timers.size, 0);
});

test("a failed cleanup cannot trap the introduction or keep the mixer ducked", () => {
  const { player, done, exits, recordings, ducks } = setup();
  player.intro(clip, done, { gesture: true });
  const [a] = recordings;
  a.emit("playing");
  a.dispose = a.pause = () => { throw Error("already removed"); };
  a.emit("ended");
  assert.deepEqual(exits, [["ended", clip.key]]);
  assert.deepEqual(ducks, [true, false]);
  assert.equal(a.muted, true);
  assert.equal(player.state, "idle");
});

test("an element without a custom disposer stops fetching on cancellation", () => {
  const { player, recordings, timers } = setup();
  player.play(clip, { gesture: true });
  const [a] = recordings;
  a.dispose = undefined;
  const events = [];
  a.removeAttribute = name => events.push(name);
  a.load = () => { events.push("load"); a.emit("error"); };
  player.cancel();
  assert.deepEqual(events, ["src", "load"]);
  assert.equal(a.stops, 1);
  assert.equal(timers.size, 0);
});

test("queue leaves the speaker alone and opens only the newest waiting line", () => {
  const { player, recordings } = setup();
  player.unlock();
  assert.ok(player.queue({ key: "one" }));
  for (let i = 2; i <= 100; ++i) player.queue({ key: String(i) });
  assert.equal(player.key, "one");
  assert.equal(recordings.length, 1);
  assert.equal(recordings[0].stops, 0);
  recordings[0].emit("ended");
  assert.equal(recordings[0].disposed, 1);
  assert.equal(recordings.length, 2);
  assert.equal(player.key, "100");
  recordings[1].emit("ended");
  assert.equal(player.state, "idle");
});

test("queue tests visibility at dispatch and drops a stale line or departed scene", () => {
  const { player, recordings } = setup();
  player.unlock();
  assert.equal(player.queue(clip, () => false), false);
  let visible = true;
  player.play(clip);
  player.queue({ key: "later" }, () => visible);
  visible = false;
  recordings[0].emit("ended");
  assert.equal(recordings.length, 1);
  assert.equal(player.queue(clip, () => { throw Error("gone"); }), false);
  assert.equal(player.state, "idle");
});

test("an idle pause blocks the queue and an active pause never cuts the line", () => {
  const { player, recordings, advance } = setup();
  player.unlock();
  assert.ok(player.pause());
  player.queue({ key: "opening" });
  assert.equal(recordings.length, 0);
  assert.ok(player.resume());
  assert.equal(recordings.length, 1);
  player.pause();
  player.queue({ key: "during pause" });
  advance(10000);
  assert.equal(recordings.length, 1);
  player.resume();
  assert.equal(player.key, "opening");
  recordings[0].emit("ended");
  assert.equal(player.key, "during pause");
  player.destroy();
});

test("mute, cancellation and explicit replacement forget queued lines", () => {
  const { player, recordings, timers } = setup();
  player.unlock();
  player.queue(clip);
  player.queue({ key: "old" });
  player.setMuted(true);
  assert.equal(player.queue({ key: "silent" }), false);
  player.setMuted(false);
  recordings[0].emit("ended");
  assert.equal(recordings.length, 1);
  player.queue(clip);
  player.queue({ key: "old" });
  player.cancel();
  recordings[1].emit("ended");
  assert.equal(recordings.length, 2);
  player.queue(clip);
  player.queue({ key: "old" });
  player.play({ key: "replacement" });
  recordings[3].emit("ended");
  assert.equal(player.state, "idle");
  assert.equal(timers.size, 0);
});

test("clearing the waiting line leaves the current voice and the intro handoff alone", () => {
  const { player, done, exits, recordings } = setup();
  player.unlock();
  player.queue({ key: "line" });
  player.queue({ key: "waiting" });
  assert.ok(player.clearQueue());
  assert.equal(recordings[0].stops, 0);
  player.queue({ key: "waiting" });
  player.intro(clip, done);
  assert.equal(player.queue({ key: "interrupt" }), false);
  assert.equal(player.clearQueue(), false);
  assert.equal(player.key, clip.key);
  player.skip();
  assert.deepEqual(exits, [["skipped", clip.key]]);
  assert.equal(recordings.length, 2);
  assert.equal(player.state, "idle");
});

test("caption-only completion advances the queue without replaying replaced text", () => {
  const { player, captions, advance, timers } = setup();
  player.queue(clip);
  player.queue({ key: "next", captions: [{ startMs: 0, endMs: 50, text: "Next." }] });
  advance(600);
  assert.equal(captions.at(-1), "Next.");
  advance(50);
  assert.equal(player.state, "idle");
  assert.equal(timers.size, 0);
});

test("teardown drops a deferred line and a paused player cannot restart afterward", () => {
  const { player, recordings } = setup();
  player.unlock();
  player.pause();
  player.queue(clip);
  player.destroy();
  assert.equal(player.resume(), false);
  assert.equal(player.queue(clip), false);
  assert.equal(player.state, "destroyed");
  assert.equal(recordings.length, 0);
});
