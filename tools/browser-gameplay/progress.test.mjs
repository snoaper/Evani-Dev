import assert from "node:assert/strict";
import { test } from "node:test";
import { createPickupBank, mergeBest, mergeSave, readBest } from "./progress.mjs";

const reload = value => JSON.parse(JSON.stringify(value));

test("a historical 121 and an earned 105 each survive settings changes, reloads and a lower run", () => {
  const options = { field: "drops" };
  for (const drops of [121, 105]) {
    const before = { version: 1, unlocked: 25, best: { 25: { drops, time: 87, falls: 120 } } };
    const off = reload(mergeSave(reload(before), { voice: false }, options));
    assert.equal(off.voice, false);
    const lower = mergeSave(off, {
      unlocked: 18, best: { 25: { drops: 98, total: 105, time: 91, falls: 1 } },
    }, options);
    const on = reload(mergeSave(lower, { voice: true }, options));
    assert.deepEqual(on.best[25], { drops, time: 87, falls: 1 });
    assert.equal(on.unlocked, 25);
    assert.equal(on.voice, true);
    assert.equal(before.best[25].falls, 120);
  }
});

test("counts use safe integers without 99, 999 or signed 32-bit cutoffs", () => {
  for (const [field, n] of [["drops", 150], ["letters", 157], ["flowers", 0],
    ["leaves", 2 ** 32 + 1], ["treats", Number.MAX_SAFE_INTEGER]]) {
    const entry = { [field]: n, falls: 120, time: 30.7 };
    assert.deepEqual(readBest(reload(entry), field), entry);
  }
  for (const score of [undefined, null, false, "105", -1, 3.2, Infinity, NaN, 2 ** 53]) {
    assert.equal(readBest({ score }), null);
    assert.deepEqual(mergeBest({ score: 105, time: 10 }, { score, time: 0 }), { score: 105, time: 10 });
  }
  assert.equal(readBest(Object.create({ score: 10 })), null);
  assert.equal(readBest([]), null);
  assert.equal(mergeBest(null, { time: 1 }), null);
});

test("damaged auxiliary metrics never become a zero time or a free perfect run", () => {
  for (const bad of [-1, NaN, Infinity, false, null, "0"]) {
    assert.deepEqual(readBest({ score: 131, time: bad, falls: bad }), { score: 131 });
  }
  assert.deepEqual(readBest({ score: 0, time: 0, falls: 0, total: 0 }),
    { score: 0, time: 0, falls: 0, total: 0 });
  assert.deepEqual(readBest({ score: 153, time: 15.6, falls: 0.5 }), { score: 153, time: 15.6 });
  assert.deepEqual(mergeBest({ score: 15, time: null }, { score: 5, time: 9, falls: 4 }),
    { score: 15, time: 9, falls: 4 });
  for (const total of [0, 104, 105.1, "105", -1, Infinity, NaN]) {
    assert.equal(readBest({ score: 105, total }), null);
  }
});

test("the leading run keeps its own total when level sizes change", () => {
  const previous = { score: 120, total: 130, falls: 6, time: 70 };
  const faster = { score: 99, total: 105, falls: 9, time: 52 };
  const best = mergeBest(previous, faster);
  assert.deepEqual(best, { score: 120, total: 130, falls: 6, time: 52 });
  assert.deepEqual(mergeBest(best, { score: 120, total: 150, falls: 3 }),
    { score: 120, total: 130, falls: 3, time: 52 });
  assert.deepEqual(mergeBest(best, { score: 157 }), { score: 157, falls: 6, time: 52 });
  assert.deepEqual(mergeBest({ score: 121 }, { score: 121, total: 129 }), { score: 121, total: 129 });
  assert.deepEqual(mergeBest(best, best), best);
});

