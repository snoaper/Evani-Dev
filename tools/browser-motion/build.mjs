// Offline, opt-in locomotion for existing browser games. See docs/MOTION.md.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../..");
const files = ["LICENSE", "crates/evani-core/Cargo.toml", "crates/evani-core/src/lib.rs",
  "crates/evani-core/src/motion.rs", "tools/browser-motion/build.mjs", "tools/browser-motion/motion.rs",
  "tools/browser-motion/runtime.js", "tools/browser-motion/motion.d.mts"];
const api = {
  penguin: ["stepPenguin", "penguinGait"],
  husky: ["stepHusky"],
  trail: ["stepTrail"],
  hedgehog: ["stepHedgehog"],
  scurry: ["stepScurry"],
  lane: ["stepLane"],
  hop: ["stepHop"],
  crawl: ["stepCrawl"],
};
const source = file => readFileSync(file, "utf8").replaceAll("\r\n", "\n");

function select(profiles) {
  const keys = typeof profiles === "string" ? profiles.split(",").map(s => s.trim()) : profiles;
  const valid = Object.keys(api);
  if (!Array.isArray(keys) || !keys.length || !Array.from(keys).every(key => valid.includes(key))) {
    throw new RangeError("Select --profiles from " + valid.join(","));
  }
  return valid.filter(key => keys.includes(key));
}

// The JS facade, declarations and wasm exports must agree on the selection.
function selectedSource(file, selected) {
  const [header, ...chunks] = source(join(here, file)).split(/^\/\/ profile (\w+)$/m);
  const parts = new Map();
  for (let i = 0; i < chunks.length; i += 2) parts.set(chunks[i], chunks[i + 1].trim());
  const runner = selected.some(key => ["husky", "trail", "hedgehog"].includes(key));
  const sections = runner ? ["runner", ...selected] : selected;
  return [header.trim(), ...sections.map(name => {
    const part = parts.get(name);
    if (!part || api[name]?.some(fn => !part.includes("function " + fn + "("))) {
      throw new Error("Missing " + name + " in " + file);
    }
    return part;
  })].join("\n\n");
}

/** TypeScript companion to the ES module, including only the selected profiles. */
export function motionTypes(profiles) {
  return selectedSource("motion.d.mts", select(profiles)) + "\n";
}

function engineRevision() {
  const git = (...args) => execFileSync("git", ["--no-optional-locks", ...args],
    { cwd: root, encoding: "utf8" }).trim();
  if (git("rev-parse", "--show-prefix")) throw new Error("Build from an Evani.Dev Git checkout");
  const commit = git("rev-parse", "--verify", "HEAD");
  const dirty = git("status", "--porcelain", "--untracked-files=all", "--", ...files);
  return commit + (dirty ? "-dirty" : "");
}

function compile(selected) {
  const args = ["tools/browser-motion/motion.rs", "--edition=2024", "--target=wasm32-unknown-unknown",
    "--crate-type=cdylib", "--remap-path-prefix", root + "=/evani", ...selected.map(key => "--cfg=" + key),
    "-Copt-level=2", "-Clto=fat", "-Ccodegen-units=1", "-Cpanic=abort", "-Cstrip=symbols",
    "-Clink-arg=-zstack-size=16384"];
  // Even with -o -, rustc and rust-lld create intermediate files named
  // stdout.<crate>. Isolate each output so simultaneous packs cannot collide.
  const dir = mkdtempSync(join(tmpdir(), "lexi-wasm-"));
  const output = join(dir, "module.wasm");
  const run = exe => {
    execFileSync(exe, [...args, "-o", output], { cwd: root, stdio: ["ignore", "ignore", "inherit"] });
    return readFileSync(output);
  };
  let bytes;
  try {
    bytes = run(process.env.RUSTC || "rustc");
  } catch (error) {
    if (error.code !== "ENOENT" || process.env.RUSTC) throw error;
    const bin = process.platform === "win32" ? "rustc.exe" : "rustc";
    bytes = run(join(process.env.CARGO_HOME || join(homedir(), ".cargo"), "bin", bin));
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
  if (bytes.includes(root) || WebAssembly.Module.imports(new WebAssembly.Module(bytes)).length) {
    throw new Error("Motion must be self-contained and free of checkout paths");
  }
  return bytes.toString("base64");
}

/** Build one ES module or classic script. No profiles are included implicitly. */
export function buildMotion({ profiles, format = "esm", revision: expected } = {}) {
  const selected = select(profiles);
  if (format !== "esm" && format !== "inline") throw new RangeError("Use --format esm or inline");
  const revision = engineRevision();
  if (expected !== undefined && (expected !== revision || revision.endsWith("-dirty"))) {
    throw new Error(`Expected Evani.Dev ${expected}, found ${revision}`);
  }
  const names = ["revision", ...selected.flatMap(key => api[key])].join(", ");
  const target = format === "esm" ? `export const { ${names} }` : ";globalThis.EvaniMotion";
  const notice = source(join(root, "LICENSE")).trimEnd();
  const code = selectedSource("runtime.js", selected);
  const bytes = compile(selected);
  if (engineRevision() !== revision) throw new Error("Motion inputs changed during the build");
  return `/*! Evani.Dev browser motion ${revision}
${notice}
*/
${target} = /* @__PURE__ */ (() => {
const revision = "${revision}";
let instance;
function wasm() {
  if (instance) return instance;
  const bytes = Uint8Array.from(atob("${bytes}"), c => c.charCodeAt(0));
  instance = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
  return instance;
}

${code}
return Object.freeze({ ${names} });
})();
`;
}

function writeAtomic(file, data) {
  if (existsSync(file) && readFileSync(file, "utf8") === data) return;
  mkdirSync(dirname(file), { recursive: true });
  const dir = mkdtempSync(join(dirname(file), ".evani-motion-"));
  try {
    const tmp = join(dir, "output");
    writeFileSync(tmp, data);
    renameSync(tmp, file);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

if (process.argv[1] && existsSync(process.argv[1]) && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const { values } = parseArgs({ options: {
    profiles: { type: "string" }, format: { type: "string" }, revision: { type: "string" },
    out: { type: "string" }, types: { type: "boolean" },
  } });
  if (values.types && (values.format === "inline" || !values.out?.endsWith(".mjs"))) {
    throw new Error("--types requires ES module output with --out <name>.mjs");
  }
  const code = buildMotion(values);
  if (values.types) {
    writeAtomic(resolve(values.out.slice(0, -4) + ".d.mts"), motionTypes(values.profiles));
  }
  if (values.out) writeAtomic(resolve(values.out), code);
  else process.stdout.write(code);
}
