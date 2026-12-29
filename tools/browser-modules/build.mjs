// Build only the ES modules selected by a host. Nothing here runs in the game.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync,
  realpathSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { buildClock } from "../browser-clock/build.mjs";
import * as movement from "../browser-motion/build.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const text = path => readFileSync(join(root, path), "utf8").replaceAll("\r\n", "\n");
const plain = Object.freeze({
  batches: "tools/browser-scene/batches.mjs",
  "body-clearance": "tools/browser-gameplay/body-clearance.mjs",
  contacts: "tools/browser-gameplay/contacts.mjs",
  controls: "tools/browser-input/controls.mjs",
  effects: "tools/browser-audio/effects.mjs",
  framing: "tools/browser-camera/framing.mjs",
  group: "tools/browser-gameplay/group.mjs",
  guidance: "tools/browser-gameplay/guidance.mjs",
  "haptics-reset": "tools/browser-input/haptics-reset.mjs",
  lifecycle: "tools/browser-gameplay/lifecycle.mjs",
  menu: "tools/browser-input/menu.mjs",
  mixer: "tools/browser-audio/mixer.mjs",
  progress: "tools/browser-gameplay/progress.mjs",
  replay: "tools/browser-input/replay.mjs",
  "ride-transfer": "tools/browser-gameplay/ride-transfer.mjs",
  route: "tools/browser-gameplay/route.mjs",
  story: "tools/browser-audio/story.mjs",
  tether: "tools/browser-gameplay/tether.mjs",
});
export const availableModules = Object.freeze(["clock", ...Object.keys(plain)]);
export const availableMotion = Object.freeze([
  "crawl", "hedgehog", "hop", "husky", "lane", "penguin", "scurry", "trail",
]);
const hash = body => createHash("sha256").update(body).digest("hex");
const manifestName = "evani-modules.json";

function names(input, label) {
  const entries = typeof input === "string" ? input.split(",").map(s => s.trim()) : input;
  if (!Array.isArray(entries) || !Array.from(entries).every(s => typeof s === "string" && /^[a-z][a-z0-9-]*$/.test(s))) {
    throw new TypeError("Expected an array or comma-separated list of " + label);
  }
  if (entries.length !== new Set(entries).size) throw new RangeError("Duplicate " + label);
  return [...entries].sort();
}

function checkout(modules, motion) {
  const git = (...args) => execFileSync("git", ["--no-optional-locks", ...args],
    { cwd: root, encoding: "utf8" }).trim();
  if (git("rev-parse", "--show-prefix")) throw new Error("Build from an Evani.Dev Git checkout");
  const head = git("rev-parse", "--verify", "HEAD");
  const paths = ["LICENSE", "tools/browser-modules/build.mjs"];
  for (const name of modules) {
    if (name === "clock") paths.push("tools/browser-clock", "crates/evani-core/src/time.rs");
    else paths.push(plain[name]);
  }
  if (motion.length) paths.push("tools/browser-motion", "crates/evani-core/src/motion.rs",
    "crates/evani-core/src/lib.rs", "crates/evani-core/Cargo.toml");
  const dirty = git("status", "--porcelain", "--untracked-files=all", "--", ...paths);
  return head + (dirty ? "-dirty" : "");
}

/**
 * Pure selection from a checkout. A host can bundle each selected file in
 * memory. An empty selection contains no runtime, clock or WebAssembly.
 */