test("partial saves preserve unfamiliar settings, style variants and other chapters", () => {
  const stored = {
    version: 4, open: 12, last: 12, voice: true,
    settings: { style: { name: "leaf", contrast: 2 }, bindings: [{ tap: "hop" }] },
    styles: { unknown: { themes: ["dawn", "sky"] } },
    best: { 1: { letters: 130, time: 9, badge: { old: true } }, 9: { letters: 77 } },
  };
  const patch = {
    open: 3, last: 2, voice: false, settings: { style: { contrast: 3 } },
    best: { 1: { letters: 75, time: 8, badge: { new: true } }, 5: { letters: 90 } },
  };
  const a = reload(stored), b = reload(patch);
  const result = mergeSave(stored, patch, { field: "letters", unlockField: "open" });
  assert.deepEqual(result, {
    ...a, last: 2, voice: false,
    settings: { style: { name: "leaf", contrast: 3 }, bindings: [{ tap: "hop" }] },
    best: {
      1: { letters: 130, time: 8, badge: { old: true, new: true } },
      9: { letters: 77 }, 5: { letters: 90 },
    },
  });
  result.styles.unknown.themes.push("storm");
  result.settings.bindings[0].tap = "roll";
  result.best[1].badge.new = false;
  assert.deepEqual(stored, a);
  assert.deepEqual(patch, b);
});

test("malformed patches do not replace the score table or advance unlocks", () => {
  const stored = { unlocked: 3, best: { 1: { score: 111 } } };
  for (const unlocked of [-2, 3.5, "99", NaN, null, Infinity, 2 ** 53]) {
    assert.deepEqual(mergeSave(stored, { unlocked, best: [] }), stored);
  }
  assert.deepEqual(mergeSave(stored, { best: { 1: null, 2: { score: "2" } } }), stored);
  assert.deepEqual(mergeSave(null, { unlocked: -1, best: { 1: { score: 120 } } }),
    { best: { 1: { score: 120 } } });
  assert.deepEqual(mergeSave({ unlocked: "on" }, { unlocked: false }, { unlockField: null }),
    { unlocked: false });
  assert.deepEqual(mergeSave(stored, null), stored);
});

test("untrusted save keys cannot write through prototypes, including inside arrays", () => {
  const input = JSON.parse(`{
    "__proto__":{"polluted":true},"constructor":{"prototype":{"polluted":true}},
    "settings":{"style":"copper","__proto__":{"polluted":true}},
    "list":[{"prototype":{"polluted":true},"name":"ok"}],
    "best":{"__proto__":{"score":4},"constructor":{"score":2},"prototype":{"score":1},
      "toString":{"score":3},"safe":{"score":7,"__proto__":{"polluted":true}}}
  }`);
  for (const output of [mergeSave(input, {}), mergeSave({}, input)]) {
    assert.deepEqual(output, {
      settings: { style: "copper" }, list: [{ name: "ok" }],
      best: { toString: { score: 3 }, safe: { score: 7 } },
    });
    assert.equal(Object.getPrototypeOf(output.best), Object.prototype);
    assert.equal(Object.prototype.polluted, undefined);
  }
  for (const field of ["__proto__", "prototype", "constructor", "", "  ", 42]) {
    assert.throws(() => mergeSave({}, {}, { field }), TypeError);
    assert.throws(() => mergeSave({}, {}, { unlockField: field }), TypeError);
  }
  for (const field of ["total", "time", "falls"]) assert.throws(() => readBest({}, field), TypeError);
  assert.throws(() => mergeSave({}, {}, { unlockField: "best" }), TypeError);
});

test("a repeated call, collision or timeout credits the same action once", () => {
  const bank = createPickupBank(), effects = [];
  for (const key of [undefined, null, false, -1, 2.1, NaN, Infinity, 2 ** 53, "", " ", {}, []]) {
    assert.equal(bank.collect(key), false);
    assert.equal(bank.checkpoint(key), false);
  }
  for (const key of [0, 0, "call:2:1", "call:2:1", "call:2:2", "call:2:2"]) {
    if (bank.collect(key)) effects.push(key);
  }
  assert.deepEqual(effects, [0, "call:2:1", "call:2:2"]);
  assert.equal(bank.size, 3);
  assert.deepEqual([...bank], effects);
  assert.equal(createPickupBank().size, 0);
});

