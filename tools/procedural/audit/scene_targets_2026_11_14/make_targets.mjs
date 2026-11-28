// Writes targets.json beside it: the three scene target pictures staged on 2026-11-14 (Flat terrain, Shorelines,
// Volumetric-looking clouds), each a still from a standing player's camera made from its reference-class words
// (catalog/procedural/ref_classes.json), in the form of leaf_targets_2026_11_13/targets.json, so
// tools/procedural/swap_locked_target.mjs can swap them in one step once Evani.app locks them. The pictures' fingerprints,
// sizes and formats are read from the files, the prompts from the catalogue's words at each picture's render size.
//   node tools/procedural/audit/scene_targets_2026_11_14/make_targets.mjs [--check]
// --check: fail when targets.json is not what this script writes now (the words or a picture changed).
import fs from "node:fs";
import path from "node:path";
import crypto from "node:crypto";
import { fileURLToPath } from "node:url";
import { scenePrompt, correctedPrompt, pictureSize, pictureFormat } from "../../kind_fix_seed.mjs";
import { shotSize } from "../../swap_locked_target.mjs";

const DIR = path.dirname(fileURLToPath(import.meta.url)), ROOT = path.resolve(DIR, "..", "..", "..", "..");
const sha = b => crypto.createHash("sha256").update(b).digest("hex");
const MADE = "2026-11-14", GEN = "OpenAI (ChatGPT image)";

// What the website locked for each old picture (read-only, 2026-11-14) and what was seen in the pictures.
const ITEMS = {
  "terrain-flat-terrain": {
    category: "terrain", words: "scene",
    lock: "fe488f60737cecc42aa872175eafa375bfd29f4f4c7a291035c08465e37da953",
    lock_note: "the website locks the picture as committed in 814d95a9; the catalogue's copy was re-encoded smaller since (51ba211d) for the Material library's 10 MB cap: the same picture, other bytes",
    old_shows: "a studio still: a square tile of grass and dry patches lying on a grey studio floor, seen from above at three-quarters",
    looked_at: "2026-11-14, first try kept: a wide, level expanse of fine turf with dry yellowed patches and worn bare soil, single blades and tufts readable at the bottom edge, one even band far off; a straight, hazy horizon about 74% up the frame (measured), so the camera looks a little down (about 9 degrees); nothing standing on the ground, no people or text; photoreal.",
    note: "Flat terrain as a standing player sees it (reference class scene): a wide, level expanse of fine short turf over gently uneven ground with drier yellowed patches and worn bare soil, readable blades and tufts at the player's feet, flattening into one even band toward a straight horizon about 74% up the frame (eye height 1.7 m, tilted down about 9 degrees, 60 degree field of view); nothing stands on it; mid-morning sun, light haze. Made on 2026-11-14 from the class words (OpenAI ChatGPT image) and locked on Evani.app the same way; it replaced the studio still of a grass tile on a grey floor (kept in tools/procedural/audit/scene_targets_2026_11_14/superseded/). Scores before the swap were against that picture: the tab re-scores those rounds against this one.",
    status: "ready (OpenAI ChatGPT image, 2026-11-14: level turf from a standing player's eye, horizon about 74% up, no studio)",
  },
  "water-shorelines": {
    category: "water", words: "scene",
    lock: "7c60e8b51a516abd4544ea96ae71264f16191055bf5c085deafa845d151ed4ca",
    lock_note: "the website locks the picture as committed in de0dddb2; the catalogue's copy was re-encoded smaller since (5220049e) for the Material library's 10 MB cap: the same picture, other bytes",
    old_shows: "a studio still: a cut block of coast (a sandy cove with rocks, grassy dunes and clear water) standing on a grey studio floor like a diorama",
    looked_at: "2026-11-14, first try kept: a gently sloping sand beach from a standing player a few metres from the water, dry rippled sand at the feet, a band of dark wet sand, small waves breaking into a line of white foam, clear turquoise shallows turning deeper blue, calm sea to a flat horizon about 74% up the frame (measured); the shore curving away on the left; only sand, water and sky, no people or text; photoreal.",
    note: "Shorelines as a standing player sees them (reference class scene): a gently sloping sand beach a few metres from the water's edge, dry rippled sand at the feet, a band of dark wet sand, small waves breaking into a thin line of white foam, clear turquoise shallows deepening to blue, calm sea to a flat horizon about 74% up the frame (eye height 1.7 m, tilted down about 9 degrees, 60 degree field of view); mid-morning sun from one side. Made on 2026-11-14 from the class words (OpenAI ChatGPT image) and locked on Evani.app the same way; it replaced the studio still of a coast diorama on a grey floor (kept in tools/procedural/audit/scene_targets_2026_11_14/superseded/). Scores before the swap were against that picture: the tab re-scores those rounds against this one.",
  },
  "sky-volumetric-looking-clouds": {
    category: "sky", words: "staged",
    lock: "0384fea10808044bc3b13cb7a2ec038fd0ee56d43c6a2bd9b0536f71c59634ed",
    old_shows: "a studio still: one lone cumulus cloud floating on a plain grey studio backdrop, no ground, no horizon, no scale",
    looked_at: "2026-11-14, first of three tries kept: the fogstage staging (flat grey ground, two 1 m cubes left and right of centre, two 8 m pillars, a thin line of far pillars on the horizon) under a clear blue sky with one large cumulus heap right of centre (bright domed tops, shaded sides, a flat grey base low over the horizon) and smaller cumulus shrinking toward the horizon; horizon about 14% up the frame (measured), so the camera is tilted up about 17 degrees; no terrain, plants, buildings, people or text. Tries 2 and 3 put the horizon nearer the dev scene's 17% but shrank (2) or blew up (3) the blocks; the best of three is 1.4 degrees flatter than the dev scene's camera (kit.proc_field.fogstage subject 4 tilts up 15.96 degrees).",
    note: "Volumetric-looking clouds alone on the neutral air-effect staging (the dev scene fogstage, subject 4): flat grey ground along the bottom seventh, two 1 m cubes about 23 m away, two 8 m pillars about 180 m away and a thin line of 40 m pillars along the horizon, under a clear blue sky with one large cumulus heap right of centre (sunlit domed tops, shaded sides, a flat grey base low over the horizon) and smaller cumulus shrinking toward the horizon; eye height 1.7 m, tilted up about 17 degrees, 75 degree field of view, horizon about 14% up. Made on 2026-11-14 from the class words (OpenAI ChatGPT image) and locked on Evani.app the same way; it replaced the studio still of a lone cloud on grey (kept in tools/procedural/audit/scene_targets_2026_11_14/superseded/). Scores before the swap were against that picture: the tab re-scores those rounds against this one.",
  },
};

