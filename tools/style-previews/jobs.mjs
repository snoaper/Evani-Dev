#!/usr/bin/env node
// Style preview redo jobs: one picture request per style, always made FROM that
// style's current preview (Chris, 2026-11-22: "the reverence style image is
// referenced when making images so that we continue to stay true to the
// original style and do not drift").
//
//   node tools/style-previews/jobs.mjs [--out <file>] [WK05 WK12 ...]
//   node tools/style-previews/jobs.mjs [--out <file>] WK08 --sources <picture>...   (a reset, last on the line)
//
// A reset (the owner redefines a style, e.g. Voxel to the Satoshi's Deep blocks
// on 2026-12-09) takes the new style's source pictures as the image input in
// place of the retired preview, with RESET_RULE first; one style at a time.
//
// Writes (default .evani/tmp/style-previews/jobs.json) one job per style named
// (all 24 when none are): the prompt, the reference image to pass and its
// SHA-256, ready for the image tool:
//   OpenAI (signed-in ChatGPT):  generate_image { prompt: job.prompt, reference_images: job.reference_images }
//   Google AI Mode:              browser_make_image { style: job.google.style, template: job.google.template, request: job.google.request }
//   Evani Cloud (credits):       cloud_media_start { prompt: job.prompt, reference_images: job.reference_images, ... }
// Never call the tool without the job's reference image. Refuses (exit 1, no
// file written) when a style's reference is missing or its hash is off: copy
// it back from evani.app first (refs.mjs), never make a preview from words alone.
//
// The prompt is the one the current previews were made with (the style bar's
// own words, kits/evani-kit-material-view/data/styles.json, plus data/extra.json),
// with the reference rule put first. Run from the engine root. Plain Node.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { STYLES, problems, refFor } from "./refs.mjs";

export const TEMPLATE = "A single image made of a 2x2 grid of four equal widescreen panels separated by thin plain white gutters. All four panels are screenshots from four different original video games that share ONE art style: {NAME} — {MOOD}; {RENDER}. Palette: {PALETTE}.{EXTRA} Top-left panel: an open-world outdoor landscape with rolling hills, a winding path, trees and a distant horizon, wide view. Top-right panel: an original small racing car speeding along a curving road, third-person chase camera. Bottom-left panel: a platformer scene, an original small hero character mid-jump between floating platforms, side-on view. Bottom-right panel: a small town square with a few houses, a market stall and a lit doorway, three-quarter view from above. Every panel in exactly the same art style. All content original: no text, letters, numbers, logos, UI, HUD, brands or recognisable game characters.";

/** Put first in every prompt: the attached picture is the style to keep. */
export const REFERENCE_RULE = "The attached image is this art style's official reference (its current preview on evani.app/styles). Keep exactly its art style: the same palette, value range, light and shadow treatment, edges, surface detail and level of stylisation. Change only what this request asks; do not drift toward any other style.";

/** Put first in a reset job (`--sources`): the attached pictures are the style's new source, not its old preview. */
export const RESET_RULE = "The attached images are the source of this art style as it is now defined; the style's old preview is retired. Match their art style exactly: the same palette, value range, light and shadow treatment, edges, surface detail and level of stylisation, applied to the scenes this request asks for; copy none of their content.";

const RENDER_OVERRIDE = { WK05: "stylized physically based 3D with vibrant colours and chunky proportions", WK24: "physically based light and materials" };
const here = (f) => new URL(f, import.meta.url);
const clean = (t) => t.replace(/\s*\([^)]*\)/g, "").trim();

/** The redo job for one style (from styles.json's entry). */
export function jobFor(s, extra, google, sources = []) {
  const ref = refFor(s.id);
  const rule = sources.length ? RESET_RULE : REFERENCE_RULE;
  const words = TEMPLATE.replace("{NAME}", s.name).replace("{MOOD}", s.mood.charAt(0).toLowerCase() + s.mood.slice(1))
    .replace("{RENDER}", RENDER_OVERRIDE[s.id] || clean(s.render.label).toLowerCase())
    .replace("{PALETTE}", s.materials.map((m) => m.name.toLowerCase()).join(", "))
    .replace("{EXTRA}", extra[s.id] ? " " + extra[s.id] : "");
  const g = google[s.id];
  return {
    id: s.id,
    name: s.name,
    prompt: `${rule} ${words}`,
    reference_images: sources.length ? sources : [ref.image],
    reset: sources.length > 0,
    reference_sha256: ref.sha256,
    reference_url: ref.url,
    google: {
      style: `${rule} ${g ? g.style : `${s.name}: ${s.mood}.`}`,
      template: sources[0] || ref.image,
      request: g ? g.request : words,
    },
  };
}

const isMain = !!process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href;
if (isMain) {
  const args = process.argv.slice(2);
  const o = args.indexOf("--out");
  const out = o >= 0 ? args[o + 1] : ".evani/tmp/style-previews/jobs.json";
  const si = args.indexOf("--sources");
  const sources = si >= 0 ? args.slice(si + 1).filter((a) => !/^(--|WK\d\d$)/.test(a)) : [];
  const only = args.filter((a, i) => /^WK\d\d$/.test(a) && (o < 0 || i !== o + 1));
  if (si >= 0 && (only.length !== 1 || !sources.length)) {
    console.error("--sources resets ONE style: name one style id and at least one source picture (node tools/style-previews/jobs.mjs WK08 --sources a.png b.png).");
    process.exit(1);
  }
  const bad = problems().filter((p) => !only.length || only.some((id) => p.startsWith(`${id}:`)));
  if (bad.length) {
    for (const p of bad) console.error(`style ref: ${p}`);
    console.error("No jobs written: a redo needs each style's current preview as its image reference. Restore it (node tools/style-previews/refs.mjs --write --from <web folder>) first.");
    process.exit(1);
  }
  const extra = JSON.parse(readFileSync(here("./data/extra.json"), "utf8"));
  const google = JSON.parse(readFileSync(here("./data/google-prompts.json"), "utf8"));
  const styles = JSON.parse(readFileSync(STYLES, "utf8")).styles.filter((s) => !only.length || only.includes(s.id));
  const jobs = styles.map((s) => jobFor(s, extra, google, sources));
  mkdirSync(dirname(out), { recursive: true });
  writeFileSync(out, JSON.stringify({ format: "evani-style-preview-jobs/1", reference_rule: REFERENCE_RULE, template: TEMPLATE, jobs }, null, 1));
  console.log(`${jobs.length} job(s), each with its style reference as the image input: ${out}`);
}
