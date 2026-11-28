// Where-used index for the Evani.commons tab (v1.5.x; Chris 2026-11-12: "we need some type of see where used button when you right click on a box").
// Read-only: it reads the catalogue (catalog/procedural/library.json, catalog/materials/materials.json) and every game and kit in this
// repository, and writes the tab's copy tools/evani-commons-tab/usedata.js (window.ASUSES). It never writes the catalogue or a game.
//
// Who uses a catalogue item:
//   - a game: a folder with an evani.toml (apps/<id>, examples/<x>/apps/<id>). It uses a procedural asset its [modules] procedural list
//     names (a library key such as "sky-dynamic-sky-dome", or a whole category such as "rocks"), or its Cargo.toml turns on as
//     "evani-procedural-lib/<key or category>"; it uses a material whose recipe its [materials] recipes list names.
//   - a kit: a folder kits/evani-kit-<id> or examples/<x>/kits/evani-kit-<id>: a procedural asset its Cargo.toml turns on as
//     "evani-procedural-lib/<key or category>".
//   - another catalogue item: the reverse of the building blocks (catalog/procedural/blocks.json). The tab works that out itself from its own
//     copy (blockdata.js), so it is not written here.
// Packs: no file in this repository lists what a pack holds (a pack is one column's round, packed and sent from the tab), so there is
// nothing to read for them; a pack source can be added to collect() when one exists.
//
// node tools/procedural/gen_whereused.mjs          write tools/evani-commons-tab/usedata.js
// node tools/procedural/gen_whereused.mjs --check  fail (exit 1) when it is out of date
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

/* The catalogue as the tab names it: a procedural asset is "Procedure|<category>|<name>", a material "Material|<category>|<name>"
   (the same keys as the tab's tree, tree.js xtKey, and gen_blocks.mjs). */
export function catalogueIndex(lib, mats) {
  const byKey = new Map(), byCat = new Map(), byRecipe = new Map(), catName = new Map();
  for (const c of (lib && lib.categories) || []) {
    catName.set(c.id, c.name || c.id);
    const list = [];
    for (const a of c.assets || []) { const k = "Procedure|" + c.id + "|" + a.name; byKey.set(c.id + "-" + a.id, k); list.push(k); }
    byCat.set(c.id, list);
  }
  for (const r of (mats && mats.rows) || []) {
    if (!r || !r.id || !r.recipe) continue;
    const k = "Material|" + r.category + "|" + r.name;
    if (!byRecipe.has(r.recipe)) byRecipe.set(r.recipe, []);
    byRecipe.get(r.recipe).push(k);
  }
  return { byKey, byCat, byRecipe, catName };
}

/* The few TOML shapes the manifests use: a top-level `key = "x"`, and `key = [ "a", "b" ]` lists (one line or several) inside a section. */
function stripComment(line) { let q = false; for (let i = 0; i < line.length; i++) { const ch = line[i]; if (ch === '"') q = !q; else if (ch === "#" && !q) return line.slice(0, i); } return line; }
export function tomlLists(text) { // { "<section>.<key>": [strings] } and { "<key>": "string" } at the top
  const out = {}, lines = String(text || "").replace(/\r\n/g, "\n").split("\n");
  let sec = "", i = 0;
  while (i < lines.length) {
    const line = stripComment(lines[i]).trim(); i++;
    if (!line) continue;
    const s = /^\[([^\]]+)\]$/.exec(line); if (s) { sec = s[1].trim(); continue; }
    const kv = /^([A-Za-z0-9_.-]+)\s*=\s*(.*)$/.exec(line); if (!kv) continue;
    let val = kv[2];
    if (val.startsWith("[")) { let depth = (val.match(/\[/g) || []).length - (val.match(/\]/g) || []).length; while (depth > 0 && i < lines.length) { const more = stripComment(lines[i]); i++; val += " " + more; depth += (more.match(/\[/g) || []).length - (more.match(/\]/g) || []).length; } out[(sec ? sec + "." : "") + kv[1]] = (val.match(/"([^"]*)"/g) || []).map(x => x.slice(1, -1)); }
    else { const m = /^"([^"]*)"/.exec(val); if (m) out[(sec ? sec + "." : "") + kv[1]] = m[1]; }
  }
  return out;
}
// Every "evani-procedural-lib/<x>" a Cargo.toml turns on.
export function cargoProcedural(text) { const out = new Set(); for (const m of String(stripCargoComments(text)).matchAll(/"evani-procedural-lib\/([a-z0-9-]+)"/g)) out.add(m[1]); return [...out]; }
function stripCargoComments(text) { return String(text || "").replace(/\r\n/g, "\n").split("\n").map(stripComment).join("\n"); }