export function build() {
  const L = JSON.parse(fs.readFileSync(path.join(ROOT, "catalog/procedural/library.json"), "utf8"));
  const targets = {};
  for (const [asset, I] of Object.entries(ITEMS)) {
    const cat = L.categories.find(c => c.id === I.category), info = cat.assets.find(a => a.feature === asset);
    const staged = "staged/" + asset + ".png", b = fs.readFileSync(path.join(DIR, staged)), [w, h] = pictureSize(b);
    if (pictureFormat(b) !== "png") throw new Error(asset + ": the staged picture is not a PNG by its bytes");
    const size = shotSize(w, h);
    const prompt = I.words === "staged" ? correctedPrompt(ROOT, cat.id, info.name) : scenePrompt(ROOT, asset, "photoreal", { size });
    const oldRel = "apps/material-view/assets/proc-refs/" + asset + ".jpg", oldSha = sha(fs.readFileSync(path.join(ROOT, oldRel)));
    targets[asset] = {
      name: info.name, category: cat.id, status: "staged", staged, sha256: sha(b), bytes: b.length, width: w, height: h, format: "png",
      render_size: size, generator: GEN, made: MADE, prompt, looked_at: I.looked_at,
      old: { catalogue: oldRel, sha256: oldSha, ...(oldSha !== I.lock ? { lock: I.lock, lock_note: I.lock_note } : {}), shows: I.old_shows },
      after: { references_note: I.note, ...(I.status && info.realism ? { reference_status: I.status } : {}) },
    };
  }
  return {
    about: "New scene target pictures for three items the project classes as scenes whose website targets are still studio stills (Flat terrain, Shorelines, Volumetric-looking clouds). They are STAGED, NOT ACTIVE: the catalogue, the tab and the packer keep scoring against the old pictures, because Evani.app locks each item's reference by its SHA-256 and a local picture that differs from the website's lock makes every pack refuse. The swap is one step, done only after the website's lock names the new picture: node tools/procedural/swap_locked_target.mjs --manifest tools/procedural/audit/scene_targets_2026_11_14/targets.json --locked <asset>=<new sha256> ... --apply (docs/BLOCK_TREE_AUDIT.md). Written by make_targets.mjs beside it.",
    approved: "not yet: waiting for the owner's Yes on Evani.App's card (replace the three locked targets; the old ones set aside, not deleted; existing rounds scored again against the new targets)",
    style: "photoreal",
    targets,
  };
}

function main() {
const out = path.join(DIR, "targets.json");
const text = JSON.stringify(build(), null, 1) + "\n";
if (process.argv.includes("--check")) {
  const cur = fs.existsSync(out) ? fs.readFileSync(out, "utf8").replace(/\r\n/g, "\n") : "";
  if (cur !== text) { console.error("targets.json is out of date: run node " + path.relative(ROOT, fileURLToPath(import.meta.url)).replace(/\\/g, "/")); process.exit(1); }
  console.log("targets.json: up to date");
} else { fs.writeFileSync(out, text); console.log("wrote " + path.relative(ROOT, out).replace(/\\/g, "/")); }
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
