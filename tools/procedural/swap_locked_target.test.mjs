// node --test tools/procedural/swap_locked_target.test.mjs
// The swap of a locked target (swap_locked_target.mjs) on a copy of the real catalogue: it refuses while Evani.app
// still locks the old picture, changes nothing on a dry run, swaps exactly the asked assets' picture and words on
// --apply (the old picture kept byte for byte), says "already active" the second time, and writes the owner's seed.
// It also pins the checkout as it is now: the three scene pictures of 2026-11-14 active (Evani.app locks them), the old studio pictures kept.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import crypto from "node:crypto";
import { referenceFixture } from "./reference_fixture.mjs";
import { parseArgs, plan, apply, seed, shotSize, websiteKind } from "./swap_locked_target.mjs";

const MAN = "tools/procedural/audit/leaf_targets_2026_11_13/targets.json";
const MAN2 = "tools/procedural/audit/scene_targets_2026_11_14/targets.json";
const ROOT = await referenceFixture([MAN, MAN2], ["geometry-cube-cuboid"]);
const sha = f => crypto.createHash("sha256").update(fs.readFileSync(f)).digest("hex");
const M = JSON.parse(fs.readFileSync(path.join(ROOT, MAN), "utf8"));
const RC = JSON.parse(fs.readFileSync(path.join(ROOT, "catalog/procedural/ref_classes.json"), "utf8"));
const GRASS = "vegetation-short-grass", SCREE = "rocks-scree-slopes", OTHER = "apps/material-view/assets/proc-refs/geometry-cube-cuboid.jpg";

let n = 0;
function fixture() {
  const dir = path.join(ROOT, ".evani", "tmp", "swap-locked-target-test", process.pid + "-" + n++);
  fs.rmSync(dir, { recursive: true, force: true });
  const copy = rel => { const to = path.join(dir, rel); fs.mkdirSync(path.dirname(to), { recursive: true }); fs.copyFileSync(path.join(ROOT, rel), to); };
  ["catalog/procedural/references.json", "catalog/procedural/library.json", "catalog/procedural/ref_classes.json", OTHER].forEach(copy);
  // The fixture is the checkout as it was before the swap (2026-11-14): each catalogue picture the old one (kept in
  // superseded/ since), each target staged; the words are already the new ones, which the swap writes again unchanged.
  const m = JSON.parse(JSON.stringify(M));
  for (const T of Object.values(m.targets)) {
    copy(path.posix.join(path.posix.dirname(MAN), T.staged));
    if (T.status === "active") {
      const to = path.join(dir, T.old.catalogue);
      fs.mkdirSync(path.dirname(to), { recursive: true }); fs.copyFileSync(path.join(ROOT, path.dirname(MAN), T.superseded), to);
      T.status = "staged"; delete T.superseded;
    } else copy(T.old.catalogue);
  }
  fs.mkdirSync(path.dirname(path.join(dir, MAN)), { recursive: true });
  fs.writeFileSync(path.join(dir, MAN), JSON.stringify(m, null, 1) + "\n");
  return dir;
}
const snap = dir => { const out = {}; const walk = d => fs.readdirSync(d, { withFileTypes: true }).forEach(e => { const p = path.join(d, e.name); if (e.isDirectory()) walk(p); else out[path.relative(dir, p)] = sha(p); }); walk(dir); return out; };
const args = (dir, locked, extra = []) => parseArgs(["--root", dir, "--manifest", MAN, ...Object.entries(locked).flatMap(([a, s]) => ["--locked", a + "=" + s]), ...extra]);

test("the checkout now: both new pictures active (Evani.app locks them since 2026-11-13); the old pictures kept", () => {
  for (const [asset, T] of Object.entries(M.targets)) {
    assert.equal(T.status, "active", asset);
    assert.equal(sha(path.join(ROOT, path.dirname(MAN), T.staged)), T.sha256, asset + " staged picture");
    assert.equal(sha(path.join(ROOT, T.old.catalogue)), T.sha256, asset + " catalogue picture is the new locked one");
    assert.equal(sha(path.join(ROOT, path.dirname(MAN), T.superseded)), T.old.sha256, asset + " old picture kept byte for byte");
    assert.match(T.prompt, /subject-only framing\.$/, asset + " prompt is the corrected one");
    assert.doesNotMatch(T.prompt.replace(/Nothing else is in the picture:.*$/, "").replace(/the (horizon and the )?sky are above the top of the frame and never in the picture|the skyline and the sky are above the top of the frame and never in the picture/g, ""), /\bsky\b/, asset + " prompt names the sky only to keep it out");
  }
});

