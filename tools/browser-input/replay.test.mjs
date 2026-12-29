import test from "node:test";
import assert from "node:assert/strict";
import { createControls } from "./controls.mjs";
import { createInputRecorder, createInputReplay } from "./replay.mjs";

const pose = () => ({ chapter: 1, progress: 0, camera: [0, 1, -4] });
const idle = () => createControls().update();

test("copy borrowed frames, preserve tap order, and merge only steady ticks", () => {
  const input = createControls(), log = createInputRecorder(), frames = [];
  const save = () => {
    const f = input.update();
    frames.push(structuredClone(f));
    log.record(f);
  };
  input.touch(1, { x: 0.278912345678, y: -0.75 });
  for (let n = 0; n < 2; n++) {
    input.touch(2, { buttons: ["jump"] });
    input.touch(2, null);
  }
  input.touch(3, { buttons: ["right", "jump"] });
  save();
  for (let n = 0; n < 50; n++) save();
  input.touch(3, null);
  save();
  input.touch(1, null);
  save();
  const json = JSON.stringify(log), data = JSON.parse(json);
  assert.deepEqual(data.runs.map(r => r.ticks), [51, 1, 1]);
  assert.equal(data.runs[0].edges.length, 6);
  assert.equal(data.runs[1].x, 0.278912345678);
  const player = createInputReplay(json);
  for (const f of frames) assert.deepEqual(player.update(), f);
  assert.equal(player.done, true);
  assert.equal(player.update(), null);
  assert.equal(player.tick, frames.length);
});

test("one edge per change under catch-up and no invented releases on cancellation", () => {
  const input = createControls(), log = createInputRecorder({ hz: 120 });
  input.touch(10, { buttons: ["jump"] });
  assert.equal(log.record(input.update(), 4), 4);
  input.cancelTouch(10);
  log.record(input.update(), 2);
  const replay = createInputReplay(log.toJSON(), { hz: 120 });
  assert.deepEqual([...replay.update().pressed], ["jump"]);
  for (let i = 0; i < 3; i++) {
    const f = replay.update();
    assert.ok(f.held.has("jump"));
    assert.equal(f.edges.length + f.pressed.size + f.released.size, 0);
  }
  assert.deepEqual(replay.update(), idle());
  assert.deepEqual(replay.update(), idle());
  assert.equal(replay.done, true);
});

test("a later tap starts its own run even with equal axes and final hold", () => {
  const input = createControls(), log = createInputRecorder();
  for (let i = 0; i < 2; i++) {
    input.touch(0, { buttons: ["confirm"] });
    input.touch(0, null);
    log.record(input.update());
  }
  const player = createInputReplay(log.toJSON());
  for (let i = 0; i < 2; i++) assert.equal(player.update().edges.length, 2);
});

test("pause omits menu time, reset clears or rewinds, and snapshots stay independent", () => {
  const input = createControls(), log = createInputRecorder();
  log.checkpoint(pose());
  input.touch(1, { buttons: ["jump"] });
  log.record(input.update(), 2);
  log.pause();
  input.pause();
  assert.equal(log.record(input.update()), 0);
  assert.equal(log.checkpoint(pose()), false);
  assert.equal(log.tick, 2);
  input.resume();
  log.resume();
  log.record(input.update());
  const data = log.toJSON(), player = createInputReplay(data);
  data.runs[0].edges[0].action = "back";
  data.runs[0].held.length = 0;
  data.checks[0].camera[0] = 100;
  assert.equal(log.toJSON().runs[0].edges[0].action, "jump");
  assert.deepEqual(log.toJSON().checks[0].camera, pose().camera);
  log.reset();
  assert.equal(log.tick, 0);
  assert.deepEqual(log.toJSON(), { version: 1, hz: 60, ticks: 0, runs: [], checks: [] });
  assert.ok(createInputReplay(log.toJSON()).done);
  assert.equal(player.verify(pose()), null);
  const first = player.update();
  assert.ok(first.held.has("jump"));
  first.edges[0].action = "back";
  first.held.clear();
  player.pause();
  assert.equal(player.update(), null);
  assert.equal(player.tick, 1);
  assert.ok(player.paused && !player.done);
  player.resume();
  const second = player.update();
  assert.ok(second.held.has("jump") && !second.pressed.size);
  assert.deepEqual(player.update(), idle());
  player.pause();
  player.reset();
  assert.ok(!player.paused && !player.done);
  assert.equal(player.update().edges[0].action, "jump");
});

test("the action allowlist is explicit on both sides and raw inputs are rejected", () => {
  const input = createControls(), actions = ["dash"];
  const log = createInputRecorder({ actions });
  actions.push("jump");
  input.touch(0, { buttons: ["jump"] });
  assert.throws(() => log.record(input.update()), /Unmapped/);
  assert.throws(() => log.record({ code: "KeyE", down: true }), TypeError);
  assert.throws(() => log.record({ ...idle(), id: 7 }), TypeError);
  assert.throws(() => log.record({ ...idle(), pressed: new Set(["dash"]) }), TypeError);
  assert.throws(() => log.record({ ...idle(), held: ["dash"] }), TypeError);
  assert.throws(() => log.record({ ...idle(), x: NaN }), RangeError);
  assert.equal(log.tick, 0);
  input.handoff();
  input.touch(2, { buttons: ["dash"] });
  log.record(input.update());
  const json = JSON.stringify(log);
  assert.throws(() => createInputReplay(json), /Unmapped/);
  assert.ok(createInputReplay(json, { actions: ["dash"] }).update().pressed.has("dash"));
  for (const value of ["dash", [42], [""], Array(1)]) {
    assert.throws(() => createInputRecorder({ actions: value }), TypeError);
  }
});

