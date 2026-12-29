// Check the public API from a downstream Rust crate, including its absence.
// `cargo test` alone only compiles the currently selected feature set.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { dirname } from "node:path";
import { fileURLToPath } from "node:url";

const cwd = fileURLToPath(new URL("../../", import.meta.url));
const input = "use evani_core::motion::{penguin_gait, Gait}; pub fn walk() -> Gait { penguin_gait(1.0, 7.2) }";
for (const enabled of [false, true]) {
  const args = ["check", "--locked", "--lib", "-p", "evani-core", "--message-format=json"];
  if (enabled) args.push("--features", "motion");
  const records = execFileSync("cargo", args, { cwd, encoding: "utf8" }).trim().split("\n").map(line => JSON.parse(line));
  const core = records.find(row => row.reason === "compiler-artifact" && row.target.name === "evani_core");
  assert.ok(core);
  assert.equal(core.features.includes("motion"), enabled);
  const meta = core.filenames.find(path => path.endsWith(".rmeta"));
  assert.ok(meta);
  // Cargo can place each dependency in a different output directory.
  // Trust the compiler artifacts from this invocation, including proc macros.
  const dirs = new Set(records.filter(row => row.reason === "compiler-artifact")
    .flatMap(row => row.filenames.map(file => dirname(file))));
  const check = spawnSync(process.env.RUSTC || "rustc", [
    "--edition=2024", "--crate-type=lib", "--emit=metadata", "--extern", "evani_core=" + meta,
    ...Array.from(dirs, dir => "-Ldependency=" + dir), "-o", "-", "-",
  ], { cwd, input });
  assert.equal(check.status, enabled ? 0 : 1, check.stderr.toString());
  if (!enabled) assert.match(check.stderr.toString(), /E0432[\s\S]*evani_core::motion/);
  console.log("evani_core::motion " + (enabled ? "available with motion" : "absent by default"));
}
