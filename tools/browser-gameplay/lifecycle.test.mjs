import test from "node:test";
import assert from "node:assert/strict";
import { createLifecycle } from "./lifecycle.mjs";

function deferred() {
  let resolve, reject;
  const promise = new Promise((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
}

test("restarting the same key aborts the old scope and releases even a late resource", async () => {
  const events = [];
  const slow = deferred();
  const life = createLifecycle({ onReady: value => events.push("ready " + value) });
  let old;
  const first = life.start(1, async scope => {
    old = scope;
    scope.signal.addEventListener("abort", () => events.push("abort " + scope.current));
    const value = scope.own(await slow.promise, v => events.push("release " + v));
    if (scope.current) events.push("staged " + value);
    return value;
  });
  const next = life.start(1, () => "second");
  assert.equal(await first, false);
  assert.equal(await next, true);
  assert.equal(old.signal.aborted, true);
  assert.equal(life.key, 1);
  slow.resolve("first");
  await slow.promise;
  assert.deepEqual(events, ["abort false", "ready second", "release first"]);
  assert.equal(life.state, "playing");
});

test("pause across load holds the first publication, then pauses and resumes only once", async () => {
  const events = [];
  const slow = deferred();
  const life = createLifecycle({
    onReady: (v, s) => events.push([v, s.current, life.state]),
    onPause: v => events.push([v, life.state]),
    onResume: v => events.push([v, life.state]),
  });
  assert.equal(life.state, "idle");
  assert.equal(life.pause(), false);
  const started = life.start(2, () => slow.promise);
  assert.equal(life.state, "loading");
  assert.equal(life.pause(), true);
  assert.equal(life.pause(), false);
  slow.resolve(42);
  await slow.promise;
  assert.equal(life.state, "paused");
  assert.deepEqual(events, []);
  assert.equal(life.resume(), true);
  assert.equal(await started, true);
  assert.equal(life.resume(), false);
  life.pause();
  life.resume();
  assert.deepEqual(events, [[42, true, "playing"], [42, "paused"], [42, "playing"]]);
});

test("resuming before completion or restarting while paused never publishes the old scene", async () => {
  const calls = [];
  const life = createLifecycle({ onReady: v => calls.push(v), onResume: () => calls.push("resume") });
  const slow = deferred();
  const first = life.start("slow", () => slow.promise);
  life.pause();
  life.resume();
  assert.equal(life.state, "loading");
  life.pause();
  slow.resolve("old");
  await slow.promise;
  assert.equal(await life.start("next", () => "new"), true);
  assert.equal(await first, false);
  assert.deepEqual(calls, ["new"]);
});

test("cancel settles blocked work, ignores late failures and stays reusable", async () => {
  const events = [];
  const life = createLifecycle({ onExit: () => events.push("exit"), onError: () => events.push("error") });
  const blocked = deferred();
  const first = life.start(1, s => {
    s.own("partial", v => events.push(v));
    return blocked.promise;
  });
  life.pause();
  assert.equal(life.cancel(), true);
  assert.equal(life.cancel(), false);
  assert.equal(await first, false);
  assert.equal(life.key, undefined);
  assert.equal(await life.start(2, () => undefined), true);
  blocked.reject(new Error("late"));
  await Promise.resolve();
  assert.equal(life.state, "playing");
  assert.deepEqual(events, ["partial"]);
});

test("destroy detaches the published scene before releasing resources in reverse order", async () => {
  const events = [];
  const life = createLifecycle({
    onExit: (value, scope, reason) => events.push([value, scope.current, scope.signal.aborted, reason]),
  });
  await life.start(3, s => {
    s.own(1, v => events.push(v));
    return s.own(2, v => events.push(v));
  });
  life.pause();
  assert.equal(life.destroy(), true);
  assert.equal(life.destroy(), false);
  assert.equal(life.resume(), false);
  assert.equal(life.state, "destroyed");
  assert.throws(() => life.start(4, () => 4), /destroyed/);
  assert.deepEqual(events, [[2, false, true, "destroy"], 2, 1]);
});

test("errors unwind failed stages and partial mounts, including failed disposers", async () => {
  const events = [];
  const life = createLifecycle({
    onReady() { throw new Error("mount"); },
    onExit: (v, s, reason) => events.push(reason),
    onError: (error, scope) => events.push([scope.key, error.errors?.map(e => e.message) ?? error.message]),
  });
  assert.equal(await life.start("fail", () => { throw new Error("load"); }), false);
  assert.equal(await life.start("bad", s => {
    s.own(1, v => events.push(v));
    s.own(2, () => { throw new Error("dispose"); });
  }), false);
  assert.equal(life.state, "idle");
  assert.deepEqual(events, [["fail", "load"], "error", 1, ["bad", ["mount", "dispose"]]]);
});

test("without an error hook an active failure rejects start or throws on the calling stack", async () => {
  const life = createLifecycle({ onPause() { throw new Error("pause"); } });
  await assert.rejects(life.start(1, async () => { throw new Error("stage"); }), /stage/);
  await life.start(2, () => 2);
  assert.throws(() => life.pause(), /pause/);
  assert.equal(life.state, "idle");
  assert.throws(() => createLifecycle({ onExit: false }), TypeError);
  assert.throws(() => life.start(1, null), TypeError);
});

test("navigation inside abort and ready callbacks takes precedence over an earlier start", async () => {
  let nested;
  const events = [];
  const life = createLifecycle({
    onReady(value) {
      events.push(value);
      if (value === "close") life.cancel();
    },
  });
  await life.start("first", scope => {
    scope.signal.addEventListener("abort", () => { nested = life.start("third", () => "third"); });
    return "first";
  });
  assert.equal(await life.start("second", () => { events.push("stale load"); }), false);
  assert.equal(await nested, true);
  assert.equal(life.key, "third");
  assert.equal(await life.start("close", () => "close"), false);
  assert.equal(life.state, "idle");
  assert.deepEqual(events, ["first", "third", "close"]);
});
