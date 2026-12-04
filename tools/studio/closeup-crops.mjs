// Close-up match evidence for a round (round<N>-closeup.json): the crops that show the round's picture matches its
// reference up close, written and checked by this tool, never by hand.
//
// Why (the owner, 2026-12-03): "Currently Evani Commons reuses existing materials and submits once tone looks
// acceptable. That's wrong. Stop treating submit as done. Start from existing parts where they truly match, but
// within your capabilities you must improve materials, geometry, or lighting until close-up crops align with the
// reference, then submit." Rounds went from one acceptable picture straight to the hand-in: no step compared close-ups
// with the reference, and nothing sent a round back for lacking that comparison (docs/ASSET_STUDIO_GUIDE.md
// "Close-up match before hand-in" has the rule; `cargo xtask commons pack` checks the same file, commons_closeup.rs).
//
//   node tools/studio/closeup-crops.mjs crop --reference <img> --picture <round<N>.png> --boxes <boxes.json>
//        [--out <folder>] [--round <N>] [--height 384]
//        boxes.json: [{ "region": "front grille", "covers": "material"|"detail",
//                       "reference_box": [x, y, w, h], "render_box": [x, y, w, h] }, ...]   (pixels in each picture)
//        Cuts one picture per box, the reference's crop on the left and the render's on the right, at one height
//        (round<N>-crop<i>.png beside the round picture unless --out), and writes round<N>-closeup.spec.json with
//        the crops filled in: look at each pair, write its verdict, then run `write`.
//   node tools/studio/closeup-crops.mjs write --spec <spec.json> [--out <round<N>-closeup.json>]
//        Fills every SHA-256 from the files (picture, reference, crops) and writes the evidence beside the round
//        picture. Writes nothing while any problem remains.
//   node tools/studio/closeup-crops.mjs check <round<N>-closeup.json> [--picture <round<N>.png>] [--json]
//        Exit 0: clean. Exit 2: one problem per line (stderr). --json: the last stdout line is { ok, problems }.
//
// The evidence (format evani-closeup/1; crop files are plain names beside it):
//   { "format": "evani-closeup/1", "round": 4, "picture": "round4.png", "picture_sha256": "<64 hex>",
//     "reference_sha256": "<64 hex: the reference the crops were cut from>",
//     "crops": [ 3 to 5 x { "region": "<=80 chars", "covers": "material"|"detail",
//                "reference_box": [x,y,w,h], "render_box": [x,y,w,h], "file": "round4-crop1.png", "sha256": "<64 hex>",
//                "verdict": "match"|"close"|"differs", "note": "<=200 chars, optional" } ],
//     "changes": [1 to 12 lines: what was improved in materials, geometry or lighting to make the crops match],
//     "reused": [0 to 12 lines: stock parts kept, and why each truly matches the reference],
//     "outcome": "matched" | "best-effort",
//     "remaining_differences": [what still differs; required for best-effort or any "differs"],
//     "stopped_because": "<why improving stopped: required for best-effort>" }
// Rules: at least one crop covers a main material and one the most detailed part; "matched" only when no crop
// differs; "best-effort" (it still differs after a real effort within the triangle budget and the column's rounds)
// names what differs and why it stopped. Each line is one plain line of at most 200 characters.

import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, isAbsolute, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { decodePng, encodePng } from "./visual-review.mjs";

export const FORMAT = "evani-closeup/1";
export const MIN_CROPS = 3;
export const MAX_CROPS = 5;
export const LINE_MAX = 200;
export const REGION_MAX = 80;
export const LIST_MAX = 12;
export const MIN_BOX = 16;
export const COVERS = ["material", "detail"];
export const VERDICTS = ["match", "close", "differs"];
export const OUTCOMES = ["matched", "best-effort"];

const HEX64 = /^[0-9a-f]{64}$/;
const sha = (buf) => createHash("sha256").update(buf).digest("hex");
const isText = (v) => typeof v === "string" && !!v.trim();
const plainName = (n) => typeof n === "string" && !!n.trim() && !/[\\/:]/.test(n) && n !== "." && n !== "..";