/* A name (a library key or a whole category) → the catalogue items it brings in, with how. */
function resolveProc(name, cat, how) {
  if (cat.byKey.has(name)) return [[cat.byKey.get(name), how]];
  if (cat.byCat.has(name)) return cat.byCat.get(name).map(k => [k, how + " (the whole " + cat.catName.get(name) + " category)"]);
  return [];
}

/* One user (a game or a kit) and the items it uses. A game: { kind: "game", name, path, toml, cargo }; a kit: { kind: "kit", name, path, cargo }. */
export function usesOf(u, cat) {
  const out = [];
  if (u.kind === "game") {
    const t = tomlLists(u.toml);
    for (const p of t["modules.procedural"] || []) out.push(...resolveProc(p, cat, "evani.toml lists it under procedural"));
    for (const r of t["materials.recipes"] || []) for (const k of cat.byRecipe.get(r) || []) out.push([k, "evani.toml lists its recipe (" + r + ") under [materials]"]);
  }
  for (const p of cargoProcedural(u.cargo)) out.push(...resolveProc(p, cat, "Cargo.toml turns it on (the procedural-lib/" + p + " feature)"));
  return out;
}

/* The index: users (each game or kit once), hows (each "how it is used" text once) and, per catalogue item, [user index, how index]
   pairs (the first how wins for a user). */
export function buildIndex(users, cat) {
  const list = [], hows = [], items = {};
  const howIx = h => { let i = hows.indexOf(h); if (i < 0) i = hows.push(h) - 1; return i; };
  for (const u of users) {
    const uses = usesOf(u, cat); if (!uses.length) continue;
    const ui = list.push({ kind: u.kind, name: u.name, path: u.path }) - 1;
    for (const [k, how] of uses) {
      const l = items[k] || (items[k] = []);
      if (!l.some(x => x[0] === ui)) l.push([ui, howIx(how)]);
    }
  }
  const sorted = {}; Object.keys(items).sort().forEach(k => { sorted[k] = items[k]; });
  return { version: 1, built_from: "catalog/procedural/library.json + catalog/materials/materials.json + every evani.toml and kit Cargo.toml", users: list, hows, items: sorted };
}

/* Every game and kit in the repository (relative paths with forward slashes, in a stable order). */
export function collect(root) {
  const rel = p => path.relative(root, p).split(path.sep).join("/");
  const dirs = p => (fs.existsSync(p) ? fs.readdirSync(p, { withFileTypes: true }).filter(d => d.isDirectory()).map(d => path.join(p, d.name)).sort() : []);
  const read = p => (fs.existsSync(p) ? fs.readFileSync(p, "utf8") : "");
  const gameDirs = dirs(path.join(root, "apps")).concat(...dirs(path.join(root, "examples")).map(e => dirs(path.join(e, "apps"))));
  const kitDirs = dirs(path.join(root, "kits")).concat(...dirs(path.join(root, "examples")).map(e => dirs(path.join(e, "kits")))).filter(d => /^evani-kit-/.test(path.basename(d)));
  const users = [];
  for (const d of gameDirs) {
    const toml = read(path.join(d, "evani.toml")); if (!toml) continue;
    const name = tomlLists(toml).name || path.basename(d);
    users.push({ kind: "game", name, path: rel(d), toml, cargo: read(path.join(d, "Cargo.toml")) });
  }
  for (const d of kitDirs) { const cargo = read(path.join(d, "Cargo.toml")); if (cargo) users.push({ kind: "kit", name: path.basename(d), path: rel(d), cargo }); }
  return users;
}

export function render(index) {
  return "/* Evani.commons where-used index: written by tools/procedural/gen_whereused.mjs from the catalogue and every game and kit in this\n" +
    "   repository. Do not edit by hand: run the script. The tab reads it only (whereused.js); other catalogue items come from blockdata.js. */\n" +
    "window.ASUSES = " + JSON.stringify(index) + ";\n";
}

function main() {
  const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
  const rd = p => JSON.parse(fs.readFileSync(path.join(ROOT, p), "utf8"));
  const cat = catalogueIndex(rd("catalog/procedural/library.json"), rd("catalog/materials/materials.json"));
  const index = buildIndex(collect(ROOT), cat), js = render(index);
  const JSF = "tools/evani-commons-tab/usedata.js", f = path.join(ROOT, JSF);
  const cur = fs.existsSync(f) ? fs.readFileSync(f, "utf8").replace(/\r\n/g, "\n") : "";
  const sum = index.users.length + " games and kits use " + Object.keys(index.items).length + " catalogue items";
  if (process.argv.includes("--check")) {
    if (cur !== js) { console.error("where used: out of date: " + JSF + " (run node tools/procedural/gen_whereused.mjs)"); process.exit(1); }
    console.log("where used: clean (" + sum + ")");
  } else { fs.writeFileSync(f, js); console.log("where used: wrote " + JSF + " (" + sum + ")"); }
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
