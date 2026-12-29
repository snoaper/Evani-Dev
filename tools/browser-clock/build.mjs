// Offline packer for the Evani.Dev simulation clock. See docs/BROWSER_CLOCK.md.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../..");
const source = file => readFileSync(join(root, file), "utf8").replaceAll("\r\n", "\n");
const inputs = [
  "LICENSE", "crates/evani-core/src/time.rs",
  "tools/browser-clock/build.mjs", "tools/browser-clock/clock.rs",
  "tools/browser-clock/runtime.js", "tools/browser-clock/clock.d.mts",
];

function engineRevision() {
  const git = (...args) => execFileSync("git", args, { cwd: root, encoding: "utf8" }).trim();
  if (git("rev-parse", "--show-prefix")) {
    throw new Error("Use an Evani.Dev checkout so the clock records its own engine revision.");
  }
  const sha = git("rev-parse", "--verify", "HEAD");
  const dirty = git("status", "--porcelain", "--untracked-files=all", "--", ...inputs);
  return sha + (dirty ? "-dirty" : "");
}

function compile() {
  const args = [
    "tools/browser-clock/clock.rs", "--edition=2024", "--target=wasm32-unknown-unknown",
    "--crate-type=cdylib", "--cfg=evani_headless", "--remap-path-prefix", root + "=/evani",
    // Level 2 inlines away Rust panic paths. With -Oz these can outweigh the clock.
    "-Copt-level=2", "-Clto=fat", "-Ccodegen-units=1", "-Cpanic=abort", "-Cstrip=symbols",
    "-Clink-arg=-zstack-size=16384",
  ];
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
    throw new Error("The browser clock must be self-contained and free of checkout paths.");
  }
  return bytes;
}

// Synchronous for existing Node packers. A release can require a specific clean commit.
export function buildClock({ format = "esm", revision: expected } = {}) {
  if (format !== "esm" && format !== "inline") throw new RangeError("Use --format esm or inline");
  const revision = engineRevision();
  if (expected !== undefined && (expected !== revision || revision.endsWith("-dirty"))) {
    throw new Error(`Expected Evani.Dev ${expected}, found ${revision}`);
  }
  const wasm = compile().toString("base64");
  const code = source("tools/browser-clock/runtime.js");
  const notice = source("LICENSE").trimEnd();
  const target = format === "esm" ? "export const { createFixedStep, revision }" : ";globalThis.EvaniClock";
  return `/*! Evani.Dev browser clock ${revision}\n${notice}\n*/\n${target} = (\n${code}\n)("${revision}", "${wasm}");\n`;
}

function writeAtomic(path, data) {
  if (existsSync(path) && readFileSync(path, "utf8") === data) return;
  mkdirSync(dirname(path), { recursive: true });
  const dir = mkdtempSync(join(dirname(path), ".evani-clock-"));
  try {
    const tmp = join(dir, "output");
    writeFileSync(tmp, data);
    renameSync(tmp, path);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

if (process.argv[1] && existsSync(process.argv[1]) && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const { values } = parseArgs({ options: {
    format: { type: "string" }, out: { type: "string" }, revision: { type: "string" },
    types: { type: "boolean" },
  } });
  if (values.types && (values.format === "inline" || !values.out?.endsWith(".mjs"))) {
    throw new Error("--types requires ES module output with --out <name>.mjs");
  }
  const code = buildClock(values);
  if (values.types) {
    writeAtomic(resolve(values.out.slice(0, -4) + ".d.mts"), source("tools/browser-clock/clock.d.mts"));
  }
  if (values.out) writeAtomic(resolve(values.out), code);
  else process.stdout.write(code);
}
