// Evani.app's text limits on a round, checked before the hand-in (blocked-items root cause, 2026-12-03).
// Two refusals reached the owner's Attention list as blocked columns though the round itself was fine:
//   - Ground mist (column 205): "The reference prompt must be plain text of 40 to 1500 characters." Its prompt, made from the
//     engine's own catalogue wording (catalog/procedural/ref_classes.json), was 1,503 characters; Cloud layers and Dust storms were
//     longer still (1,509 to 1,609). commons-text-limits.test.mjs now measures every prompt the catalogue can make, in every style.
//   - Long grass, Oak leaves, Streetlights (columns 152, 154, 162): "bad-references: reference N in references.json: learned is one
//     plain line of up to 240 characters". The author's notes had a longer or multi-line `learned`.
// Only these confirmed limits are checked (their numbers come from the refusal texts); the checks themselves are Evani.App's.
//   node tools/studio/commons-text-limits.mjs references <references.json>   exit 0 clean, 1 problems (one line each), 2 unreadable
//   node tools/studio/commons-text-limits.mjs prompt <prompt.txt>
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

export const PROMPT_MIN = 40, PROMPT_MAX = 1500, LEARNED_MAX = 240;
const chars = s => [...String(s)].length; // characters, not UTF-16 units

// A reference prompt: plain text (one paragraph: no line breaks, no Markdown marks) of 40 to 1500 characters.
export function promptProblems(text) {
  if (typeof text !== "string") return ["the reference prompt is not text"];
  const t = text.trim(), n = chars(t), out = [];
  if (n < PROMPT_MIN || n > PROMPT_MAX) out.push(`the reference prompt is ${n} characters; Evani.app takes plain text of ${PROMPT_MIN} to ${PROMPT_MAX} characters`);
  if (/[\r\n]/.test(t)) out.push("the reference prompt has a line break; Evani.app takes one plain paragraph");
  if (/\*\*|`|^\s*#|^\s*[-*] /m.test(t)) out.push("the reference prompt has Markdown marks (**, `, # or a list); Evani.app takes plain text");
  return out;
}

// references.json: a list of { name, link, learned }; every `learned` is one plain line of at most 240 characters.
// The wording matches Evani.App's refusal ("reference N", counted from 1), so an author can match the two.
export function referencesProblems(list) {
  if (!Array.isArray(list)) return ["references.json is not a list of references"];
  const out = [];
  list.forEach((r, i) => {
    const N = i + 1, l = r && r.learned;
    if (typeof l !== "string" || !l.trim()) { out.push(`reference ${N} in references.json: learned is missing: one plain line of up to ${LEARNED_MAX} characters: what you took from it, in your own words`); return; }
    if (/[\r\n]/.test(l)) out.push(`reference ${N} in references.json: learned has a line break: it must be one plain line of up to ${LEARNED_MAX} characters`);
    const n = chars(l.trim());
    if (n > LEARNED_MAX) out.push(`reference ${N} in references.json: learned is ${n} characters: it must be one plain line of up to ${LEARNED_MAX} characters`);
  });
  return out;
}

function main(argv) {
  const [what, file] = argv;
  if (!["references", "prompt"].includes(what) || !file) { console.error("usage: commons-text-limits.mjs references <references.json> | prompt <prompt.txt>"); return 2; }
  let raw;
  try { raw = fs.readFileSync(file, "utf8").replace(/^﻿/, ""); } catch (e) { console.error(`commons-text-limits: can't read ${file}: ${e.message}`); return 2; }
  let probs;
  if (what === "prompt") probs = promptProblems(raw);
  else { let j; try { j = JSON.parse(raw); } catch (e) { console.error(`commons-text-limits: ${file} is not JSON: ${e.message}`); return 2; } probs = referencesProblems(j); }
  for (const p of probs) console.log(p);
  if (!probs.length) console.log(`commons-text-limits: ${path.basename(file)} is within Evani.app's limits`);
  return probs.length ? 1 : 0;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exitCode = main(process.argv.slice(2));