test("refused while Evani.app still locks the old picture, or another one; nothing changes", () => {
  const dir = fixture(), before = snap(dir);
  assert.throws(() => plan(parseArgs(["--root", dir, "--manifest", MAN])), /--locked/);
  const P = plan(args(dir, { [GRASS]: M.targets[GRASS].old.sha256, [SCREE]: "0".repeat(64) }));
  assert.equal(P.steps.length, 0);
  assert.match(P.refused[0], /still locks the old picture/);
  assert.match(P.refused[1], /neither the staged picture/);
  assert.deepEqual(snap(dir), before);
});

test("a dry run changes nothing; --apply swaps exactly the two pictures and their words, keeping the old pictures", () => {
  const dir = fixture(), before = snap(dir);
  const refs0 = JSON.parse(fs.readFileSync(path.join(dir, "catalog/procedural/references.json"), "utf8"));
  const lib0 = JSON.parse(fs.readFileSync(path.join(dir, "catalog/procedural/library.json"), "utf8"));
  const P = plan(args(dir, { [GRASS]: M.targets[GRASS].sha256, [SCREE]: M.targets[SCREE].sha256 }));
  assert.equal(P.refused.length, 0); assert.equal(P.steps.length, 2);
  assert.deepEqual(snap(dir), before, "planning writes nothing");
  apply(P);
  for (const [asset, T] of Object.entries(M.targets)) {
    assert.equal(sha(path.join(dir, T.old.catalogue)), T.sha256, asset + ": the catalogue picture is the staged one, byte for byte");
    assert.equal(sha(path.join(dir, path.dirname(MAN), "superseded", path.basename(T.old.catalogue))), T.old.sha256, asset + ": the old picture is kept, byte for byte");
  }
  assert.equal(sha(path.join(dir, OTHER)), before[path.normalize(OTHER)], "another asset's picture is untouched");
  const refs = JSON.parse(fs.readFileSync(path.join(dir, "catalog/procedural/references.json"), "utf8"));
  for (const k of Object.keys(refs0.assets)) {
    if (M.targets[k]) { assert.equal(refs.assets[k].note, M.targets[k].after.references_note); assert.deepEqual({ ...refs.assets[k], note: 0 }, { ...refs0.assets[k], note: 0 }); }
    else assert.deepEqual(refs.assets[k], refs0.assets[k], k + " is untouched");
  }
  const lib = JSON.parse(fs.readFileSync(path.join(dir, "catalog/procedural/library.json"), "utf8")), all = j => j.categories.flatMap(c => c.assets);
  const a0 = all(lib0), a1 = all(lib);
  a0.forEach((x, i) => {
    if (x.feature !== SCREE) return assert.deepEqual(a1[i], x, x.feature + " is untouched");
    assert.equal(a1[i].realism.note, M.targets[SCREE].after.references_note);
    assert.equal(a1[i].realism.reference_status, M.targets[SCREE].after.reference_status);
    assert.deepEqual({ ...a1[i], realism: { ...a1[i].realism, note: 0, reference_status: 0 } }, { ...x, realism: { ...x.realism, note: 0, reference_status: 0 } });
  });
  const m = JSON.parse(fs.readFileSync(path.join(dir, MAN), "utf8"));
  assert.equal(m.targets[GRASS].status, "active"); assert.equal(m.targets[SCREE].status, "active");
  assert.equal(m.targets[GRASS].superseded, "superseded/" + path.basename(M.targets[GRASS].old.catalogue));
  // the second run: already active, nothing to do
  const P2 = plan(args(dir, { [GRASS]: M.targets[GRASS].sha256, [SCREE]: M.targets[SCREE].sha256 }));
  assert.equal(P2.steps.length, 0); assert.equal(P2.refused.length, 0); assert.equal(P2.done.length, 2);
  fs.rmSync(dir, { recursive: true, force: true });
});

test("only the asked asset swaps; a catalogue picture changed since staging is refused", () => {
  const dir = fixture();
  apply(plan(args(dir, { [GRASS]: M.targets[GRASS].sha256 })));
  assert.equal(sha(path.join(dir, M.targets[SCREE].old.catalogue)), M.targets[SCREE].old.sha256, "Scree slopes is untouched");
  fs.writeFileSync(path.join(dir, M.targets[SCREE].old.catalogue), "not the picture");
  const before = snap(dir), P = plan(args(dir, { [SCREE]: M.targets[SCREE].sha256 }));
  assert.equal(P.steps.length, 0); assert.match(P.refused[0], /changed since it was staged/);
  assert.deepEqual(snap(dir), before);
  fs.rmSync(dir, { recursive: true, force: true });
});

