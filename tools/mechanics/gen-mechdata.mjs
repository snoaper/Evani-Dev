// The Evani.commons tab's copy of the starter mechanics (docs/MECHANICS.md).
// Reads catalog/mechanics/mechanics.json (the starters, their spec lines and
// run marks, the five code-review checks) and crates/evani-mechanics/Cargo.toml
// (which starters are built: one Cargo feature each) and writes
//   tools/evani-commons-tab/mechdata.js   (window.ASMECH)
// The tab reads the mechanics only from there (mechanics.js `mechLoad`).
//
//   node tools/mechanics/gen-mechdata.mjs           write it
//   node tools/mechanics/gen-mechdata.mjs --check   exit 1 when it is out of date (nothing is written)
//
// `cargo xtask check` holds the file to the catalogue and the crate too
// (tools/evani-guide/src/mechanics.rs: its `catalogue_sha256` and `built`).
// Test: node --test tools/mechanics/gen-mechdata.test.mjs
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { crateFeatures } from "./mech-check.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
export const CATALOGUE = "catalog/mechanics/mechanics.json";
export const CRATE_TOML = "crates/evani-mechanics/Cargo.toml";
export const OUT = "tools/evani-commons-tab/mechdata.js";

const sha256 = (text) => createHash("sha256").update(text, "utf8").digest("hex");
/** The catalogue's text as it is hashed: line ends as LF, so a checkout with CRLF gives the same hash. */
export const catalogueText = (text) => String(text).replace(/\r\n/g, "\n");

/**
 * What a code review holds one mechanic to, as one hash: its spec lines, its
 * run marks and the review checks. A review counts only while this is the
 * hash it was made against (the tab records it with each review).
 */
export function specHash(m, checks) {
  return sha256(JSON.stringify({ id: m.id, spec: m.spec, run: m.run, checks: checks.map((c) => [c.id, c.what]) }));
}

/** The tab's data: every catalogue mechanic, each marked built or not, with its spec hash. */
export function mechData(catalogueRaw, cargoToml) {
  const cat = JSON.parse(catalogueRaw);
  const checks = ((cat.review || {}).checks || []).map((c) => ({ id: String(c.id), what: String(c.what) }));
  const features = crateFeatures(cargoToml);
  const mechanics = (cat.mechanics || []).map((m) => ({
    id: m.id,
    name: m.name,
    group: m.group,
    stage: m.stage,
    summary: m.summary,
    feature: m.feature,
    scene: m.scene,
    placeholder: m.placeholder,
    controls: m.controls,
    spec: m.spec,
    run: m.run,
    built: features.includes(m.id),
    source: "crates/evani-mechanics/src/" + m.id + ".rs",
    spec_sha256: specHash(m, checks),
  }));
  return {
    version: 1,
    built_from: CATALOGUE + " + " + CRATE_TOML,
    catalogue_sha256: sha256(catalogueText(catalogueRaw)),
    built: mechanics.filter((m) => m.built).map((m) => m.id),
    review: { kind: String((cat.review || {}).kind || ""), checks },
    scenes: cat.scenes || {},
    mechanics,
  };
}

/** The file's text. */
export function mechDataJs(data) {
  return (
    "/* Evani.commons starter mechanics: written by tools/mechanics/gen-mechdata.mjs from " +
    CATALOGUE +
    " and\n   " +
    CRATE_TOML +
    " (which starters are built). Do not edit by hand: change the catalogue or the crate and run the script. */\n" +
    "window.ASMECH = " +
    JSON.stringify(data) +
    ";\n"
  );
}

function main() {
  const text = mechDataJs(mechData(readFileSync(join(ROOT, CATALOGUE), "utf8"), readFileSync(join(ROOT, CRATE_TOML), "utf8")));
  const file = join(ROOT, OUT);
  const have = existsSync(file) ? readFileSync(file, "utf8").replace(/\r\n/g, "\n") : "";
  if (process.argv.includes("--check")) {
    if (have !== text) {
      console.error(OUT + " is out of date: run `node tools/mechanics/gen-mechdata.mjs`");
      process.exit(1);
    }
    console.log(OUT + " is up to date");
    return;
  }
  if (have === text) {
    console.log(OUT + " is up to date");
    return;
  }
  writeFileSync(file, text);
  console.log("wrote " + OUT);
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) main();