test("five retries restore the same location and exact pickup IDs, with no catch-up award", () => {
  const bank = createPickupBank();
  assert.equal(bank.restore(), undefined);
  assert.equal(bank.checkpoint("start"), true);
  for (let i = 1; i <= 19; i++) bank.collect("note:" + i);
  const state = { distance: 439.43, ride: { lane: 1, hops: 4 }, missed: ["note:0"] };
  const expected = reload(state);
  assert.equal(bank.checkpoint("ride", state), true);
  state.ride.lane = 0;
  for (let retry = 0; retry < 5; retry++) {
    assert.equal(bank.collect("note:19"), false);
    assert.equal(bank.collect("note:20"), true);
    assert.equal(bank.checkpoint("ride", { distance: 480 }), false);
    assert.equal(bank.checkpoint("start"), false);
    const restored = bank.restore();
    assert.deepEqual(restored, expected);
    restored.missed.length = 0;
    assert.equal(bank.size, 19);
    assert.equal(bank.has("note:0"), false);
    assert.equal(bank.has("note:20"), false);
  }
});

test("keep commits only an earned pickup and ignores arbitrary counts in scene data", () => {
  const bank = createPickupBank();
  bank.collect("start");
  assert.equal(bank.keep("start"), false);
  assert.equal(bank.checkpoint(0, { count: 999, pickups: ["missed"] }), true);
  assert.equal(bank.keep("missed"), false);
  bank.collect("bonus");
  bank.collect("temporary");
  assert.equal(bank.keep("bonus"), true);
  assert.equal(bank.keep("bonus"), false);
  bank.restore();
  assert.deepEqual([...bank], ["start", "bonus"]);
  assert.equal(bank.collect("bonus"), false);
  assert.equal(bank.keep("temporary"), false);
  assert.equal(bank.checkpoint(1), true);
  assert.equal(bank.collect("temporary"), true);
  bank.restore();
  assert.deepEqual([...bank], ["start", "bonus"]);
});

test("a failed scene snapshot neither consumes the marker nor replaces the old bank", () => {
  const bank = createPickupBank();
  bank.checkpoint(0, { lane: 2 });
  bank.collect("a");
  assert.throws(() => bank.checkpoint(1, { draw() {} }), { name: "DataCloneError" });
  assert.deepEqual(bank.restore(), { lane: 2 });
  assert.equal(bank.size, 0);
  assert.equal(bank.checkpoint(1, { lane: 4 }), true);
});

test("a repeated finish or an old settings update cannot lower the best or unlock free levels", () => {
  const fresh = mergeSave({}, {
    settings: { color: "jade", slots: [1, 2] }, unlocked: 7, best: { 8: { score: 153 } },
  });
  const changes = { settings: { slots: [3] }, best: { 8: { score: 153, time: 33 } } };
  const once = mergeSave(fresh, changes);
  assert.deepEqual(mergeSave(once, changes), once);
  assert.deepEqual(once.settings, { color: "jade", slots: [3] });
  assert.equal(once.unlocked, 7);
  assert.deepEqual(mergeSave(once, { best: null }), once);
  assert.deepEqual(mergeSave(once, { best: { 8: { score: 99 } }, unlocked: 1 }), once);
  const missing = mergeSave({}, { best: { 8: { score: 153 } } });
  assert.equal(Object.hasOwn(missing, "unlocked"), false);
});

test("a group can pay several real pickups while leaving unvisited IDs uncredited", () => {
  const bank = createPickupBank();
  const items = ["left:1", "left:2", "right:1", "right:2"];
  for (const key of [items[0], items[2], items[0]]) bank.collect(key);
  assert.equal(bank.size, 2);
  bank.checkpoint("landing", { distance: 15 });
  bank.collect(items[3]);
  bank.restore();
  assert.deepEqual(items.map(key => bank.has(key)), [true, false, true, false]);
  assert.equal(bank.checkpoint("landing"), false);
  assert.equal(bank.collect(items[0]), false);
  assert.equal(bank.collect(items[3]), true);
  assert.equal(bank.size, 3);
});