test("the owner's seed file names the staged pictures and the corrected prompts", () => {
  const dir = fixture(), out = path.join(dir, "seed", "leaf-targets-seed.json");
  const items = seed(parseArgs(["--root", dir, "--manifest", MAN, "--seed", path.relative(dir, out)]));
  assert.deepEqual(items.map(x => x.asset + "@" + x.style).sort(), [SCREE + "@photoreal", GRASS + "@photoreal"]);
  const j = JSON.parse(fs.readFileSync(out, "utf8"));
  for (const it of j.items) {
    const T = M.targets[it.asset];
    assert.equal(sha(path.join(path.dirname(out), it.reference)), T.sha256);
    assert.equal(it.prompt, T.prompt); assert.equal(it.name, T.name); assert.equal(it.category, T.category);
    // the render size: 1536 wide in the picture's own shape (1651x953 -> 1536x886), the picture itself unchanged
    assert.equal(it.size, "1536x886", it.asset + " render size");
    assert.equal(it.size, shotSize(T.width, T.height));
    // the kind: judged as a scene from the staged camera in ref_classes.json (pitched down about 20 degrees, no horizon)
    const st = RC.assets[it.asset].staged;
    assert.deepEqual(Object.keys(it.kind), ["refClass", "framing", "views", "review", "scene"], "the order Evani.App's readKindRules keeps");
    assert.equal(it.kind.refClass, "scene"); assert.equal(it.kind.framing, "scene"); assert.equal(it.kind.views, 1);
    assert.deepEqual(it.kind.review, RC.classes.scene.review);
    assert.deepEqual(Object.keys(it.kind.scene), ["fov", "horizon", "pitch", "eye", "show", "time"]);
    assert.equal(it.kind.scene.pitch, -20); assert.equal(it.kind.scene.horizon, 1); assert.equal(it.kind.scene.fov, st.camera.fov); assert.equal(it.kind.scene.eye, 1.7);
    assert.ok(it.kind.scene.show.length <= 400 && st.show.startsWith(it.kind.scene.show), it.kind.scene.show);
    assert.equal(it.kind.scene.time, st.time);
    assert.match(T.prompt, /pitched down about 20 degrees/);
  }
  fs.rmSync(dir, { recursive: true, force: true });
});

test("the kind's pitch keeps the horizon out of the picture only at the picture's own shape", () => {
  // at 1536x886 the 60 degree view is about 36.8 degrees tall: pitched down 20, the horizon is above the top edge;
  // at the old 3:2 size (1536x1024) it would sit inside the frame, near the top
  assert.equal(websiteKind(ROOT, GRASS, "1536x886").scene.pitch, -20);
  assert.throws(() => websiteKind(ROOT, GRASS, "1536x1024"), /inside the picture/);
  assert.throws(() => websiteKind(ROOT, "geometry-cube-cuboid", "1536x886"), /not scene|staged|not in library/);
  assert.throws(() => shotSize(1024, 1536), /no usable render size/);
});

