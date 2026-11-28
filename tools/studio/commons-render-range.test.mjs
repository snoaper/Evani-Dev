// The shared render app (examples/proc-field/apps/commons-render, the page the Evani.commons server builds one asset
// per page) must draw as far as its cameras look. The kit's commons.rs `reach` raises `render.camera.far` to cover what
// the camera frames, but that param only exists with evani-render's `camera-range` feature: without it the far plane
// stays at the engine's fixed 1 km and `reach` silently does nothing. 2026-11-15 (first-view-empty): the mountains'
// two-view overview (orbit, 45 degrees down, about 8 km from a 4.4 km massif) came out one flat colour on the server's
// own single-asset build, so the server refused or mis-scored it. This test keeps the feature on.
//   node --test tools/studio/commons-render-range.test.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const read = (...p) => readFileSync(join(ROOT, ...p), "utf8");
const app = read("examples", "proc-field", "apps", "commons-render", "Cargo.toml");
// A dependency's `features = [...]` list (comments dropped), from `<name> = { ... }` up to its closing `] }`.
function features(toml, dep) {
  const at = toml.search(new RegExp(`^${dep.replace(/[-]/g, "\\-")}\\s*=\\s*\\{`, "m"));
  if (at < 0) return null;
  const rest = toml.slice(at).replace(/#[^\n]*/g, "");
  const m = rest.match(/features\s*=\s*\[([\s\S]*?)\]/);
  return m ? [...m[1].matchAll(/"([^"]+)"/g)].map((x) => x[1]) : [];
}

test("the kit raises the far plane through render.camera.far (so the render app must register it)", () => {
  const kit = read("examples", "proc-field", "kits", "evani-kit-proc-field", "src", "commons.rs");
  assert.match(kit, /reg\.id\("render\.camera\.far"\)/);
  // evani-render registers that param only under `camera-range`.
  assert.match(read("crates", "evani-render", "src", "camera_range.rs"), /FAR_PARAM: &str = "render\.camera\.far"/);
});

test("the shared render app builds evani-render with camera-range, so a landform kilometres across is not cut off at 1 km", () => {
  const f = features(app, "evani-render");
  assert.ok(f, "commons-render lists evani-render with features");
  assert.ok(f.includes("camera-range"), `evani-render features: ${f.join(", ")}`);
});

test("the shared render app's evani-fx follows the same planes (fog, decals, outline)", () => {
  const f = features(app, "evani-fx");
  assert.ok(f, "commons-render lists evani-fx with features");
  assert.ok(f.includes("camera-range"), `evani-fx features: ${f.join(", ")}`);
});
