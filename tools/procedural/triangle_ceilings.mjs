// Generator test ceilings against the server's triangle budgets (Evani.commons, v1.5.75).
//
// Why: Townhouses r5 was refused by the server for 249,356 triangles against the 100,000 an object may have, because the generator's own test
// (townhouse.rs `the_terrace_stands_on_the_ground_within_its_budget`) allowed 260,000. A test ceiling above the item's budget says "the
// generator may grow past what the server takes", and nothing said so until a refusal. This lists every such ceiling, per item.
//
//   node tools/procedural/triangle_ceilings.mjs             list every ceiling above its item's budget (and the ones within), exit 0
//   node tools/procedural/triangle_ceilings.mjs --strict    exit 1 when any ceiling is above its item's budget
//   node tools/procedural/triangle_ceilings.mjs --json      the same as JSON
//   node tools/procedural/triangle_ceilings.mjs --branches  also read the generators on the local asset-studio/col* branches (rounds not folded
//                                                           into the main branch yet: Apartments and Offices live there until they are)
//
// It reads, never changes: the generators and their tests belong to the column authors. A ceiling is an `assert!` line in
// crates/evani-procedural-lib/src that compares a triangle count (triangles(), tris(..), t_hi, high, all ...) with `<` or `<=` against a
// number of 10,000 or more. The item is the library entry whose id matches the file (townhouse.rs: townhouses; STEM_ITEM below for the files
// named for the thing and not the item); a file that matches no item is listed as "not matched" so nothing is silently skipped. The kind and
// limit are the tab's built-in table (tools/evani-commons-tab/preflight.js, which triangle-budget-copies.mjs keeps equal to the packer's and
// the server's): a scene is a landscape except sky and still water, everything else an object, at the High tier. The website's item card,
// when the tab has it, is the limit the tab and the packer use; this list is about the table, so it runs with no network.
import fs from "node:fs";
import path from "node:path";
import vm from "node:vm";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
const argv = process.argv.slice(2), BRANCHES = argv.includes("--branches"), STRICT = argv.includes("--strict"), JSON_OUT = argv.includes("--json");
const read = p => fs.readFileSync(path.join(ROOT, p), "utf8").split("\r\n").join("\n");

const ctx = {}; ctx.globalThis = ctx;
vm.runInNewContext(read("tools/evani-commons-tab/preflight.js"), ctx);
const budget = ctx.commonsTriangleBudget;

