// Tests for commons-text-limits.mjs, and the catalogue guard behind it: every reference prompt the tab can make from the engine's
// catalogue (catalog/procedural/ref_classes.json + library.json, through the tab's own refclass.js and as1.js refPrompt), in every
// style the tab offers, fits Evani.app's 40 to 1500 plain-text limit. Ground mist (column 205) was refused at 1,503 characters on
// 2026-12-03 and its column landed on the owner's Attention list. Run by `cargo xtask check` (commons_tests.rs) with node --test.
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import vm from "node:vm";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { promptProblems, referencesProblems, PROMPT_MAX, LEARNED_MAX } from "./commons-text-limits.mjs";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, "..", "..");
const TAB = path.join(ROOT, "tools", "evani-commons-tab");
const TOOL = path.join(HERE, "commons-text-limits.mjs");
const rd = rel => fs.readFileSync(path.join(ROOT, rel), "utf8");

test("a prompt of 40 to 1500 plain characters passes; shorter, longer, multi-line or Markdown is refused", () => {
  assert.deepEqual(promptProblems("x".repeat(40)), []);
  assert.deepEqual(promptProblems("x".repeat(PROMPT_MAX)), []);
  assert.match(promptProblems("x".repeat(PROMPT_MAX + 3)).join(), /1503 characters.*40 to 1500/);
  assert.match(promptProblems("too short").join(), /9 characters/);
  assert.match(promptProblems("a".repeat(50) + "\n" + "b".repeat(50)).join(), /line break/);
  assert.match(promptProblems("**Photo** of a rock, shown alone on a plain grey floor, soft light").join(), /Markdown/);
  assert.deepEqual(promptProblems("é".repeat(PROMPT_MAX)), [], "characters are counted, not bytes");
});

test("references.json: each learned is one line of at most 240 characters, numbered from 1 as Evani.App's refusal is", () => {
  const ok = { name: "A", link: "https://example.org", learned: "Short and plain." };
  assert.deepEqual(referencesProblems([ok, ok]), []);
  assert.deepEqual(referencesProblems([ok, { ...ok, learned: "x".repeat(LEARNED_MAX) }]), []);
  const long = referencesProblems([ok, { ...ok, learned: "x".repeat(LEARNED_MAX + 1) }]);
  assert.equal(long.length, 1);
  assert.match(long[0], /^reference 2 in references\.json: learned is 241 characters/);
  assert.match(referencesProblems([{ ...ok, learned: "one\ntwo" }])[0], /^reference 1 .*line break/);
  assert.match(referencesProblems([{ name: "A", link: "x" }])[0], /^reference 1 .*missing/);
  assert.match(referencesProblems({ references: [] })[0], /not a list/);
});

test("the command line exits 0 on a clean file, 1 with one line per problem, 2 on an unreadable one", () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "text-limits-"));
  try {
    const good = path.join(dir, "good.json"), bad = path.join(dir, "bad.json"), junk = path.join(dir, "junk.json");
    fs.writeFileSync(good, JSON.stringify([{ name: "A", link: "x", learned: "fine" }]));
    fs.writeFileSync(bad, JSON.stringify([{ name: "A", link: "x", learned: "y".repeat(300) }]));
    fs.writeFileSync(junk, "{ not json");
    const run = (...a) => { try { return { code: 0, out: execFileSync(process.execPath, [TOOL, ...a], { encoding: "utf8", stdio: "pipe" }) }; } catch (e) { return { code: e.status, out: String(e.stdout) }; } };
    assert.equal(run("references", good).code, 0);
    const b = run("references", bad); assert.equal(b.code, 1); assert.match(b.out, /reference 1 in references\.json: learned is 300 characters/);
    assert.equal(run("references", junk).code, 2);
    const p = path.join(dir, "p.txt"); fs.writeFileSync(p, "z".repeat(1503));
    assert.equal(run("prompt", p).code, 1);
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
});

