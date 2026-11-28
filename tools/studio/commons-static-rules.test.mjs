// node --test tools/studio/commons-static-rules.test.mjs (also run by `cargo test -p evani-xtask
// preflight_equals_server_static_rules`).
// The static rules Evani.app keeps for an Evani.commons package (commons-static-rules.json: triangle budgets, which
// kind an asset gets, the params a version may carry, the scene set-up's ranges and sizes, the painted-light floor),
// held to (1) the studio tools' own copies and (2) Evani.App's real code whenever its checkout is on this PC
// (read-only; skipped, and said so, elsewhere). The packer's mirror is held to the same file by the Rust test.
// BUGS F-46: a round the build's preflight passes is never refused by the website on one of these. No browser, no GPU.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, existsSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { MIN_LIGHT_SWAP, swapProblem } from "./asset-pair-check.mjs";
import { readSceneSetup } from "./scene-setup.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const F = JSON.parse(readFileSync(join(here, "commons-static-rules.json"), "utf8"));
const many = (n) => Object.fromEntries(Array.from({ length: n }, (_, i) => ["kit.rocks_pebbles.p" + i, i]));

test("the fixture is whole", () => {
  assert.deepEqual(Object.keys(F.budgets.table).sort(), ["landscape", "object", "sky-water"]);
  for (const row of Object.values(F.budgets.table)) assert.equal(row.length, F.budgets.tiers.length);
  assert.ok(F.budgets.kinds.length >= 400 && F.params.cases.length >= 35 && F.setup.sizes.length >= 20);
  assert.ok(F.params.cases.some((c) => c.ok) && F.params.cases.some((c) => !c.ok));
  assert.equal(Object.keys(F.setup.ranges).length, 18);
});

test("the pair check's painted-light floor is the website's", () => {
  assert.equal(MIN_LIGHT_SWAP, F.light.min_light_swap);
  // The website refuses under the floor, never at it (`lightSwap < MIN_LIGHT_SWAP`).
  assert.equal(swapProblem(F.light.min_light_swap), null);
  assert.match(swapProblem(F.light.min_light_swap - 0.001), /light is painted on/);
});

test("the shoot tool takes and refuses the same shot sizes", () => {
  assert.equal(readSceneSetup(F.setup.base), null, "the base set-up is a good one");
  for (const c of F.setup.sizes) assert.equal(readSceneSetup({ ...F.setup.base, size: c.size })?.field ?? null, c.ok ? null : "size", `size "${c.size}"`);
});

// Evani.App's own code on the same cases, when its checkout is on this PC (read-only; skipped elsewhere).
const APP = process.env.EVANI_APP_DIR || join(here, "..", "..", "..", "claude-code-desktop");
const PROTOCOL = join(APP, "platform/protocol/commons.ts");
test("every number and verdict is Evani.App's own", { skip: !existsSync(PROTOCOL) && "Evani.App's checkout isn't here (EVANI_APP_DIR names it)" }, async () => {
  const P = await import(pathToFileURL(PROTOCOL).href);
  const tiers = [...P.QUALITY_TIERS];
  assert.deepEqual(F.budgets.tiers, tiers);
  assert.equal(F.budgets.render_tier, P.COMMONS_RENDER_TIER);
  assert.equal(F.budgets.flat, P.MAX_TRIANGLES);
  assert.deepEqual(F.budgets.table, Object.fromEntries(Object.entries(P.TRIANGLE_BUDGETS).map(([k, t]) => [k, tiers.map((x) => t[x])])));
  assert.deepEqual(F.budgets.labels, { ...P.BUDGET_KIND_LABELS });
  for (const [refClass, category, asset, kind] of F.budgets.kinds) assert.equal(P.budgetKindOf({ refClass, category, asset }), kind, `${refClass} / ${category} / ${asset}`);
  // The refusal's own edge: one over the limit is refused, the limit itself is taken.
  for (const [kind, row] of Object.entries(F.budgets.table)) {
    const limit = row[tiers.indexOf(F.budgets.render_tier)];
    assert.equal(P.triangleProblem(limit, { kind, tier: F.budgets.render_tier }), null, kind);
    assert.ok(P.triangleProblem(limit + 1, { kind, tier: F.budgets.render_tier }), kind);
  }
  assert.equal(F.light.min_light_swap, P.MIN_LIGHT_SWAP);
  assert.equal(F.setup.version, P.SCENE_SETUP_VERSION);
  assert.deepEqual(F.setup.ranges, JSON.parse(JSON.stringify(P.SETUP_RANGES)));
  assert.deepEqual(F.setup.backdrops, [...P.SETUP_BACKDROPS]);
  assert.deepEqual(F.setup.views, [...P.SETUP_VIEWS]);
  assert.notEqual(typeof P.readSceneSetup(F.setup.base), "string", "the base set-up is a good one");
  for (const c of F.setup.sizes) assert.equal(P.setupSizeProblem(c.size) === null, c.ok, `size "${c.size}"`);
  for (const c of F.params.cases) assert.equal(P.paramsProblem(c.params) === null, c.ok, c.name);
  for (const c of F.params.counts) assert.equal(P.paramsProblem(many(c.count)) === null, c.ok, c.name);
  assert.equal(P.paramsProblem(many(F.params.max)), null);
  assert.ok(P.paramsProblem(many(F.params.max + 1)));
});