test("the scene targets of 2026-11-14 are active: the catalogue holds the locked scene pictures, the old studio pictures are kept, and the swap says already active", () => {
  const D = path.join(ROOT, path.dirname(MAN2));
  const M2 = JSON.parse(fs.readFileSync(path.join(ROOT, MAN2), "utf8"));
  assert.deepEqual(Object.keys(M2.targets).sort(), ["sky-volumetric-looking-clouds", "terrain-flat-terrain", "water-shorelines"]);
  // what Evani.app locks for each item since 2026-11-14 (its owner's Yes on the card): the staged picture's fingerprint
  const locked = { "terrain-flat-terrain": "e87e8c394b082ba5064ba214184c8880858264757afda4ede39ff5490a25bab4", "water-shorelines": "ae68a9c4903c0e3e74f5391c32138b7520eeb4b27d4dbb7ea3b20e3eb33aab49", "sky-volumetric-looking-clouds": "37017a6ed830448b9351c5dedb8f68df5bb4a29cf18f4d4afd2dca4ac34b3890" };
  // the lock each old picture had, for the refusal check below
  const was = { "terrain-flat-terrain": "fe488f60737cecc42aa872175eafa375bfd29f4f4c7a291035c08465e37da953", "water-shorelines": "7c60e8b51a516abd4544ea96ae71264f16191055bf5c085deafa845d151ed4ca", "sky-volumetric-looking-clouds": "0384fea10808044bc3b13cb7a2ec038fd0ee56d43c6a2bd9b0536f71c59634ed" };
  for (const [asset, T] of Object.entries(M2.targets)) {
    const b = fs.readFileSync(path.join(D, T.staged));
    assert.equal(T.status, "active", asset);
    assert.equal(T.sha256, locked[asset], asset + ": the website's lock");
    assert.equal(sha(path.join(D, T.staged)), T.sha256, asset);
    assert.equal(b.length, T.bytes, asset);
    assert.equal(b.readUInt32BE(0), 0x89504e47, asset + ": a PNG by its bytes, named .png");
    assert.deepEqual([b.readUInt32BE(16), b.readUInt32BE(20)], [T.width, T.height], asset);
    assert.equal(T.render_size, shotSize(T.width, T.height), asset);
    assert.equal(sha(path.join(ROOT, T.old.catalogue)), T.sha256, asset + ": the catalogue holds the locked scene picture, byte for byte");
    assert.equal(sha(path.join(D, T.superseded)), T.old.sha256, asset + ": the old studio picture is kept");
    assert.equal(T.old.lock || T.old.sha256, was[asset], asset + ": the website's lock of the old picture");
    assert.ok(T.prompt.length <= 1500 && !/studio photo of|neutral grey backdrop/i.test(T.prompt), asset);
    // the prompt's camera words agree with the kind the seed gives at the picture's render size
    const k = websiteKind(ROOT, asset, T.render_size), n = Math.round(Math.abs(k.scene.pitch));
    assert.ok(T.prompt.includes("tilted " + (k.scene.pitch > 0 ? "up" : "down") + " about " + n + " degrees"), asset + " " + k.scene.pitch);
  }
  assert.deepEqual(Object.fromEntries(Object.entries(M2.targets).map(([a, T]) => { const s = websiteKind(ROOT, a, T.render_size).scene; return [a, [s.fov, s.horizon, s.pitch]]; })),
    { "terrain-flat-terrain": [60, 0.74, -9.1], "water-shorelines": [60, 0.74, -9.1], "sky-volumetric-looking-clouds": [75, 0.14, 17.3] });
  // the old locks are refused (the website no longer holds them); the new ones are "already active", nothing to do
  const P = plan(parseArgs(["--root", ROOT, "--manifest", MAN2, ...Object.entries(was).flatMap(([a, s]) => ["--locked", a + "=" + s])]));
  assert.equal(P.steps.length, 0);
  assert.equal(P.refused.length, 3);
  for (const r of P.refused) assert.match(r, /still locks the old picture/);
  const P2 = plan(parseArgs(["--root", ROOT, "--manifest", MAN2, ...Object.entries(locked).flatMap(([a, s]) => ["--locked", a + "=" + s])]));
  assert.deepEqual([P2.refused, P2.steps, P2.done.length], [[], [], 3]);
});

test("pitchFor is Evani.App's pitchForHorizon at the picture's real shape (table; the tab's tilt words come from it)", async () => {
  const { pitchFor } = await import("./swap_locked_target.mjs");
  // Evani.App's platform/protocol/commons.ts pitchForHorizon(fovH, aspect, horizon), mirrored read-only; aspect is the frame's width / height
  const theirs = (fov, aspect, h) => -Math.round(((Math.atan((2 * h - 1) * (Math.tan((fov * Math.PI) / 360) / Math.max(0.1, aspect))) * 180) / Math.PI) * 10) / 10 || 0;
  const rows = [
    ["Rolling hills, two views at 1536x512: each panel 3:2", 60, 0.667, "768x512", -7.3],
    ["Rolling hills, the whole 1536x512 picture divided by its two views, (W/H)/2", 60, 0.667, "1536x512", null],
    ["Sun and moon discs, 1536x864", 60, 0.12, "1536x864", 13.9],
    ["Sun and moon discs without the real size (1536x1024 default): the known wrong 16.3", 60, 0.12, "1536x1024", 16.3],
    ["Sky dome, 1536x864", 90, 0.1, "1536x864", 24.2],
    ["Volumetric-looking clouds, 1536x864", 75, 0.14, "1536x864", 17.3],
    ["Flat terrain, 1536x886", 60, 0.74, "1536x886", -9.1],
    ["Distance fog, horizon at the middle", 60, 0.5, "1536x864", 0],
  ];
  for (const [what, fov, h, size, want] of rows) {
    const [w, hh] = size.split("x").map(Number), got = pitchFor(fov, h, size);
    assert.equal(got, theirs(fov, w / hh, h), what + ": the same number as Evani.App's formula");
    if (want != null) assert.equal(got, want, what);
  }
  // the whole 1536x512 picture of two views: its own aspect is 3, so the panel's 1.5 (= 3 / 2) is what the tilt needs
  assert.equal(pitchFor(60, 0.667, "1536x512"), theirs(60, 1536 / 512, 0.667));
  assert.notEqual(pitchFor(60, 0.667, "1536x512"), -7.3, "the whole picture's aspect (3) gives another tilt than a panel's (1.5)");
});
