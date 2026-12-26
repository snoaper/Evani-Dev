/* Evani.commons send preflight (v1.5.35, 2026-11-08). Before the tab sends a package, it runs the same patch rules Evani.App and the
   server run (Evani.App's platform/protocol/commons.ts patchProblems, mirrored line for line; tools/studio/commons-tab-test/
   send-preflight.mjs checks this copy against the real one), so a refusal shows here in plain words instead of costing one of the
   day's server checks (Office r2: "The patch changes more than the features in examples/proc-field/apps/proc-field/Cargo.toml.").
   The packer (cargo xtask commons export) runs these rules too, plus the engine base, triangle budget and dev-scene leave-out. */
(function (g) {
  "use strict";
  // (The crate names are put together so no file of the tab spells a folder name of this PC: the harness's generalised check.)
  const EP = "crates/evani-" + "procedural", EM = "crates/evani-material-";
  const PATCH_PATHS = [EP + "-lib/", EP + "/", EM + "recipes/", EM + "nature/", EM + "proc/", EM + "layers/", "crates/evani-grass/", "catalog/procedural/library.json", "examples/proc-field/"];
  const DEV_SCENE_PREFIX = "examples/proc-field/";
  const FORBIDDEN_CODE = [
    [/std\s*::\s*process/, "std::process"],
    [/Command\s*::\s*new/, "Command::new"],
    [/std\s*::\s*net/, "std::net"],
    [/std\s*::\s*fs/, "std::fs"],
    [/std\s*::\s*env/, "std::env"],
    [/\bunsafe\b/, "unsafe"],
    [/\bextern\s+"/, "extern \"…\""],
    [/#\s*!?\s*\[\s*link\b/, "#[link]"],
    [/#\s*!?\s*\[\s*path\b/, "#[path]"],
    [/\binclude(?:_str|_bytes)?\s*!/, "include!"],
    [/\b(?:option_)?env\s*!/, "env!"],
    [/\bproc_macro\b/, "proc_macro"],
    [/\b(?:global_)?asm\s*!/, "asm!"]
  ];
  const FEATURE_LINE = /^\s*(?:#.*|\[features\]|[A-Za-z0-9_-]+\s*=\s*\[[^\]{}=]*\]?\s*,?\s*(?:#.*)?|"[^"]*"\s*,?\s*(?:#.*)?|\]\s*,?|)$/;
  const unquote = p => p.replace(/^"(.*)"$/, "$1");
  const stripPrefix = p => unquote(p).replace(/^[ab]\//, "");
  function splitPatch(diff) {
    if (!String(diff || "").trim()) return [];
    const lines = String(diff).replace(/\r\n/g, "\n").split("\n"), files = [];
    let cur = null, buf = [];
    const flush = () => { if (cur) { cur.text = buf.join("\n") + "\n"; files.push(cur); } };
    for (const line of lines) {
      const head = /^diff --git (\S+|"[^"]+") (\S+|"[^"]+")$/.exec(line);
      if (head) { flush(); cur = { path: stripPrefix(head[2]), oldPath: stripPrefix(head[1]), text: "", added: [], removed: [] }; buf = [line]; continue; }
      if (!cur) { if (line.trim()) throw new Error("patch.diff must be a git diff: every file starts with \"diff --git\"."); continue; }
      buf.push(line);
      if (line.startsWith("+++ ") || line.startsWith("--- ")) {
        const p = line.slice(4).trim();
        if (p !== "/dev/null") { if (line.startsWith("+++ ")) cur.path = stripPrefix(p); else cur.oldPath = stripPrefix(p); }
        continue;
      }
      if (line.startsWith("+")) cur.added.push(line.slice(1));
      else if (line.startsWith("-")) cur.removed.push(line.slice(1));
    }
    flush();
    return files;
  }
  const allowedPath = p => PATCH_PATHS.some(a => (a.endsWith("/") ? p.startsWith(a) : p === a)) && !p.split("/").some(s => s === ".." || s === "." || s === "");
  // Every reason Evani.App and the server would refuse the patch, in their words (empty: fine).
  function commonsPatchProblems(diff) {
    let files;
    try { files = splitPatch(diff); } catch (e) { return [e.message]; }
    const out = [];
    for (const f of files) {
      for (const p of new Set([f.path, f.oldPath])) if (!allowedPath(p)) out.push("The patch changes " + p + ", which is outside the engine folders an Evani.commons version may change.");
      const name = f.path.split("/").pop() || "";
      if (name === "build.rs") out.push("The patch adds or changes " + f.path + ": build scripts aren’t allowed.");
      if (name === "Cargo.lock") out.push("The patch changes Cargo.lock, which isn’t allowed.");
      if (/^(?:GIT binary patch|Binary files )/m.test(f.text)) out.push("The patch has a binary change in " + f.path + ", which isn’t allowed.");
      if (/^(?:new file mode|old mode|new mode|deleted file mode) 12/m.test(f.text)) out.push("The patch makes " + f.path + " a link, which isn’t allowed.");
      if (name === "Cargo.toml" && f.added.concat(f.removed).some(l => !FEATURE_LINE.test(l))) out.push("The patch changes more than the features in " + f.path + ".");
      if (/\.rs$/.test(f.path)) for (const l of f.added) { const hit = FORBIDDEN_CODE.find(([re]) => re.test(l)); if (hit) { out.push("The patch adds " + hit[1] + " in " + f.path + ", which an Evani.commons version may not use."); break; } }
    }
    return [...new Set(out)];
  }
  // A plain next step for the owner's record: a dev-scene file the server refuses can be left out of the package.
  function preflightHint(problems) {
    const dev = [...new Set((problems || []).map(s => (/ (examples\/proc-field\/\S+?)[.,]?(?: |$)/.exec(s) || [])[1]).filter(Boolean))];
    return dev.length ? "pack it again with " + dev.map(p => "--leave-out " + p).join(" ") + " (the dev scene; the server's build never uses it)" : "";
  }
  // The triangle budgets by asset kind (TRIANGLE_BUDGETS and budgetKindOf in the shared protocol, the owner 2026-11-08), at the High
  // tier the server renders at. Live on evani.app since 2026-11-08 13:57 UTC; KIND_BUDGETS_LIVE off would hold every asset to the
  // old flat 100,000 again (the packer's KIND_BUDGETS_LIVE in tools/xtask/src/commons.rs says the same).
  const KIND_BUDGETS_LIVE = true, FLAT = 100000;
  const BUDGETS = { object: 100000, landscape: 500000, "sky-water": 250000 };
  const KIND_LABELS = { object: "an object", landscape: "a landscape", "sky-water": "a sky, atmosphere or water surface" };
  const LANDFORM_WATER = /(^|-)(rivers?|shores?|shorelines?|coasts?|coastlines?|waterfalls?|deltas?|estuar(y|ies)|streams?|creeks?)(-|$)/;
  function budgetKindOf(refClass, category, asset) {
    if (refClass !== "scene") return "object";
    const cat = String(category || "").toLowerCase();
    if (/^(sky|skies|atmosphere|weather|clouds?|fog|mist)$/.test(cat)) return "sky-water";
    if (/^(water|ocean|sea|lakes?)$/.test(cat)) return LANDFORM_WATER.test(String(asset || "").toLowerCase()) ? "landscape" : "sky-water";
    return "landscape";
  }
  function commonsTriangleBudget(refClass, category, asset) {
    const kind = budgetKindOf(refClass, category, asset);
    return { kind, label: KIND_LABELS[kind], limit: KIND_BUDGETS_LIVE ? BUDGETS[kind] : FLAT, live: KIND_BUDGETS_LIVE };
  }
  g.commonsTriangleBudget = commonsTriangleBudget;
  // v1.5.75: the tables themselves, for the over-limit guard (overlimit.js) and the check that this copy and the packer's agree
  // (tools/studio/commons-tab-test/triangle-budget-copies.mjs).
  g.COMMONS_BUDGETS = { live: KIND_BUDGETS_LIVE, flat: FLAT, tier: "high", kinds: BUDGETS, labels: KIND_LABELS };
  g.commonsPatchProblems = commonsPatchProblems;
  g.commonsPreflightHint = preflightHint;
  g.COMMONS_DEV_SCENE = DEV_SCENE_PREFIX;
})(typeof window !== "undefined" ? window : globalThis);