const LIB = JSON.parse(read("catalog/procedural/library.json"));
const items = [];
for (const c of LIB.categories) for (const a of c.assets) items.push({ key: c.id + "-" + a.id, cat: c.id, asset: a.id, name: a.name, cls: a.ref_class || c.ref_class });
const norm = s => s.toLowerCase().replace(/[^a-z0-9]+/g, "_").replace(/_+$/g, "").replace(/s$/, "");
const SRC = "crates/evani-procedural-lib/src";
// Files named for the thing, not the item: the generator file's stem -> the library asset key.
const STEM_ITEM = {
  jagged_rocks: "rocks-jagged-rock-formations", river_rocks: "rocks-rounded-river-rocks", scree: "rocks-scree-slopes", shore: "water-shorelines", river: "water-rivers",
  office: "buildings-office-buildings", apartment: "buildings-apartment-buildings", townhouse: "buildings-townhouses", mountain: "terrain-mountains",
  canyon: "terrain-canyons", caves: "terrain-caves", snow: "textures-snow",
};
const git = args => execFileSync("git", args, { cwd: ROOT, encoding: "utf8", maxBuffer: 1 << 28, windowsHide: true }).split("\r\n").join("\n");
const sources = [{ label: "this checkout", files: [], text: f => read(f) }];
(function walk(d) { for (const e of fs.readdirSync(path.join(ROOT, d), { withFileTypes: true })) { const p = d + "/" + e.name; if (e.isDirectory()) walk(p); else if (e.name.endsWith(".rs")) sources[0].files.push(p); } })(SRC);
if (BRANCHES) {
  // one git grep over every column branch: each line is "<branch>:<file>:<line>:<text>"
  const brs = git(["branch", "--format=%(refname:short)", "--list", "asset-studio/col*"]).split("\n").filter(Boolean);
  let out = ""; try { out = git(["grep", "-n", "-I", "-E", "assert", ...brs, "--", SRC]); } catch (e) { out = (e && e.stdout) || ""; }
  const by = new Map();
  for (const l of String(out).split("\n")) {
    const m = /^(asset-studio\/[^:]+):([^:]+):(\d+):(.*)$/.exec(l); if (!m) continue;
    if (!by.has(m[1])) by.set(m[1], { label: m[1], files: new Map() });
    const S = by.get(m[1]); if (!S.files.has(m[2])) S.files.set(m[2], []);
    S.files.get(m[2]).push([Number(m[3]), m[4]]);
  }
  for (const S of by.values()) sources.push({ label: S.label, files: [...S.files.keys()], grep: S.files });
}
// the item a source file belongs to: its stem (or its folder's) against the library's asset ids
function itemOf(file) {
  const rel = file.slice(SRC.length + 1), parts = rel.replace(/\.rs$/, "").split("/");
  for (const stem of [parts[parts.length - 1] === "mod" ? parts[parts.length - 2] : parts[parts.length - 1], parts[0]]) {
    if (!stem) continue;
    if (STEM_ITEM[stem]) { const it = items.find(i => i.key === STEM_ITEM[stem]); if (it) return it; }
    const hits = items.filter(i => norm(i.asset) === norm(stem));
    if (hits.length === 1) return hits[0];
    if (hits.length > 1) return hits.find(i => i.cat === stem) || hits[0];
  }
  return null;
}
const COUNT = /\b(?:triangles\s*\(\s*\)|tris\s*\(|t_hi|t_lo|high|low|hi|lo|all|big|small|tris|h|l)\b/;
const CEIL = /(?:<=?)\s*([0-9][0-9_]{4,})\b/g;
const rows = [], unmatched = [], seen = new Set();
for (const src of sources) for (const f of src.files) {
  let lines; try { lines = src.grep ? [] : src.text(f).split("\n"); } catch (e) { continue; }
  const found = src.grep ? src.grep.get(f).map(([n, t]) => [t, n - 1]) : lines.map((t, i) => [t, i]);
  found.forEach(([line, i]) => {
    if (!/assert/.test(line) || /^\s*\/\//.test(line) || !COUNT.test(line)) return;
    for (const m of line.matchAll(CEIL)) {
      const ceiling = Number(m[1].replace(/_/g, ""));
      if (ceiling < 10000) continue;
      const dedupe = f + "|" + line.trim() + "|" + ceiling;
      if (seen.has(dedupe)) continue;
      seen.add(dedupe);
      const it = itemOf(f);
      if (!it) { unmatched.push({ file: f, line: i + 1, ceiling, where: src.label }); continue; }
      const B = budget(it.cls, it.cat, it.asset);
      rows.push({ item: it.key, name: it.name, file: f, line: i + 1, ceiling, kind: B.kind, limit: B.limit, over: ceiling > B.limit, where: src.label });
    }
  });
}
rows.sort((a, b) => (b.over - a.over) || (b.ceiling / b.limit - a.ceiling / a.limit));
const over = rows.filter(r => r.over);
if (JSON_OUT) console.log(JSON.stringify({ over, within: rows.filter(r => !r.over), unmatched }, null, 1));
else {
  const n = x => x.toLocaleString("en-GB"), at = r => `${r.file}:${r.line}${r.where === "this checkout" ? "" : "  [" + r.where + "]"}`;
  console.log(`Generator test ceilings above their item's server budget (${over.length} of ${rows.length} ceilings):`);
  for (const r of over) console.log(`  OVER  ${r.item.padEnd(28)} ceiling ${n(r.ceiling).padStart(9)} > ${n(r.limit).padStart(9)} (${r.kind})  ${at(r)}`);
  console.log(`\nWithin their budget (${rows.length - over.length}):`);
  for (const r of rows.filter(x => !x.over)) console.log(`  ok    ${r.item.padEnd(28)} ceiling ${n(r.ceiling).padStart(9)} <= ${n(r.limit).padStart(9)} (${r.kind})  ${at(r)}`);
  if (unmatched.length) { console.log(`\nNot matched to a library item (not judged, ${unmatched.length}):`); for (const u of unmatched) console.log(`  ?     ${u.file}:${u.line}  ceiling ${n(u.ceiling)}${u.where === "this checkout" ? "" : "  [" + u.where + "]"}`); }
}
process.exit(STRICT && over.length ? 1 : 0);