function line(problems, where, v, max, required) {
  if (v === undefined || v === null || v === "") { if (required) problems.push(`${where} is missing`); return; }
  if (typeof v !== "string" || !v.trim()) { problems.push(`${where} is not text`); return; }
  if (/[\r\n]/.test(v)) problems.push(`${where} is more than one line`);
  if (v.length > max) problems.push(`${where} is ${v.length} characters (at most ${max})`);
}

function lines(problems, where, v, min, required) {
  if (v === undefined || v === null) { if (required || min > 0) problems.push(`${where} is missing`); return []; }
  if (!Array.isArray(v)) { problems.push(`${where} is not a list`); return []; }
  if (v.length < min) problems.push(`${where} has ${v.length} line(s) (at least ${min})`);
  if (v.length > LIST_MAX) problems.push(`${where} has ${v.length} lines (at most ${LIST_MAX})`);
  v.forEach((x, i) => line(problems, `${where} line ${i + 1}`, x, LINE_MAX, true));
  return v;
}

function box(problems, where, b) {
  if (!Array.isArray(b) || b.length !== 4 || !b.every((n) => Number.isInteger(n) && n >= 0)) { problems.push(`${where} is not [x, y, w, h] in whole pixels`); return; }
  if (b[2] < MIN_BOX || b[3] < MIN_BOX) problems.push(`${where} is ${b[2]}x${b[3]} px (a close-up is at least ${MIN_BOX}x${MIN_BOX})`);
}

/**
 * Every problem with one evidence record, worded as the refusal reads ([] = clean).
 * opts.dir: the folder its crop files lie in (checked for each file and its SHA-256 when given).
 * opts.pictureSha256: the round's own picture hash (the hand-in's); the evidence must name the same picture.
 */
export function problemsOf(ev, opts = {}) {
  const p = [];
  if (!ev || typeof ev !== "object" || Array.isArray(ev)) return ["the close-up evidence is not a JSON object"];
  if (ev.format !== FORMAT) p.push(`format is ${JSON.stringify(ev.format ?? null)} (it must be "${FORMAT}")`);
  if (!Number.isInteger(ev.round) || ev.round < 1) p.push("round is not a round number");
  if (ev.picture !== undefined && !plainName(ev.picture)) p.push("picture is not a plain file name");
  for (const k of ["picture_sha256", "reference_sha256"]) if (!HEX64.test(String(ev[k] ?? "").toLowerCase())) p.push(`${k} is not 64 hex digits`);
  if (opts.pictureSha256 && HEX64.test(String(ev.picture_sha256 ?? "").toLowerCase()) && String(ev.picture_sha256).toLowerCase() !== String(opts.pictureSha256).toLowerCase())
    p.push(`the crops were cut from another picture (${String(ev.picture_sha256).slice(0, 12)}) than the round's (${String(opts.pictureSha256).slice(0, 12)}): cut them again from this round's picture`);
  const crops = Array.isArray(ev.crops) ? ev.crops : null;
  if (!crops) p.push(`crops is missing (${MIN_CROPS} to ${MAX_CROPS} close-up crops)`);
  else {
    if (crops.length < MIN_CROPS || crops.length > MAX_CROPS) p.push(`crops has ${crops.length} crop(s) (${MIN_CROPS} to ${MAX_CROPS})`);
    const files = new Set();
    crops.forEach((c, i) => {
      const w = `crop ${i + 1}`;
      if (!c || typeof c !== "object") { p.push(`${w} is not an object`); return; }
      line(p, `${w} region`, c.region, REGION_MAX, true);
      if (!COVERS.includes(c.covers)) p.push(`${w} covers is ${JSON.stringify(c.covers ?? null)} (material or detail)`);
      box(p, `${w} reference_box`, c.reference_box);
      box(p, `${w} render_box`, c.render_box);
      if (!VERDICTS.includes(c.verdict)) p.push(`${w} verdict is ${JSON.stringify(c.verdict ?? null)} (match, close or differs)`);
      line(p, `${w} note`, c.note, LINE_MAX, false);
      if (!plainName(c.file)) p.push(`${w} file is not a plain file name beside the evidence`);
      else if (files.has(c.file)) p.push(`${w} file ${c.file} is used by another crop`);
      else files.add(c.file);
      const hex = String(c.sha256 ?? "").toLowerCase();
      if (!HEX64.test(hex)) p.push(`${w} sha256 is not 64 hex digits`);
      else if (opts.dir && plainName(c.file)) {
        const f = join(opts.dir, c.file);
        if (!existsSync(f)) p.push(`${w} file ${c.file} is not there`);
        else if (sha(readFileSync(f)) !== hex) p.push(`${w} file ${c.file} is not the crop the evidence names (its SHA-256 differs)`);
      }
    });
    if (crops.length && !crops.some((c) => c && c.covers === "material")) p.push("no crop covers a main material (covers: material)");
    if (crops.length && !crops.some((c) => c && c.covers === "detail")) p.push("no crop covers the most detailed part (covers: detail)");
  }
  lines(p, "changes", ev.changes, 1, true);
  lines(p, "reused", ev.reused, 0, false);
  const differs = (crops || []).some((c) => c && c.verdict === "differs");
  if (!OUTCOMES.includes(ev.outcome)) p.push(`outcome is ${JSON.stringify(ev.outcome ?? null)} (matched or best-effort)`);
  const rest = lines(p, "remaining_differences", ev.remaining_differences, 0, false);
  if (ev.outcome === "matched" && differs) p.push("outcome is matched but a crop still differs: keep improving, or hand in as best-effort with what still differs");
  if ((ev.outcome === "best-effort" || differs) && !rest.length) p.push("remaining_differences is empty: name what still differs from the reference");
  if (ev.outcome === "best-effort") line(p, "stopped_because", ev.stopped_because, LINE_MAX, true);
  return p;
}

