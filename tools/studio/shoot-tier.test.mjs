// node --test tools/studio/shoot-tier.test.mjs (also run by `cargo test -p evani-xtask commons`).
// BUGS F-49 (the Evani.commons clean rebuild): `asset-shoot.mjs --tier high` wrote a key the engine never reads, so
// round pictures were drawn at the tier the engine's warm-up picked, and nothing recorded which.
import { test } from "node:test";
import assert from "node:assert/strict";
import vm from "node:vm";
import { readFileSync } from "node:fs";
import { tierScript, tierOf, tierRecord, tierProblem, TIER_KEY } from "./shoot-tier.mjs";

// A page's localStorage, as far as the engine uses it (evani-core web/mod.rs: getItem, setItem).
function page() {
  class Storage {
    #m = new Map();
    getItem(k) { return this.#m.has(String(k)) ? this.#m.get(String(k)) : null; }
    setItem(k, v) { this.#m.set(String(k), String(v)); }
    removeItem(k) { this.#m.delete(String(k)); }
    clear() { this.#m.clear(); }
    get length() { return this.#m.size; }
  }
  const localStorage = new Storage();
  return { Storage, localStorage };
}
const run = (tier, ctx) => { vm.runInNewContext(tierScript(tier), ctx); return ctx.localStorage; };

test("round-picture-records-the-real-tier: the engine's own key answers the tier asked for, whatever the game is called", () => {
  const ctx = page();
  ctx.localStorage.setItem("evani:proc-field:render.tier", "medium"); // a visit before this one
  ctx.localStorage.setItem("evani:proc-field:settings", "{}");
  const ls = run("high", ctx);
  assert.equal(ls.length, 0, "the page starts with nothing saved");
  // The key the engine reads (evani-core save.rs: `evani:<game>:` + quality.rs SAVED_TIER_KEY), for any game.
  for (const game of ["proc-field", "commons-render", "material-view", "scene-sunmoon-meadow"]) {
    assert.equal(ls.getItem(`evani:${game}:render.tier`), "high", game);
    assert.match(`evani:${game}:render.tier`, TIER_KEY);
  }
  // The key the older script wrote is not the engine's: it answers nothing, as nothing reads it.
  assert.equal(ls.getItem("evani:render.tier"), null);
  // Nothing else is invented.
  assert.equal(ls.getItem("evani:proc-field:settings"), null);
  assert.equal(ls.getItem("evani:proc-field:render.tierx"), null);
  assert.equal(ls.getItem("evani:a:b:render.tier"), null);
});

test("a tier the engine saves itself is the one it reads back (its warm-up's pick, a step down for memory)", () => {
  const ls = run("high", page());
  ls.setItem("evani:proc-field:render.tier", "low");
  assert.equal(ls.getItem("evani:proc-field:render.tier"), "low");
  assert.equal(ls.getItem("evani:other-game:render.tier"), "high");
});

test("the injected source is harmless where there is no storage, and takes only a tier id", () => {
  assert.doesNotThrow(() => vm.runInNewContext(tierScript("ultra"), {}));
  for (const bad of ["", "High", "high';alert(1)//", "a b", "x".repeat(40)]) assert.throws(() => tierScript(bad), /not a tier id/, bad);
});

test("round-picture-records-the-real-tier: a shot records the tier the engine says it drew, never the one asked for", () => {
  // The ready report of a build that names its tier (the proof game's kit: readyState().notes.tier).
  const medium = { ready: true, notes: { staging: "sweep", tier: "medium" } };
  assert.equal(tierOf(medium), "medium");
  assert.deepEqual(tierRecord("high", medium), { tier: "medium", tier_asked: "high" });
  assert.equal(tierProblem(tierRecord("high", medium)), "drawn at the medium tier, not the high tier it was asked for");
  const high = { ready: true, notes: { tier: "high" } };
  assert.deepEqual(tierRecord("high", high), { tier: "high", tier_asked: "high" });
  assert.equal(tierProblem(tierRecord("high", high)), null);
  // A build that says no tier: recorded as unknown (null), never as the tier asked for.
  for (const none of [null, undefined, {}, { notes: {} }, { notes: { tier: "" } }, { notes: { tier: 3 } }]) {
    assert.deepEqual(tierRecord("high", none), { tier: null, tier_asked: "high" });
    assert.equal(tierProblem(tierRecord("high", none)), null);
  }
});

test("round-picture-records-the-real-tier: the shot scripts use it (no script writes the key nothing reads)", () => {
  const src = (f) => readFileSync(new URL(f, import.meta.url), "utf8");
  for (const f of ["./asset-shoot.mjs", "../procedural/parity.mjs"]) {
    const s = src(f);
    assert.ok(!s.includes("'evani:render.tier'"), `${f} still writes evani:render.tier, a key the engine never reads`);
    assert.ok(/import \{[^}]*\btierScript\b[^}]*\} from "[./a-z]*shoot-tier\.mjs"/.test(s) && s.includes("tierScript("), `${f} must set the tier with shoot-tier.mjs`);
  }
  const shoot = src("./asset-shoot.mjs");
  // Each shot's record (shot-state.json) and the --stats file carry { tier, tier_asked }; a wrong tier ends the run.
  assert.ok(shoot.includes("tierRecord(") && shoot.includes("tierProblem("), "asset-shoot.mjs must record each shot's tier and refuse a wrong one");
  assert.ok(/TIER_EXIT = 9\b/.test(shoot), "a picture at another tier than asked ends the run with exit 9");
});