// The tab's own prompt code in a node sandbox (as dump-ref-prompts.mjs loads it), with the real style names.
// minName: pad every style's name to at least this many characters (a longer name makes every prompt longer: it is said in the lead and in the last line).
function tabPrompts(minName = 0) {
  const as1 = fs.readFileSync(path.join(TAB, "as1.js"), "utf8");
  const a = as1.indexOf("const REF_KEY"), b = as1.indexOf("/* SHA-256", a), p = as1.indexOf("function refPrompt(k) {"), q = as1.indexOf("\nfunction newCol", p);
  assert.ok(a >= 0 && b > a && p >= 0 && q > p, "as1.js: the reference store or refPrompt was not found");
  const names = JSON.parse((as1.match(/STYLES = (\["Toon"[^\]]*\])/) || [])[1] || "null");
  assert.ok(Array.isArray(names) && names.length >= 20, "as1.js: the style name list was not found");
  const NAME = Object.fromEntries([["photoreal", "Photoreal".padEnd(minName, "x")], ...names.map(n => ["s-" + n.toLowerCase().replace(/[^a-z0-9]+/g, "-"), n.padEnd(minName, "x")])]);
  const lib = JSON.parse(rd("catalog/procedural/library.json")), cats = {};
  for (const c of lib.categories) cats[c.id] = c.name;
  const stubs = `
var STORE = {}; var window = { evani: { storage: { get: async k => STORE[k] === undefined ? null : JSON.parse(JSON.stringify(STORE[k])), set: async (k, v) => { STORE[k] = v; }, keys: async () => Object.keys(STORE) } } };
var VIEW = false; var LOOP = { inboxDone: {} }; var S = { cols: [] }; var CATS = ${JSON.stringify(cats)}; var NAME = ${JSON.stringify(NAME)};
function slug(s) { return String(s || "").toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, ""); }
function subOf(k) { return k.sub || ""; }
function assetKey(k) { return k.t === "Procedure" ? k.c + "-" + slug(k.n) : "material." + k.c + "." + (subOf(k) || "") + "." + slug(k.n); }
function catName(k) { return CATS[k.c] || k.c; }
function styleName(s) { return NAME[s] || s; }
const canonStyle = s => s; const pretty = s => { const t = String(s).replace(/_/g, " "); return t.charAt(0).toUpperCase() + t.slice(1); };
function esc(s) { return String(s); } function clip(s, n) { s = String(s || ""); return s.length > n ? s.slice(0, n - 1) + "…" : s; }
`;
  const code = stubs + fs.readFileSync(path.join(TAB, "classes.js"), "utf8") + "\n" + fs.readFileSync(path.join(TAB, "refclass.js"), "utf8") + "\n" + as1.slice(a, b) + "\n" + as1.slice(p, q) + "\n;globalThis.__T = { refPrompt };";
  const ctx = { console, Math, JSON, Date, Set, Map, Object, Array, String, Number, Promise, setTimeout, RegExp, Error };
  vm.createContext(ctx); vm.runInContext(code, ctx, { filename: "tab-scope.js" });
  const MATS = (() => { const w = {}; vm.runInNewContext(fs.readFileSync(path.join(TAB, "data.js"), "utf8"), { window: w }); return w.ASDATA; })();
  const cols = [];
  for (const style of Object.keys(NAME)) {
    for (const c of lib.categories) for (const x of c.assets) cols.push({ id: 1, t: "Procedure", c: c.id, n: x.name, style, rounds: [] });
    for (const [cat, subs] of MATS.materials) for (const [sub, list] of subs) for (const n of String(list).split("|")) cols.push({ id: 2, t: "Material", c: cat, sub, n, style, rounds: [] });
  }
  return { names: Object.values(NAME), out: cols.map(k => ({ key: (k.t === "Procedure" ? k.c + "-" + k.n : k.c + "." + k.sub + "." + k.n) + " @" + NAME[k.style], prompt: ctx.__T.refPrompt(k) })) };
}

test("every reference prompt the catalogue makes, in every style the tab offers, fits Evani.app's plain-text limit", () => {
  const { names, out } = tabPrompts();
  assert.ok(names.length >= 21 && out.length > 10000, `only ${out.length} prompts in ${names.length} styles`);
  const bad = out.map(e => [e, promptProblems(e.prompt)]).filter(([, p]) => p.length).map(([e, p]) => e.key + ": " + p.join("; "));
  assert.deepEqual(bad, [], `${bad.length} prompts outside the limit (shorten the item's wording in catalog/procedural/ref_classes.json, then node tools/procedural/gen_ref_classes.mjs):\n` + bad.slice(0, 20).join("\n"));
  const longest = out.reduce((m, e) => (e.prompt.length > m.prompt.length ? e : m));
  assert.ok(longest.prompt.length <= PROMPT_MAX, longest.key);
});

// The live tab (Evani.App's own copy) names styles by its own list ("Gothic Hand-Drawn", 17 characters; the older pick list had "Stylised / hand-painted",
// 23), not this repo's. A longer name lengthens every prompt (it is said twice), so the catalogue keeps room for names up to 24 characters.
test("every reference prompt still fits when a style's name is up to 24 characters long", () => {
  const { out } = tabPrompts(24);
  const bad = out.map(e => [e, promptProblems(e.prompt)]).filter(([, p]) => p.length).map(([e, p]) => e.key.replace(/ @.*/, "") + ": " + p.join("; "));
  const families = [...new Set(bad)];
  assert.deepEqual(families, [], `${bad.length} prompts outside the limit with 24-character style names (shorten the item's staged.show in catalog/procedural/ref_classes.json, then node tools/procedural/gen_ref_classes.mjs):\n` + families.slice(0, 20).join("\n"));
});

// The tab's own cap on a prompt it keeps or sends (as1.js REF_PROMPT_MAX, the owner's saved wording) is the same number, and so is the pack's (commons_trust.rs).
test("the tab's and the pack's prompt cap is Evani.app's 1500", () => {
  assert.match(fs.readFileSync(path.join(TAB, "as1.js"), "utf8"), new RegExp("const REF_PROMPT_MAX = " + PROMPT_MAX + ";"));
  assert.match(rd("tools/xtask/src/commons_trust.rs"), new RegExp("REFERENCE_PROMPT_MAX: usize = " + PROMPT_MAX + ";"));
});