// ---------------------------------------------------------------- pictures

/** RGBA pixels of a PNG, JPEG or WebP (PNG natively; the others through Python's Pillow). */
export function readPicture(file) {
  const buf = readFileSync(file);
  const png = decodePng(buf);
  if (png) return toRgba(png);
  const tmp = mkdtempSync(join(tmpdir(), "evani-closeup-"));
  try {
    const out = join(tmp, "p.png");
    const py = "import sys\nfrom PIL import Image\nImage.open(sys.argv[1]).convert('RGBA').save(sys.argv[2])\n";
    const r = spawnSync("python", ["-I", "-c", py, resolve(file), out], { encoding: "utf8", windowsHide: true });
    const d = r.status === 0 && existsSync(out) ? decodePng(readFileSync(out)) : null;
    if (!d) throw new Error(`${file} can't be read as a picture (PNG natively; JPEG and WebP need Python with Pillow): ${(r.stderr || r.error || "").toString().trim().split("\n").pop() || "unknown"}`);
    return toRgba(d);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
}

function toRgba(d) {
  if (d.bpp === 4) return { width: d.width, height: d.height, data: d.data };
  const out = Buffer.alloc(d.width * d.height * 4);
  for (let i = 0, j = 0; i < d.data.length; i += 3, j += 4) { out[j] = d.data[i]; out[j + 1] = d.data[i + 1]; out[j + 2] = d.data[i + 2]; out[j + 3] = 255; }
  return { width: d.width, height: d.height, data: out };
}

/** Box-filtered crop of `pic` at `b` = [x, y, w, h], scaled to `h` px high: { width, height, data }. */
export function cropScaled(pic, b, h) {
  const [bx, by, bw, bh] = b;
  if (bx + bw > pic.width || by + bh > pic.height) throw new Error(`box [${b.join(", ")}] is outside the ${pic.width}x${pic.height} picture`);
  const w = Math.max(1, Math.round((bw * h) / bh));
  const out = Buffer.alloc(w * h * 4);
  for (let y = 0; y < h; y++) {
    const y0 = by + (y * bh) / h, y1 = by + ((y + 1) * bh) / h;
    for (let x = 0; x < w; x++) {
      const x0 = bx + (x * bw) / w, x1 = bx + ((x + 1) * bw) / w;
      const acc = [0, 0, 0, 0];
      let n = 0;
      for (let sy = Math.floor(y0); sy < Math.max(Math.floor(y0) + 1, Math.ceil(y1)); sy++)
        for (let sx = Math.floor(x0); sx < Math.max(Math.floor(x0) + 1, Math.ceil(x1)); sx++) {
          const i = (Math.min(sy, pic.height - 1) * pic.width + Math.min(sx, pic.width - 1)) * 4;
          for (let k = 0; k < 4; k++) acc[k] += pic.data[i + k];
          n++;
        }
      const o = (y * w + x) * 4;
      for (let k = 0; k < 4; k++) out[o + k] = Math.round(acc[k] / n);
    }
  }
  return { width: w, height: h, data: out };
}

/** The reference crop on the left, the render's on the right, a mid-grey gap between: one PNG. */
export function pairPng(ref, ren, gap = 6) {
  const h = ref.height, w = ref.width + gap + ren.width;
  const out = Buffer.alloc(w * h * 4, 128);
  for (let y = 0; y < h; y++) {
    ref.data.copy(out, y * w * 4, y * ref.width * 4, (y + 1) * ref.width * 4);
    ren.data.copy(out, (y * w + ref.width + gap) * 4, y * ren.width * 4, (y + 1) * ren.width * 4);
  }
  for (let i = 3; i < out.length; i += 4) out[i] = 255;
  return encodePng(w, h, out);
}

// ---------------------------------------------------------------- commands

function roundOf(picture, given) {
  if (given) return Number(given);
  const m = /round(\d+)/i.exec(basename(picture));
  return m ? Number(m[1]) : 1;
}

export function crop({ reference, picture, boxes, out, round, height = 384 }) {
  const list = JSON.parse(readFileSync(boxes, "utf8"));
  if (!Array.isArray(list) || list.length < MIN_CROPS || list.length > MAX_CROPS) throw new Error(`${boxes}: give ${MIN_CROPS} to ${MAX_CROPS} boxes`);
  const n = roundOf(picture, round), dir = out || dirname(resolve(picture));
  mkdirSync(dir, { recursive: true });
  const ref = readPicture(reference), ren = readPicture(picture);
  const crops = list.map((b, i) => {
    const file = `round${n}-crop${i + 1}.png`;
    const bytes = pairPng(cropScaled(ref, b.reference_box, height), cropScaled(ren, b.render_box, height));
    writeFileSync(join(dir, file), bytes);
    return { region: b.region, covers: b.covers, reference_box: b.reference_box, render_box: b.render_box, file, verdict: "", note: "" };
  });
  const spec = {
    format: FORMAT, round: n, picture: resolve(picture), reference: resolve(reference), crops,
    changes: [], reused: [], outcome: "", remaining_differences: [], stopped_because: "",
  };
  const specFile = join(dir, `round${n}-closeup.spec.json`);
  writeFileSync(specFile, JSON.stringify(spec, null, 2) + "\n");
  return { dir, specFile, files: crops.map((c) => join(dir, c.file)) };
}

/** Spec (paths may be absolute or relative to the spec's folder) → the evidence, hashes filled in. */
export function build(specFile) {
  const spec = JSON.parse(readFileSync(specFile, "utf8"));
  const at = (p) => (isAbsolute(p) ? p : join(dirname(resolve(specFile)), p));
  const problems = [];
  const picture = isText(spec.picture) ? at(spec.picture) : null;
  if (!picture || !existsSync(picture)) problems.push("picture: the round's picture is not there");
  const reference = isText(spec.reference) ? at(spec.reference) : null;
  if (!spec.reference_sha256 && (!reference || !existsSync(reference))) problems.push("reference: the reference picture is not there");
  const dir = picture ? dirname(picture) : dirname(resolve(specFile));
  const crops = (Array.isArray(spec.crops) ? spec.crops : []).map((c) => {
    const f = c && isText(c.file) ? at(c.file) : null;
    if (f && dirname(f) !== dir) problems.push(`crop ${c.file}: crops lie beside the round picture (${dir})`);
    const out = { region: c.region, covers: c.covers, reference_box: c.reference_box, render_box: c.render_box, file: f ? basename(f) : c && c.file, sha256: f && existsSync(f) ? sha(readFileSync(f)) : "", verdict: c.verdict };
    if (isText(c.note)) out.note = c.note;
    return out;
  });
  const ev = {
    format: FORMAT, round: spec.round, picture: picture ? basename(picture) : undefined,
    picture_sha256: picture && existsSync(picture) ? sha(readFileSync(picture)) : "",
    reference_sha256: spec.reference_sha256 ? String(spec.reference_sha256).toLowerCase() : reference && existsSync(reference) ? sha(readFileSync(reference)) : "",
    crops, changes: spec.changes, outcome: spec.outcome,
  };
  if (Array.isArray(spec.reused) && spec.reused.length) ev.reused = spec.reused;
  if (Array.isArray(spec.remaining_differences) && spec.remaining_differences.length) ev.remaining_differences = spec.remaining_differences;
  if (isText(spec.stopped_because)) ev.stopped_because = spec.stopped_because;
  problems.push(...problemsOf(ev, { dir }));
  return { ev, problems, dir };
}

export function check(file, picture) {
  let ev;
  try { ev = JSON.parse(readFileSync(file, "utf8")); } catch (e) { return [`${file} can't be read as JSON: ${e.message}`]; }
  const pictureSha256 = picture ? sha(readFileSync(picture)) : undefined;
  return problemsOf(ev, { dir: dirname(resolve(file)), pictureSha256 });
}

function main(argv) {
  const [cmd, ...rest] = argv;
  const opt = (k) => { const i = rest.indexOf(k); return i >= 0 && rest[i + 1] && !rest[i + 1].startsWith("--") ? rest[i + 1] : undefined; };
  const json = rest.includes("--json");
  const report = (problems, okWords) => {
    if (json) console.log(JSON.stringify({ ok: !problems.length, problems }));
    if (problems.length) { problems.forEach((x) => console.error(`closeup: ${x}`)); return 2; }
    if (okWords) console.error(okWords);
    return 0;
  };
  try {
    if (cmd === "crop") {
      for (const k of ["--reference", "--picture", "--boxes"]) if (!opt(k)) throw new Error(`crop needs ${k}`);
      const r = crop({ reference: opt("--reference"), picture: opt("--picture"), boxes: opt("--boxes"), out: opt("--out"), round: opt("--round"), height: Number(opt("--height") || 384) });
      console.error(`closeup: cut ${r.files.length} crop pair(s) (reference left, render right):\n${r.files.join("\n")}\nnext: look at each pair beside the reference, fill each verdict, changes and outcome in ${r.specFile}, then run write`);
      if (json) console.log(JSON.stringify({ ok: true, spec: r.specFile, files: r.files }));
      return 0;
    }
    if (cmd === "write") {
      const spec = opt("--spec");
      if (!spec) throw new Error("write needs --spec <spec.json>");
      const { ev, problems, dir } = build(spec);
      if (problems.length) return report(problems);
      const out = opt("--out") || join(dir, `round${ev.round}-closeup.json`);
      writeFileSync(out, JSON.stringify(ev, null, 2) + "\n");
      return report([], `closeup: wrote ${out} (${ev.crops.length} crops, outcome ${ev.outcome})`);
    }
    if (cmd === "check") {
      const file = rest.find((a) => !a.startsWith("--") && a !== opt("--picture"));
      if (!file) throw new Error("check needs the evidence file");
      return report(check(file, opt("--picture")), `closeup: ${file} is clean`);
    }
    throw new Error("usage: closeup-crops.mjs crop|write|check (see the head of this file)");
  } catch (e) {
    console.error(`closeup: ${e.message}`);
    if (json) console.log(JSON.stringify({ ok: false, problems: [e.message] }));
    return 1;
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exitCode = main(process.argv.slice(2));
export { main };
