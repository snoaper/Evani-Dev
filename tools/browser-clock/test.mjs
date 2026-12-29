import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { runInNewContext } from "node:vm";
import { buildClock } from "./build.mjs";

const here = fileURLToPath(new URL("./", import.meta.url));
const esm = buildClock();
const { createFixedStep, revision } = await import("data:text/javascript;base64," + Buffer.from(esm).toString("base64"));

test("independent 60 and 120 Hz clocks return integer tick counts", () => {
  const slow = createFixedStep();
  const fast = createFixedStep({ hz: 120, maxSteps: 30 });
  assert.equal(slow.hz, 60);
  assert.equal(slow.maxSteps, 6);
  assert.equal(slow.stepMs, 1000 / 60);
  assert.equal(fast.stepSeconds, 1 / 120);
  assert.equal(slow.advanceBy(8), 0);
  assert.ok(Math.abs(slow.alpha - 0.48) < 1e-6);
  assert.equal(fast.advanceBy(125), 15);
  assert.equal(slow.advanceBy(10), 1);
  assert.deepEqual(slow.stats, { frames: 2, ticks: 1, droppedFrames: 0, resets: 0 });
  const before = fast.stats;
  for (let i = 0; i < 12000; i++) fast.advanceBy(1000 / 120);
  assert.equal(before.ticks, 15);
  assert.equal(fast.stats.ticks, 12015);
  assert.equal(slow.stats.frames, 2);
});

test("exact 100 ms boundaries consume six ticks at 60 Hz and twelve at 120 Hz", () => {
  const c = createFixedStep();
  assert.equal(c.advanceBy(100), 6);
  assert.equal(c.alpha, 0);
  assert.equal(c.droppedTime, false);
  assert.equal(c.advanceBy(100 - 1e-10), 5);
  assert.equal(c.advanceBy(0), 0);
  assert.equal(c.advanceBy(1e-10), 1);
  const fast = createFixedStep({ hz: 120, maxSteps: 12 });
  assert.equal(fast.advanceTo(2000), 0);
  assert.equal(fast.advanceTo(2100), 12);
  assert.equal(fast.alpha, 0);
  assert.equal(fast.droppedTime, false);
  const capped = createFixedStep({ maxSteps: 5 });
  assert.equal(capped.advanceBy(100), 5);
  assert.equal(capped.droppedTime, true);
  assert.equal(capped.alpha, 0);
  assert.equal(capped.advanceBy(105), 5);
  assert.ok(Math.abs(capped.alpha - 0.3) < 1e-6);
});

test("absolute timestamps prime, ignore backwards movement and forget hidden time", () => {
  const c = createFixedStep();
  assert.equal(c.advanceTo(123), 0);
  assert.equal(c.advanceTo(131), 0);
  for (const t of [NaN, Infinity, -Infinity, -1, 0, 125, "998", null, undefined]) {
    assert.equal(c.advanceTo(t), 0);
  }
  assert.equal(c.advanceTo(141), 1);
  c.reset();
  assert.equal(c.alpha, 0);
  assert.equal(c.advanceTo(60_000), 0);
  assert.equal(c.advanceTo(60_016), 0);
  assert.equal(c.advanceTo(60_017), 1);
  assert.equal(c.stats.resets, 1);
  assert.equal(c.stats.ticks, 2);
});

test("switching advance methods requires reset and rejected calls leave the clock untouched", () => {
  const c = createFixedStep();
  c.advanceBy(8);
  assert.throws(() => c.advanceTo(100), /reset/);
  assert.equal(c.advanceBy(9), 1);
  c.reset();
  assert.equal(c.advanceTo(101), 0);
  assert.throws(() => c.advanceBy(20), /reset/);
  assert.equal(c.advanceTo(118), 1);
  c.reset();
  assert.equal(c.advanceBy(17), 1);
  assert.deepEqual(c.stats, { frames: 5, ticks: 3, droppedFrames: 0, resets: 2 });
});