export function buildModules({ modules = [], motion = [], revision: expected, types = false } = {}) {
  const requested = names(modules, "modules"), profiles = names(motion, "motion profiles");
  // Sweeping moving segments needs the same point/segment contact calculation.
  // Record this edge so the host can see the complete footprint of a selection.
  const dependencies = requested.includes("body-clearance") && !requested.includes("contacts")
    ? ["contacts"] : [];
  const selected = [...requested, ...dependencies].sort();
  if (typeof types !== "boolean") throw new TypeError("types must be a boolean");
  for (const name of selected) {
    if (!availableModules.includes(name)) throw new RangeError("Unknown browser module " + name);
  }
  for (const name of profiles) {
    if (!availableMotion.includes(name)) throw new RangeError("Unknown motion profile " + name);
  }
  const revision = checkout(selected, profiles);
  if (expected !== undefined && (expected !== revision || revision.endsWith("-dirty"))) {
    throw new Error("Expected a clean Evani.Dev " + expected + ", found " + revision);
  }
  const files = new Map();
  const notice = "/*! Evani.Dev " + revision + "\n" + text("LICENSE").trimEnd() + "\n*/\n";
  for (const id of selected) {
    if (id === "clock") {
      files.set("clock.mjs", buildClock({ revision: expected }));
      if (types) files.set("clock.d.mts", text("tools/browser-clock/clock.d.mts"));
    } else {
      files.set(id + ".mjs", notice + text(plain[id]));
    }
  }
  if (profiles.length) {
    files.set("motion.mjs", movement.buildMotion({ profiles, revision: expected }));
    if (types) files.set("motion.d.mts", movement.motionTypes(profiles));
  }
  if (checkout(selected, profiles) !== revision) throw new Error("Engine inputs changed during build");
  const inventory = Object.fromEntries([...files].map(([name, body]) =>
    [name, { bytes: Buffer.byteLength(body), sha256: hash(body) }]));
  const manifest = { version: 1, revision, modules: selected, requested, dependencies, motion: profiles, files: inventory };
  return { revision, files, manifest };
}

// Refuse to replace hand edits, symlinks and files outside this tool's ownership.
function verifyPrevious(out) {
  if (!lstatSync(out).isDirectory()) throw new Error("Expected a dedicated output directory");
  const contents = readdirSync(out);
  if (!contents.length) return;
  const path = join(out, manifestName);
  if (!contents.includes(manifestName) || !lstatSync(path).isFile()) {
    throw new Error("Refusing to overwrite an unmanaged output directory");
  }
  const before = JSON.parse(readFileSync(path, "utf8"));
  const allowed = new Set([...availableModules.map(id => id + ".mjs"), "motion.mjs", "motion.d.mts", "clock.d.mts"]);
  if (before.version !== 1 || contents.length !== Object.keys(before.files).length + 1) {
    throw new Error("Unexpected files in module output");
  }
  for (const name of contents) {
    if (name === manifestName) continue;
    const p = join(out, name);
    if (!allowed.has(name) || !Object.hasOwn(before.files, name) || !lstatSync(p).isFile() ||
        hash(readFileSync(p)) !== before.files[name].sha256) {
      throw new Error("Preserve changed or unmanaged output " + name);
    }
  }
}

/** Replace the complete selection, so disabling a module also removes its bytes. */
export function emitModules(outDir, options) {
  if (typeof outDir !== "string" || !outDir.trim()) throw new TypeError("Expected an output directory");
  const out = resolve(outDir), parent = dirname(out);
  const built = buildModules(options);
  mkdirSync(parent, { recursive: true });
  const work = mkdtempSync(join(parent, ".evani-select-"));
  const next = join(work, "next"), old = join(work, "old");
  let preserve = false;
  try {
    mkdirSync(next);
    for (const [name, body] of built.files) writeFileSync(join(next, name), body);
    writeFileSync(join(next, manifestName), JSON.stringify(built.manifest, null, 2) + "\n");
    if (lstatSync(out, { throwIfNoEntry: false })) {
      verifyPrevious(out);
      renameSync(out, old);
    }
    try { renameSync(next, out); }
    catch (error) {
      if (existsSync(old)) {
        preserve = true;
        renameSync(old, out);
        preserve = false;
      }
      throw error;
    }
    return built.manifest;
  } finally {
    if (!preserve) rmSync(work, { recursive: true, force: true });
  }
}

if (process.argv[1] && existsSync(process.argv[1]) && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const { values } = parseArgs({ options: {
    modules: { type: "string" }, motion: { type: "string" }, revision: { type: "string" },
    types: { type: "boolean" }, out: { type: "string" }, list: { type: "boolean" },
  } });
  if (values.list) process.stdout.write("--modules " + availableModules.join(",") +
    "\n--motion " + availableMotion.join(",") + "\n");
  else process.stdout.write(JSON.stringify(emitModules(values.out, values), null, 2) + "\n");
}
