#!/usr/bin/env node
// Style references (Chris, 2026-11-22: "the reverence style image is referenced
// when making images so that we continue to stay true to the original style and
// do not drift").
//
// Each art style WK01..WK24 (kits/evani-kit-material-view/data/styles.json) has
// one official style reference: its preview picture on https://evani.app/styles.
// The catalogue keeps a byte-identical copy in catalog/styles/refs/<id>.webp and
// each style's `style_ref` line records its path, SHA-256 and addresses.
// `cargo xtask check` errors when a style has none or a hash is off.
//
//   node tools/style-previews/refs.mjs            check only (exit 1 on a problem)
//   node tools/style-previews/refs.mjs --write [--from <folder>]
//       copy <folder>/<id>.webp (default .evani/style-previews/web, the gallery
//       import's web-size pictures, the same bytes evani.app serves) into
//       catalog/styles/refs/ and rewrite every `style_ref` line from the copies.
//       Run it after every gallery import or preview redo, in the same commit.
//
// Run from the engine root. Plain Node, no packages.
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

export const STYLES = "kits/evani-kit-material-view/data/styles.json";
export const REFS_DIR = "catalog/styles/refs";
export const PAGE = "https://evani.app/styles";
export const IMAGE_BASE = "https://evani.app/style-gallery/img";

export const sha256 = (path) => createHash("sha256").update(readFileSync(path)).digest("hex");

/** The `style_ref` value a style should carry, from its copy on disk. */
export function refFor(id) {
  const image = `${REFS_DIR}/${id}.webp`;
  return { image, sha256: sha256(image), url: `${PAGE}#${id}`, image_url: `${IMAGE_BASE}/${id}.webp` };
}

/** Every style id in styles.json, in order. */
export function styleIds(text = readFileSync(STYLES, "utf8")) {
  return JSON.parse(text).styles.map((s) => s.id);
}

/** Problems with the catalogue's style references (the same rules as the Rust check). */
export function problems() {
  const out = [];
  const styles = JSON.parse(readFileSync(STYLES, "utf8")).styles;
  for (const s of styles) {
    const r = s.style_ref;
    if (!r) { out.push(`${s.id}: no style_ref`); continue; }
    if (r.image !== `${REFS_DIR}/${s.id}.webp`) out.push(`${s.id}: image is ${r.image}, expected ${REFS_DIR}/${s.id}.webp`);
    if (r.url !== `${PAGE}#${s.id}`) out.push(`${s.id}: url is ${r.url}, expected ${PAGE}#${s.id}`);
    if (!existsSync(r.image)) { out.push(`${s.id}: ${r.image} is missing`); continue; }
    const h = sha256(r.image);
    if (h !== r.sha256) out.push(`${s.id}: ${r.image} hashes to ${h}, style_ref says ${r.sha256}`);
  }
  return out;
}

function write(from) {
  let text = readFileSync(STYLES, "utf8");
  mkdirSync(REFS_DIR, { recursive: true });
  for (const id of styleIds(text)) {
    const src = join(from, `${id}.webp`);
    if (!existsSync(src)) throw new Error(`${src} is missing: every style needs its web-size preview`);
    copyFileSync(src, `${REFS_DIR}/${id}.webp`);
    const eol = text.includes("\r\n") ? "\r" : "";
    const line = `      "style_ref": ${JSON.stringify(refFor(id)).replace(/,"/g, ', "').replace(/":/g, '": ')},${eol}`;
    const lines = text.split("\n");
    const at = lines.findIndex((l) => l.includes(`"id": "${id}"`));
    if (at < 0) throw new Error(`${id}: no line in ${STYLES}`);
    if (lines[at + 1].trimStart().startsWith('"style_ref"')) lines[at + 1] = line;
    else lines.splice(at + 1, 0, line);
    text = lines.join("\n");
  }
  JSON.parse(text);
  writeFileSync(STYLES, text);
}

const isMain = !!process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href;
if (isMain) {
  const args = process.argv.slice(2);
  if (args.includes("--write")) {
    const i = args.indexOf("--from");
    write(i >= 0 ? args[i + 1] : ".evani/style-previews/web");
  }
  const p = problems();
  for (const l of p) console.log(`style ref: ${l}`);
  console.log(p.length ? `${p.length} problem(s)` : `style refs: ${styleIds().length} styles, all match`);
  process.exit(p.length ? 1 : 0);
}
