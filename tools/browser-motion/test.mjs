import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { runInNewContext } from "node:vm";
import { buildClock } from "../browser-clock/build.mjs";
import { buildMotion, motionTypes } from "./build.mjs";

const here = fileURLToPath(new URL("./", import.meta.url));
const load = text => import("data:text/javascript;base64," + Buffer.from(text).toString("base64"));
const profiles = ["penguin", "husky", "trail", "hedgehog", "scurry", "lane", "hop", "crawl"];
const esm = buildMotion({ profiles });
const { revision, stepPenguin, penguinGait, stepHusky, stepTrail, stepHedgehog, stepScurry, stepLane, stepHop, stepCrawl } = await load(esm);
const dt = 1 / 60;
const snow = { run: 7.2, accel: 46, air: 20, g: 22, dash: 1.55 };
const trail = { steer: 7, grip: 8 };
const zero = Object.freeze({ x: 0, z: 0 });
const close = (a, b) => assert.ok(Math.abs(a - b) < 1e-10, a + " vs " + b);
const payload = text => Buffer.from(text.match(/atob\("([^"]+)"\)/)[1], "base64");

test("explicit profiles only, in the facade, types and wasm", async t => {
  for (const bad of [undefined, false, {}, [], Array(1), ["bad"], ["hop", "all"], "hop,", ""]) {
    assert.throws(() => buildMotion({ profiles: bad }), RangeError);
    assert.throws(() => motionTypes(bad), RangeError);
  }
  assert.throws(() => buildMotion({ profiles, format: "other" }), RangeError);
  const options = { penguin: ["penguinGait", "stepPenguin"], husky: ["stepHusky"],
    trail: ["stepTrail"], hedgehog: ["stepHedgehog"], scurry: ["stepScurry"],
    lane: ["stepLane"], hop: ["stepHop"], crawl: ["stepCrawl"] };
  for (const key of profiles) {
    const text = buildMotion({ profiles: key });
    const js = await load(text);
    const types = motionTypes([key]);
    assert.ok(types.endsWith("\n"));
    assert.deepEqual([...types.matchAll(/export function (\w+)\(/g)].map(m => m[1]).sort(), options[key]);
    assert.deepEqual(Object.keys(js).sort(), ["revision", ...options[key]].sort());
    const bytes = payload(text);
    const module = new WebAssembly.Module(bytes);
    assert.deepEqual(WebAssembly.Module.imports(module), []);
    const names = WebAssembly.Module.exports(module).map(x => x.name);
    for (const profile of profiles) assert.equal(names.includes(profile), key === profile);
    assert.equal(names.includes("penguin_gait"), key === "penguin");
    assert.ok(bytes.length < 4096, key + " grew beyond 4 KiB");
    assert.ok(bytes.length < payload(esm).length);
    t.diagnostic(key + " " + bytes.length + " wasm bytes / " + Buffer.byteLength(text) + " bytes packed");
  }
  assert.ok(payload(esm).length < 8192);
  assert.equal(buildMotion({ profiles: [...profiles].reverse() }), esm);
});

test("CLI pins only clean engine inputs and never replaces a good output on rejection", () => {
  const sha = execFileSync("git", ["rev-parse", "--verify", "HEAD"], { cwd: here, encoding: "utf8" }).trim();
  assert.ok(revision === sha || revision === sha + "-dirty");
  const scratch = join(here, "../../target");
  mkdirSync(scratch, { recursive: true });
  const dir = mkdtempSync(join(scratch, ".motion-test-"));
  try {
    const out = join(dir, "test module.mjs");
    const run = (...args) => execFileSync(process.execPath, [
      join(here, "build.mjs"), "--profiles", "husky,penguin", "--out", out, "--types", ...args,
    ], { cwd: dir, stdio: "pipe" });
    run(...(revision === sha ? ["--revision", sha] : []));
    const code = readFileSync(out, "utf8");
    assert.equal(code, buildMotion({ profiles: ["penguin", "husky"] }));
    const types = readFileSync(join(dir, "test module.d.mts"), "utf8");
    assert.equal(types, motionTypes(["penguin", "husky"]));
    assert.doesNotMatch(types, /stepTrail|stepHedgehog|stepScurry|stepLane|stepCrawl|stepHop/);
    assert.match(code, /MIT License/);
    assert.ok(!code.includes(here));
    assert.throws(() => run("--revision", "0".repeat(40)), /Expected Evani.Dev/);
    if (revision !== sha) {
      assert.throws(() => run("--revision", sha), /Expected Evani.Dev/);
      assert.throws(() => run("--revision", revision), /Expected Evani.Dev/);
    }
    assert.throws(() => run("--format", "inline"), /--types requires/);
    assert.deepEqual(readdirSync(dir).sort(), ["test module.d.mts", "test module.mjs"]);
    assert.equal(readFileSync(out, "utf8"), code);
    assert.equal(readFileSync(join(dir, "test module.d.mts"), "utf8"), types);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("penguin accelerates relative to moving ground and keeps vertical velocity", () => {
  const v = { x: 0.5, y: 7.6, z: -1 };
  const carry = { x: v.x, z: v.z }, wish = { x: 0.6, z: 0.8 };
  stepPenguin(v, wish, carry, snow, dt, true);
  close(Math.hypot(v.x - carry.x, v.z - carry.z), 46 * dt);
  for (let i = 0; i < 60; i++) stepPenguin(v, wish, carry, snow, dt, true, 0, 1);
  close(Math.hypot(v.x - carry.x, v.z - carry.z), 7.2 * 1.55);
  for (let i = 0; i < 60; i++) stepPenguin(v, zero, carry, snow, dt, true);
  assert.deepEqual(v, { ...carry, y: 7.6 });
  const normal = { x: 0.5, z: -0.25 };
  stepPenguin(v, zero, carry, snow, dt, true, 0.45, 0, normal);
  close(v.x - carry.x, 0.5 * 22 * 0.45 * 0.9 * dt);
  close(v.z - carry.z, -0.25 * 22 * 0.45 * 0.9 * dt);
  stepPenguin(v, zero, carry, snow, dt, false, 0.45, 0, normal);
  assert.deepEqual(v, { ...carry, y: 7.6 });
  const slow = { ...snow, run: 3.5, dash: 0 };
  for (let i = 0; i < 60; i++) stepPenguin(v, wish, carry, slow, dt, true, 0, 1);
  close(Math.hypot(v.x - carry.x, v.z - carry.z), slow.run);
  assert.deepEqual([0.3, 0.31, 3.6, 3.61].map(s => penguinGait(s, snow.run)), ["idle", "waddle", "waddle", "run"]);
});

test("husky matches the analytic response and preserves route impulses and chapter settings", () => {
  const r = { d: 0, v: 0, x: 0, vx: 0, air: true, dizzy: 0.25, boost: 1.2, h: 2 };
  const cfg = { steer: 12, grip: 3.1 };
  const target = 13.4 * 0.45 * 1.2;
  const distance = (speed, rate) => {
    const keep = Math.exp(-rate * dt);
    return dt * speed * (60 - keep * (1 - keep ** 60) / (1 - keep));
  };
  for (let n = 1; n <= 60; n++) stepHusky(r, -0.75, 13.4, dt, cfg);
  close(r.v, target * (1 - Math.exp(-7)));
  close(r.d, distance(target, 7));
  close(r.x, distance(-9, 3.1 * 0.6));
  assert.equal(r.h, 2);
  r.air = false;
  r.dizzy = r.boost = 0;
  r.vx += 1.25;
  const before = { ...r };
  stepHusky(r, 0, 9, dt, trail);
  close(r.vx, before.vx * Math.exp(-8 * dt));
  close(r.v, 9 + (before.v - 9) * Math.exp(-2.2 * dt));
  close(r.d - before.d, r.v * dt);
});

test("runner styles preserve lateral steering, stun response and zero-boost semantics", () => {
  for (const [step, key, brake, recovery] of [
    [stepHusky, "x", 0.45, 2.2], [stepTrail, "x", 0.4, 2.2], [stepHedgehog, "s", 0.35, 2.4],
  ]) {
    const r = { d: 0, v: 0, [key]: 0, ["v" + key]: 0, dizzy: 1, boost: 1 };
    step(r, 1, 8, dt, trail);
    close(r.v, 8 * brake * (1 - Math.exp(-7 * dt)));
    close(r[key], dt * trail.steer * (1 - Math.exp(-trail.grip * dt)));
    assert.equal(key === "x" ? r.s : r.x, undefined);
    r.dizzy = 0;
    r.boost = 0;
    const goal = step === stepHusky ? 8 : 0;
    const expected = goal + (r.v - goal) * Math.exp(-recovery * dt);
    step(r, 0, 8, dt, trail);
    close(r.v, expected);
  }
});

test("a setter can advance another character without changing the first result", () => {
  const a = { x: 1, d: 3, v: 5, vx: -0.5 };
  const b = { ...a };
  let distance = a.d;
  Object.defineProperty(b, "d", {
    get() { return distance; },
    set(value) {
      distance = value;
      stepHop({ up: 0, vy: 3 }, dt);
    },
  });
  stepHusky(a, 0.6, 12, dt, trail);
  stepHusky(b, 0.6, 12, dt, trail);
  assert.deepEqual({ ...b }, a);
});

test("scurry profile supports distinct ground pace and drag", () => {
  const m = { x: 0, z: 1, vx: 0, vz: 0, yaw: 1.1 };
  stepScurry(m, { x: 0, y: 0.5 }, dt);
  close(m.vz, -3.5 * (1 - Math.exp(-9 * dt)));
  close(m.z, 1 + m.vz * dt);
  for (let n = 0; n < 600; n++) stepScurry(m, { x: 1, y: 1 }, dt, 4.2, 11);
  close(Math.hypot(m.vx, m.vz), 4.2);
  close(m.vx, -m.vz);
  assert.equal(m.yaw, 1.1);
});

test("flight and swimming respect lane edges, hop lands once and coiling limits turns", () => {
  const lane = { x: 4, y: -2.4, vx: 3, vy: -1, hx: 4, hy: 2.4, snap: 8, agility: 9 };
  stepLane(lane, null, dt, false);
  assert.deepEqual([lane.x, lane.y, lane.vx, lane.vy], [4, -2.4, 0, 0]);
  lane.loop = 8;
  lane.vy = 0.5;
  stepLane(lane, { x: 1, y: -1 }, dt, true, true);
  assert.ok(lane.x > 4);
  assert.equal(lane.vy, 0.5);
  const body = { up: 0, vy: 3.4, grav: 14 };
  const impacts = Array.from({ length: 120 }, () => stepHop(body, dt)).filter(Boolean);
  assert.equal(impacts.length, 1);
  close(impacts[0], 29 * 14 / 60 - 3.4);
  assert.deepEqual([body.up, body.vy], [0, 0]);
  const snake = { a: 0, go: 1, speed: 4.6, turn: 4.6, hoop: 1, leap: 0 };
  close(stepCrawl(snake, -1, 1, dt), 4.6 * 1.6 * dt);
  close(snake.a, -4.6 * 0.58 * dt);
  const before = { ...snake };
  for (const bad of [NaN, 0, -1, Infinity]) {
    assert.equal(stepCrawl(snake, 1, 0, bad), 0);
    assert.deepEqual(snake, before);
  }
});

test("clock-driven trajectories agree across render rates, with one lazy instance and no memory growth", async t => {
  const { createFixedStep } = await load(buildClock());
  const inline = buildMotion({ profiles: ["husky"], format: "inline" });
  assert.doesNotMatch(inline, /<\/script/i);
  let count = 0, instance;
  const context = { atob, WebAssembly: { Module: WebAssembly.Module,
    Instance: class extends WebAssembly.Instance { constructor(module) { super(module); count++; instance = this; } } } };
  runInNewContext(inline, context);
  assert.equal(count, 0);
  assert.equal(context.EvaniMotion.revision, revision);
  assert.deepEqual(Object.keys(context.EvaniMotion), ["revision", "stepHusky"]);
  const route = (fps, step) => {
    const timer = createFixedStep();
    const r = { d: 0, v: 9, x: 0, vx: 0 };
    let tick = 0;
    for (let frame = 0; frame < 10 * fps; frame++) {
      const ticks = timer.advanceBy(1000 / fps);
      for (let n = 0; n < ticks; n++, tick++) {
        r.air = tick % 120 > 78;
        r.dizzy = +(tick % 400 < 30);
        step(r, tick % 96 < 48 ? 0.75 : -0.75, tick < 100 ? 7 : 12, timer.stepSeconds, trail);
      }
    }
    assert.equal(tick, 600);
    return r;
  };
  const normal = route(60, stepHusky);
  assert.deepEqual(route(30, context.EvaniMotion.stepHusky), normal);
  assert.deepEqual(route(120, context.EvaniMotion.stepHusky), normal);
  const memory = instance.exports.memory.buffer;
  const started = performance.now();
  for (let i = 0; i < 120000; i++) context.EvaniMotion.stepHusky(normal, i % 2 ? -1 : 1, 7, dt, trail);
  t.diagnostic("120,000 calls in " + (performance.now() - started).toFixed(1) + " ms, " + memory.byteLength + " bytes shared wasm memory");
  assert.ok(Number.isFinite(normal.x + normal.d));
  assert.equal(count, 1);
  assert.equal(instance.exports.memory.buffer, memory);
});