test("large idle runs are lazy, with safe counts and a fixed clock rate", () => {
  for (const hz of [0, -1, 1.1, "60", Infinity, NaN, 65536]) {
    assert.throws(() => createInputRecorder({ hz }), RangeError);
  }
  const log = createInputRecorder({ hz: 120 });
  for (const n of [0, -1, 1.1, "1", Infinity, NaN, Number.MAX_SAFE_INTEGER + 1]) {
    assert.throws(() => log.record(idle(), n), RangeError);
  }
  log.record(idle(), Number.MAX_SAFE_INTEGER);
  assert.throws(() => log.record(idle()), RangeError);
  assert.equal(log.toJSON().runs.length, 1);
  assert.throws(() => createInputReplay(JSON.stringify(log)), /hz/);
  const replay = createInputReplay(JSON.stringify(log), { hz: 120 });
  assert.deepEqual(replay.update(), idle());
  assert.equal(replay.tick, 1);
  assert.equal(replay.ticks, Number.MAX_SAFE_INTEGER);
});

test("reject malformed JSON, version, timing, actions and checkpoints before playback", () => {
  const input = createControls(), log = createInputRecorder();
  log.checkpoint(pose());
  input.touch(2, { buttons: ["jump"] });
  log.record(input.update(), 2);
  log.checkpoint(pose());
  assert.throws(() => log.checkpoint(pose()), /Duplicate/);
  assert.throws(() => createInputReplay("{"), SyntaxError);
  assert.throws(() => createInputReplay(null), TypeError);
  for (const mutate of [
    d => d.version++, d => d.hz = "60", d => d.ticks++, d => d.ticks--,
    d => d.ticks = 1.5, d => d.ticks = -2, d => d.runs = null, d => d.checks = {},
    d => d.runs[0].ticks = 0, d => d.runs[0].ticks = 2.5, d => d.runs[0].x = Infinity,
    d => d.runs[0].y = 1.1, d => d.runs[0].held.push("jump"), d => d.runs[0].held = [],
    d => d.runs[0].edges[0].action = "unknown", d => d.runs[0].edges[0].down = 1,
    d => d.runs[0].edges.push({ action: "jump", down: true }),
    d => d.runs[0].edges[0].code = "KeyX", d => d.runs[0].buttons = [],
    d => d.checks[0].tick = 2, d => d.checks[1].tick = 3, d => d.checks.reverse(),
    d => d.checks[1].chapter = -1, d => d.checks[0].progress = NaN,
    d => d.checks[0].camera = [0, 0], d => d.checks[0].camera = [0, 0, Infinity],
    d => d.checks[0].camera = [0, 0, "1"], d => d.checks[0].notes = "", d => d.text = "",
  ]) {
    const data = log.toJSON();
    mutate(data);
    assert.throws(() => createInputReplay(data), undefined, String(mutate));
  }
});

test("identical simulation at another render cadence and exact first divergence", () => {
  const hz = 120, input = createControls(), log = createInputRecorder({ hz });
  const start = () => ({ chapter: 0, progress: 0, camera: [0, 2, -3, 0, 1, 0, 55] });
  function step(s, f) {
    s.camera[0] += f.x / hz;
    s.camera[5] += f.y / hz;
    if (f.pressed.has("jump")) s.progress++;
    s.chapter = Math.floor(s.progress / 2);
  }
  const state = start();
  log.checkpoint(state);
  for (let n = 1; n <= 240; n++) {
    input.touch(1, { x: n < 100 ? 0.25 : -0.5, y: 1, buttons: n % 40 < 8 ? ["jump"] : [] });
    const f = input.update();
    log.record(f);
    step(state, f);
    if (n % 30 === 0) log.checkpoint(state);
  }
  const player = createInputReplay(JSON.stringify(log), { hz });
  function simulate(change) {
    player.reset();
    const s = start(), batches = [0, 1, 3, 6, 2, 4];
    assert.equal(player.verify(s), null);
    for (let i = 0; !player.done; i++) {
      for (let n = batches[i % batches.length]; n && !player.done; n--) {
        step(s, player.update());
        if (player.hasCheckpoint) {
          if (player.tick === 60) change?.(s);
          player.verify(s);
        }
      }
    }
    return s;
  }
  assert.deepEqual(simulate(), state);
  assert.equal(player.desync, null);
  simulate(s => s.camera[1] += 0.25);
  assert.deepEqual(player.desync, { tick: 60, field: "camera[1]", expected: 2, actual: 2.25 });
  simulate(s => s.progress++);
  assert.equal(player.desync.field, "progress");
  simulate(s => s.chapter++);
  assert.equal(player.desync.field, "chapter");
  assert.deepEqual(simulate(), state);
  assert.equal(player.desync, null);
});

test("camera tolerance is explicit and never masks a progression error", () => {
  const log = createInputRecorder();
  log.checkpoint(pose());
  const data = log.toJSON();
  for (const n of [NaN, -1, Infinity]) assert.throws(() => createInputReplay(data, { cameraTolerance: n }));
  const player = createInputReplay(data, { cameraTolerance: 0.1 });
  const close = { ...pose(), camera: [0.01, 1, -4] };
  assert.equal(player.verify(close), null);
  assert.equal(player.verify({ ...close, progress: 0.01 }).field, "progress");
  player.reset();
  assert.equal(player.verify({ ...pose(), camera: [0, 1, -4, 1, 2, 3] }).field, "camera.length");
});