test("Evani FrameStats keeps 64 samples across resets and ignores invalid timings", () => {
  const c = createFixedStep();
  assert.equal(c.recordFrame(NaN, 0), 0);
  assert.equal(c.recordFrame(16, 4), 62.5);
  c.reset();
  assert.equal(c.recordFrame(24, 0), 50);
  for (const value of [Infinity, -Infinity, NaN, -1, null, "5", undefined, Number.MAX_VALUE]) {
    assert.equal(c.recordFrame(value, 1), 50);
    assert.equal(c.recordFrame(8, value), 50);
  }
  assert.equal(c.recordFrame(0, 1), 50);
  assert.equal(c.recordFrame(Number.MIN_VALUE, 1), 50);
  for (let i = 0; i < 62; i++) c.recordFrame(10, 2);
  assert.ok(Math.abs(c.recordFrame(10, 2) - 64000 / (24 + 63 * 10)) < 1e-4);
  assert.equal(c.recordFrame(10, 2), 100);
  assert.equal(createFixedStep().recordFrame(20, 1), 50);
  assert.deepEqual(c.stats, { frames: 0, ticks: 0, droppedFrames: 0, resets: 1 });
});

test("long stalls drop excess time and reset clears the last plan", () => {
  const c = createFixedStep({ maxSteps: 3 });
  assert.equal(c.advanceBy(200), 3);
  assert.equal(c.droppedTime, true);
  assert.ok(c.alpha >= 0 && c.alpha < 1);
  assert.equal(c.advanceBy(0), 0);
  assert.equal(c.droppedTime, false);
  assert.equal(c.advanceBy(1e9), 3);
  c.reset();
  assert.equal(c.droppedTime, false);
  assert.deepEqual(c.stats, { frames: 3, ticks: 6, droppedFrames: 2, resets: 1 });
  const capped = createFixedStep({ hz: 120, maxSteps: 60 });
  assert.ok(capped.advanceBy(1e9) <= 30); // The engine also caps input at 250 ms.
  assert.equal(capped.droppedTime, true);
});

test("invalid configuration throws before wasm integer coercion, bad deltas consume no time", () => {
  for (const value of [0, -1, 60.5, NaN, Infinity, 65536, "60", null]) {
    assert.throws(() => createFixedStep({ hz: value }), RangeError);
    assert.throws(() => createFixedStep({ maxSteps: value }), RangeError);
  }
  const c = createFixedStep();
  c.advanceBy(8);
  for (const value of [-15, NaN, Infinity, "30", null, undefined]) assert.equal(c.advanceBy(value), 0);
  assert.equal(c.advanceBy(9), 1);
});

test("inline runs without network, module loader or DOM and agrees with ESM", () => {
  const inline = buildClock({ format: "inline" });
  assert.doesNotMatch(inline, /<\/script/i);
  const context = { atob };
  runInNewContext(inline, context);
  assert.equal(context.EvaniClock.revision, revision);
  const a = context.EvaniClock.createFixedStep();
  const b = createFixedStep();
  for (const ms of [0, 8, 16.8, 17, 40, 110, 4000, NaN, 17]) {
    assert.equal(a.advanceBy(ms), b.advanceBy(ms));
    assert.equal(a.recordFrame(ms, 1), b.recordFrame(ms, 1));
    assert.equal(a.alpha, b.alpha);
    assert.equal(a.droppedTime, b.droppedTime);
  }
  assert.equal(a.stats.ticks, b.stats.ticks);
});

test("CLI emits deterministic, licensed modules and refuses a wrong pin without replacing output", () => {
  const sha = execFileSync("git", ["rev-parse", "HEAD"], { cwd: here, encoding: "utf8" }).trim();
  assert.ok(revision === sha || revision === sha + "-dirty");
  assert.ok(esm.includes(readFileSync(join(here, "../../LICENSE"), "utf8").trim()));
  assert.ok(!esm.includes(here));
  assert.throws(() => buildClock({ format: "unknown" }), RangeError);
  const dir = mkdtempSync(join(here, ".test-"));
  try {
    const out = join(dir, "test module.mjs");
    const run = (...args) => execFileSync(process.execPath, [
      join(here, "build.mjs"), "--out", out, "--types", ...args,
    ], { cwd: dir, stdio: "pipe" });
    run(...(revision === sha ? ["--revision", sha] : []));
    assert.equal(readFileSync(out, "utf8"), esm);
    assert.deepEqual(readdirSync(dir).sort(), ["test module.d.mts", "test module.mjs"]);
    assert.throws(() => run("--revision", "0".repeat(40)), /Expected Evani.Dev/);
    assert.equal(readFileSync(out, "utf8"), esm);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
