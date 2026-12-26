// node --test tools/studio/server-views.test.mjs (also run by `cargo test -p evani-xtask commons`).
// The server views must stay the server's: view0 and the seed-1 draws below were taken from Evani.App's own
// drawPlan (platform/server/src/commons.ts, bundled and run on 2026-11-11: equal for seeds 1, 2, 7, 12345,
// 987654321 and 4294967295).
import { test } from "node:test";
import assert from "node:assert/strict";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { objectPlan, shotsFile, SERVER_BASE, SERVER_SIZE, VIEW_NAMES, DEFAULT_CAMERA, CAMERA_RANGES, readCameraParams, referenceCamera, referenceStudio, readStudio, studioParams, STUDIO_RANGES, referenceShotSize, resolveObject, tunedAssets, stagingProblems, buildHasStaging, resolvedLine, studioPictureProblems, floorGrey, SET_TOL } from "./server-views.mjs";
import { encodePng } from "./visual-review.mjs";
import { spawnSync } from "node:child_process";
import { mkdtempSync, writeFileSync, rmSync, mkdirSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";

const P = "kit.proc_field.";
const view = (yaw, pitch, dist, sunYaw, sunPitch) => ({
  [P + "cam_free"]: 1, [P + "sun_free"]: 1, [P + "cam_yaw_deg"]: yaw, [P + "cam_pitch_deg"]: pitch,
  [P + "cam_dist_scale"]: dist, [P + "sun_yaw_deg"]: sunYaw, [P + "sun_pitch_deg"]: sunPitch,
});

test("seed 1 is the server's own plan, view for view", () => {
  assert.deepEqual(objectPlan(1), [
    { name: "view0", params: view(0, 20, 1, 135, 40) },
    { name: "low", params: view(-1.9, 4.3, 1, 135, 40) },
    { name: "behind", params: view(182.8, 20, 1, 135, 40) },
    { name: "close", params: view(16.9, 20, 0.695, 135, 40) },
    { name: "edge", params: view(90, 8, 1, 135, 40) },
    { name: "light", params: view(0, 20, 1, 258, 36.4) },
  ]);
});

test("view0 is the server's default camera for every seed; the hidden views keep its ranges", () => {
  assert.deepEqual(SERVER_BASE, { cam_yaw_deg: 0, cam_pitch_deg: 20, cam_dist_scale: 1, sun_yaw_deg: 135, sun_pitch_deg: 40 });
  assert.equal(SERVER_SIZE, "1536x1024");
  for (let seed = 1; seed < 400; seed += 7) {
    const p = Object.fromEntries(objectPlan(seed).map((v) => [v.name, v.params]));
    assert.deepEqual(Object.keys(p), VIEW_NAMES);
    assert.deepEqual(p.view0, view(0, 20, 1, 135, 40));
    assert.ok(p.low[P + "cam_pitch_deg"] >= 4 && p.low[P + "cam_pitch_deg"] <= 12);
    assert.ok(Math.abs(p.low[P + "cam_yaw_deg"]) <= 30);
    assert.ok(p.behind[P + "cam_yaw_deg"] >= 150 && p.behind[P + "cam_yaw_deg"] <= 210);
    assert.ok(p.close[P + "cam_dist_scale"] >= 0.55 && p.close[P + "cam_dist_scale"] <= 0.7);
    assert.deepEqual(p.edge, view(90, 8, 1, 135, 40));
    assert.ok(p.light[P + "sun_yaw_deg"] >= 225 && p.light[P + "sun_yaw_deg"] <= 285);
    assert.ok(p.light[P + "sun_pitch_deg"] >= 20 && p.light[P + "sun_pitch_deg"] <= 50);
    assert.deepEqual(objectPlan(seed), objectPlan(seed), "the same seed draws the same views");
  }
});

test("a held reference camera moves view0 and the views drawn round it", () => {
  const cam = { cam_yaw_deg: 30, cam_pitch_deg: 14, cam_dist_scale: 0.8, sun_yaw_deg: 100, sun_pitch_deg: 50 };
  const p = Object.fromEntries(objectPlan(1, cam).map((v) => [v.name, v.params]));
  assert.deepEqual(p.view0, view(30, 14, 0.8, 100, 50));
  assert.deepEqual(p.edge, view(120, 8, 0.8, 100, 50));
});

test("the shots file shoots every view with the asset, one PNG each", () => {
  const s = shotsFile(objectPlan(1));
  assert.deepEqual(s.map((x) => x.file), VIEW_NAMES.map((n) => n + ".png"));
  for (const x of s) {
    assert.equal(x.view, 0);
    assert.equal(x.params[P + "subject_off"], 0);
    assert.equal(x.params[P + "cam_free"], 1);
  }
});

// Per-item reference camera (Evani.App commit 7387cee2, platform/server/src/commons.ts: DEFAULT_CAMERA, CAMERA_RANGES,
// readCameraParams, drawPlan with the item's camera as base; run on 2026-11-11 for the seeds below).
const PEBBLES = { cam_yaw_deg: 0, cam_pitch_deg: 14, cam_dist_scale: 0.55 };

test("the server's default camera and camera ranges", () => {
  assert.equal(SERVER_BASE, DEFAULT_CAMERA);
  assert.deepEqual(CAMERA_RANGES, { cam_yaw_deg: [-360, 360], cam_pitch_deg: [-10, 85], cam_dist_scale: [0.3, 3], sun_yaw_deg: [-360, 360], sun_pitch_deg: [5, 89], cam_aim_y: [-1, 1], cam_lens_deg: [10, 90] });
});

test("a camera's aim and lens go on every view only when it sets them", () => {
  const cam = { cam_pitch_deg: 14, cam_aim_y: -0.2, cam_lens_deg: 24 };
  assert.deepEqual(readCameraParams(cam), { ...DEFAULT_CAMERA, cam_pitch_deg: 14, cam_aim_y: -0.2, cam_lens_deg: 24 });
  for (const bad of [{ cam_aim_y: 1.2 }, { cam_aim_y: -1.01 }, { cam_lens_deg: 9 }, { cam_lens_deg: 91 }, { cam_lens_deg: "24" }]) assert.equal(readCameraParams(bad), null, JSON.stringify(bad));
  for (const v of objectPlan(7, cam)) {
    assert.equal(v.params[P + "cam_aim_y"], -0.2, v.name);
    assert.equal(v.params[P + "cam_lens_deg"], 24, v.name);
  }
  // Without them the plan is the one it was (the server's, pinned above).
  for (const v of objectPlan(7, { cam_pitch_deg: 14 })) assert.ok(!(P + "cam_aim_y" in v.params) && !(P + "cam_lens_deg" in v.params));
});

test("an object's studio is read in range and goes on every view as the render app's params", () => {
  assert.deepEqual(STUDIO_RANGES, { backdrop_grey: [40, 230], floor_grey: [40, 230], warmth: [-40, 40] });
  assert.deepEqual(readStudio({ backdrop_grey: 153.5, floor_grey: 149 }), { backdrop_grey: 153.5, floor_grey: 149, warmth: 0 });
  assert.deepEqual(readStudio({ backdrop_grey: 40, floor_grey: 230, warmth: -40 }), { backdrop_grey: 40, floor_grey: 230, warmth: -40 });
  for (const bad of [null, [], {}, { backdrop_grey: 150 }, { floor_grey: 150 }, { backdrop_grey: 39, floor_grey: 150 }, { backdrop_grey: 150, floor_grey: 231 }, { backdrop_grey: 150, floor_grey: 150, warmth: 41 }, { backdrop_grey: "150", floor_grey: 150 }, { backdrop_grey: 150, floor_grey: 150, key: 1 }])
    assert.equal(readStudio(bad), null, JSON.stringify(bad));
  assert.deepEqual(studioParams({ backdrop_grey: 170.84, floor_grey: 145.4, warmth: 9.7 }), { [P + "studio_backdrop"]: 170.8, [P + "studio_floor"]: 145.4, [P + "studio_warmth"]: 9.7 });
  assert.deepEqual(studioParams(null), {});
  const st = { backdrop_grey: 134.5, floor_grey: 142.5, warmth: 1 };
  for (const v of objectPlan(3, null, st)) {
    assert.equal(v.params[P + "studio_backdrop"], 134.5, v.name);
    assert.equal(v.params[P + "studio_floor"], 142.5, v.name);
    assert.equal(v.params[P + "studio_warmth"], 1, v.name);
  }
  // No studio: the plan is the server's, pinned above.
  assert.deepEqual(objectPlan(1, null, null), objectPlan(1));
  assert.deepEqual(objectPlan(1, null, { backdrop_grey: 300, floor_grey: 1 }), objectPlan(1), "an unusable studio is left out");
});

test("a camera is read as the server reads it: missing values the default's, one out of range refused", () => {
  assert.deepEqual(readCameraParams(PEBBLES), { ...PEBBLES, sun_yaw_deg: 135, sun_pitch_deg: 40 });
  for (const bad of [null, undefined, [], {}, { cam_fov: 30 }, { cam_pitch_deg: "14" }, { cam_pitch_deg: 86 }, { cam_pitch_deg: -10.5 }, { cam_dist_scale: 0.29 }, { cam_dist_scale: 3.1 }, { cam_yaw_deg: 361 }, { sun_pitch_deg: 4 }, { sun_pitch_deg: 90 }, { sun_yaw_deg: -400 }, { ...PEBBLES, cam_dist_scale: Infinity }])
    assert.equal(readCameraParams(bad), null, JSON.stringify(bad));
  assert.deepEqual(readCameraParams({ cam_pitch_deg: -10, cam_dist_scale: 3, sun_pitch_deg: 89, sun_yaw_deg: -360 }), { cam_yaw_deg: 0, cam_pitch_deg: -10, cam_dist_scale: 3, sun_yaw_deg: -360, sun_pitch_deg: 89 });
  // An unusable camera shoots the server's default plan, as the server does.
  assert.deepEqual(objectPlan(1, { cam_pitch_deg: 99 }), objectPlan(1));
});

test("Pebbles' camera, seed 1: the server's own plan view for view", () => {
  assert.deepEqual(objectPlan(1, PEBBLES), [
    { name: "view0", params: view(0, 14, 0.55, 135, 40) },
    { name: "low", params: view(-1.9, 4.3, 0.55, 135, 40) },
    { name: "behind", params: view(182.8, 14, 0.55, 135, 40) },
    { name: "close", params: view(16.9, 14, 0.382, 135, 40) },
    { name: "edge", params: view(90, 8, 0.55, 135, 40) },
    { name: "light", params: view(0, 14, 0.55, 258, 36.4) },
  ]);
});

test("a held camera: view0 is it for every seed and the hidden views keep the server's ranges round it", () => {
  for (const cam of [PEBBLES, { cam_yaw_deg: 30, cam_pitch_deg: 6, cam_dist_scale: 2, sun_yaw_deg: 100, sun_pitch_deg: 50 }]) {
    const b = readCameraParams(cam);
    for (let seed = 1; seed < 400; seed += 7) {
      const p = Object.fromEntries(objectPlan(seed, cam).map((v) => [v.name, v.params]));
      const near = (a, lo, hi) => a >= lo - 0.051 && a <= hi + 0.051;
      assert.deepEqual(p.view0, view(b.cam_yaw_deg, b.cam_pitch_deg, b.cam_dist_scale, b.sun_yaw_deg, b.sun_pitch_deg));
      assert.ok(near(p.low[P + "cam_pitch_deg"], 4, 12));
      assert.ok(near(p.low[P + "cam_yaw_deg"], b.cam_yaw_deg - 30, b.cam_yaw_deg + 30));
      assert.equal(p.low[P + "cam_dist_scale"], b.cam_dist_scale);
      assert.ok(near(p.behind[P + "cam_yaw_deg"], b.cam_yaw_deg + 150, b.cam_yaw_deg + 210));
      assert.equal(p.behind[P + "cam_pitch_deg"], b.cam_pitch_deg);
      assert.ok(p.close[P + "cam_dist_scale"] >= b.cam_dist_scale * 0.55 - 0.001 && p.close[P + "cam_dist_scale"] <= b.cam_dist_scale * 0.7 + 0.001);
      assert.ok(near(p.close[P + "cam_yaw_deg"], b.cam_yaw_deg - 20, b.cam_yaw_deg + 20));
      assert.deepEqual(p.edge, view(b.cam_yaw_deg + 90, Math.min(b.cam_pitch_deg, 8), b.cam_dist_scale, b.sun_yaw_deg, b.sun_pitch_deg));
      assert.ok(near(p.light[P + "sun_yaw_deg"], b.sun_yaw_deg + 90, b.sun_yaw_deg + 150));
      assert.ok(near(p.light[P + "sun_pitch_deg"], 20, 50));
      assert.equal(p.light[P + "cam_dist_scale"], b.cam_dist_scale);
    }
  }
});

test("the public index supplies the shot size only when the picture is absent", () => {
  const root = mkdtempSync(join(tmpdir(), "server-ref-"));
  try {
    const catalog = join(root, "catalog", "procedural");
    const refs = join(root, "apps", "material-view", "assets", "proc-refs");
    mkdirSync(catalog, { recursive: true });
    mkdirSync(refs, { recursive: true });
    const reference = "proc-refs/example.png";
    writeFileSync(join(catalog, "references.json"), JSON.stringify({ assets: { example: { reference } } }));
    assert.equal(referenceShotSize(root, "example"), SERVER_SIZE);
    writeFileSync(join(refs, "index.json"), JSON.stringify({ references: { [reference]: { size: "1536x864" } } }));
    assert.equal(referenceShotSize(root, "example"), "1536x864");
    writeFileSync(join(refs, "example.png"), encodePng(8, 8, Buffer.alloc(8 * 8 * 4)));
    assert.equal(referenceShotSize(root, "example"), "1536x1536");
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("shoot and plan take the asset's camera, studio and shape from catalog/procedural/references.json", () => {
  const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
  // Measured against each reference picture (2026-11-11, docs/EVANI_COMMONS.md "Per-object studio").
  const pebbles = { cam_yaw_deg: 0, cam_pitch_deg: 14, cam_dist_scale: 0.57, cam_aim_y: -0.09 };
  assert.deepEqual(referenceCamera(root, "rocks-pebbles@photoreal"), readCameraParams(pebbles));
  assert.deepEqual(referenceCamera(root, "rocks-pebbles"), readCameraParams(pebbles));
  assert.deepEqual(referenceStudio(root, "rocks-pebbles"), { backdrop_grey: 134.5, floor_grey: 142.5, warmth: 1 });
  assert.deepEqual(referenceStudio(root, "geometry-cube-cuboid@photoreal"), { backdrop_grey: 170.8, floor_grey: 145.4, warmth: 9.7 });
  assert.equal(referenceCamera(root, "geometry-cube-cuboid").sun_yaw_deg, 33);
  assert.equal(referenceShotSize(root, "geometry-cube-cuboid@photoreal"), "1536x864", "the cube's reference is 16:9");
  assert.equal(referenceShotSize(root, "rocks-pebbles"), "1536x1024");
  assert.equal(referenceShotSize(root, "no-such-asset"), "1536x1024");
  assert.equal(referenceCamera(root, "geometry-cone@photoreal"), null, "no camera held: the server's default");
  assert.equal(referenceStudio(root, "terrain-mountains"), null, "a scene's reference has no studio");
  assert.equal(referenceCamera(root, "no-such-asset"), null);
  assert.equal(referenceCamera(root, undefined), null);
});

// Regression (2026-11-11, column 71): the website showed Pebbles from the server's default camera on the outdoor sky.
// Every object with a tuned camera must resolve to that camera, its own studio and the grey studio sweep (staging auto),
// and the checks must catch the default camera or the sky coming back.
const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const here = dirname(fileURLToPath(import.meta.url));

test("Pebbles, the cube and the oak resolve to their tuned camera, their studio and the grey sweep, never the default or the sky", () => {
  const tuned = tunedAssets(ROOT);
  for (const a of ["rocks-pebbles", "geometry-cube-cuboid", "trees-oak-trees"]) assert.ok(tuned.includes(a), `${a} has a tuned camera in references.json`);
  for (const a of tuned) {
    const w = resolveObject(ROOT, a + "@photoreal");
    assert.ok(w.camera, `${a}: its camera reads`);
    for (const seed of [1, 2, 7, 12345]) {
      const plan = objectPlan(seed, w.camera, w.studio);
      assert.deepEqual(stagingProblems(plan, w, true), [], `${a}, seed ${seed}`);
      const v0 = plan[0].params;
      assert.notDeepEqual([v0[P + "cam_pitch_deg"], v0[P + "cam_dist_scale"]], [DEFAULT_CAMERA.cam_pitch_deg, DEFAULT_CAMERA.cam_dist_scale], `${a}: view0 isn't the default camera`);
      for (const v of plan) assert.notEqual(v.params[P + "staging"], 2, `${a} ${v.name}: never the sky`);
      for (const s of shotsFile(plan)) assert.notEqual(s.params[P + "staging"], 2);
    }
    assert.match(resolvedLine(a, objectPlan(1, w.camera, w.studio), true), /staging auto: the grey studio sweep/);
  }
});

test("the checks catch the default camera, the sky and a lost studio or aim", () => {
  const w = resolveObject(ROOT, "rocks-pebbles");
  const def = stagingProblems(objectPlan(1, null, w.studio), w, true);
  assert.ok(def.some((p) => /default camera/.test(p)), def.join("; "));
  const sky = objectPlan(1, w.camera, w.studio).map((v) => ({ ...v, params: { ...v.params, [P + "staging"]: 2 } }));
  assert.ok(stagingProblems(sky, w, true).some((p) => /outdoor sky/.test(p)));
  const noStudio = stagingProblems(objectPlan(1, w.camera, null), w, true);
  assert.ok(noStudio.some((p) => /lacks its studio/.test(p)), noStudio.join("; "));
  // A build without the sweep can't draw a studio at all: a studio object there is refused, never shot on the sky
  // (2026-11-21: Pebbles round 3's re-shoot on the round's own pre-84f0be93 commit went in as the round picture).
  const old = stagingProblems(objectPlan(1, w.camera, w.studio), w, false);
  assert.ok(old.some((p) => /no grey studio sweep/.test(p) && /main branch merged in/.test(p)), old.join("; "));
  const { cam_aim_y: _aim, ...noAimCam } = w.camera;
  const noAim = stagingProblems(objectPlan(1, noAimCam, w.studio), w, true);
  assert.ok(noAim.some((p) => /cam_aim_y is missing/.test(p)), noAim.join("; "));
  const cone = resolveObject(ROOT, "geometry-cone");
  assert.equal(cone.tuned, false);
  assert.deepEqual(stagingProblems(objectPlan(1, cone.camera, cone.studio), cone, true), [], "an object with no tuned camera keeps the server's default");
  if (!cone.studio) assert.deepEqual(stagingProblems(objectPlan(1, cone.camera, null), cone, false), [], "an object with no studio may be shot by an old build");
});

// The set check (2026-11-21, the owner: "why is it not the exact same background"): a picture made for an object with a
// studio must show that studio. A picture is drawn here as the two sets showed Pebbles: its grey studio (the backdrop
// 135, 134, 134 and the floor 146 of the server's view 0) and the outdoor sky (blue 117, 149, 185 over a beige floor).
const picture = (top, bottom, w = 160, h = 100) => {
  const data = Buffer.alloc(w * h * 4);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const c = y < h / 2 ? top : bottom, o = (y * w + x) * 4; data[o] = c[0]; data[o + 1] = c[1]; data[o + 2] = c[2]; data[o + 3] = 255; }
  return { width: w, height: h, data };
};
const STUDIO_SHOT = [[135, 134, 134], [148, 145, 140]];
const SKY_SHOT = [[117, 149, 185], [203, 192, 179]];

test("the set check passes the studio and fails another set, a wrong grey or a colour cast", () => {
  const st = resolveObject(ROOT, "rocks-pebbles").studio;
  assert.ok(readStudio(st), "Pebbles holds a studio");
  assert.deepEqual(studioPictureProblems("studio", picture(...STUDIO_SHOT), st), []);
  const sky = studioPictureProblems("sky", picture(...SKY_SHOT), st);
  assert.ok(sky.some((p) => /top-left corner's grey/.test(p)) && sky.some((p) => /floor's grey/.test(p)), sky.join("; "));
  const dark = studioPictureProblems("dark", picture([120, 119, 119], STUDIO_SHOT[1]), st);
  assert.ok(dark.some((p) => /not the studio's backdrop/.test(p)), "a backdrop 15 greys darker is another set");
  const cast = studioPictureProblems("cast", picture([142, 134, 124], STUDIO_SHOT[1]), st);
  assert.ok(cast.some((p) => /warmth/.test(p)), cast.join("; "));
  assert.equal(Math.round(floorGrey(picture(...STUDIO_SHOT))), 145);
  assert.deepEqual(studioPictureProblems("no floor", picture(STUDIO_SHOT[0], [90, 90, 90]), st, { floor: false }), [], "a close view's floor is the subject's shadow");
  assert.deepEqual(studioPictureProblems("none", picture(...SKY_SHOT), null), [], "an object with no studio: nothing to hold it to");
  assert.equal(SET_TOL.grey, 4, "the owner's tolerance (studio-measure.py TOL)");
});

test("check-set and shoot refuse a picture or build off the studio", () => {
  const d = mkdtempSync(join(tmpdir(), "sv-set-"));
  try {
    const save = (name, [top, bottom]) => { const p = picture(top, bottom); const f = join(d, name); writeFileSync(f, encodePng(p.width, p.height, p.data)); return f; };
    const sv = (...a) => spawnSync(process.execPath, [join(here, "server-views.mjs"), ...a], { encoding: "utf8" });
    const ok = sv("check-set", "--picture", save("studio.png", STUDIO_SHOT), "--asset", "rocks-pebbles");
    assert.equal(ok.status, 0, ok.stderr);
    const bad = sv("check-set", "--picture", save("sky.png", SKY_SHOT), "--asset", "rocks-pebbles");
    assert.equal(bad.status, 5, bad.stdout + bad.stderr);
    assert.match(bad.stderr, /not the studio's backdrop 134.5/);
    // A build without the sweep (no kit.proc_field.staging in its module): shoot refuses before any browser starts.
    const dist = join(d, "dist");
    mkdirSync(dist);
    writeFileSync(join(dist, "app.js"), "x('kit.proc_field.cam_free')");
    const old = sv("shoot", "--dist", dist, "--out", join(d, "out"), "--asset", "rocks-pebbles");
    assert.equal(old.status, 5, old.stdout + old.stderr);
    assert.match(old.stderr, /no grey studio sweep/);
    assert.ok(!existsSync(join(d, "out", "view0.png")), "nothing was shot");
  } finally {
    rmSync(d, { recursive: true, force: true });
  }
});

test("a build's grey-studio ability is read from its module, as the server reads it", () => {
  const d = mkdtempSync(join(tmpdir(), "sv-dist-"));
  try {
    assert.equal(buildHasStaging(join(d, "missing")), null);
    assert.equal(buildHasStaging(d), null, "no module: unknown");
    writeFileSync(join(d, "app.js"), "x('kit.proc_field.cam_free')");
    assert.equal(buildHasStaging(d), false);
    writeFileSync(join(d, "app_bg.wasm"), Buffer.from("....kit.proc_field.staging...."));
    assert.equal(buildHasStaging(d), true);
    // resolve: every tuned asset clean (exit 0); a forced default camera on Pebbles is refused (exit 5).
    const ok = spawnSync(process.execPath, [join(here, "server-views.mjs"), "resolve", "--dist", d], { encoding: "utf8" });
    assert.equal(ok.status, 0, ok.stderr);
    assert.match(ok.stderr, /rocks-pebbles: view0 yaw 0, pitch 14, distance 0.57, aim -0.09/);
    const bad = spawnSync(process.execPath, [join(here, "server-views.mjs"), "resolve", "--asset", "rocks-pebbles", "--camera", JSON.stringify(DEFAULT_CAMERA), "--dist", d], { encoding: "utf8" });
    assert.equal(bad.status, 0, "an explicit --camera is what is asked for: no tuned value to fall back from");
    // asset-shoot --refuse-sky: a shot on the sky is refused before any browser starts.
    const shots = join(d, "shots.json");
    writeFileSync(shots, JSON.stringify([{ view: 0, file: "a.png", params: { [P + "cam_free"]: 1, [P + "staging"]: 2 } }]));
    const r = spawnSync(process.execPath, [join(here, "asset-shoot.mjs"), "--dist", d, "--out", join(d, "out"), "--shots-file", shots, "--refuse-sky"], { encoding: "utf8" });
    assert.equal(r.status, 5, r.stderr);
    assert.ok(r.stderr.includes("staging sky (2)"), r.stderr);
    assert.ok(r.stderr.includes("refused (--refuse-sky)"), r.stderr);
  } finally {
    rmSync(d, { recursive: true, force: true });
  }
});

// The cube's camera (2026-11-11): its reference shows the top face in a three-quarter view. commons-render's orbit camera
// (commons.rs `orbit`, `aimed`, a 50° lens framing the bounds radius R at 1.1 R / sin 25°) puts the eye at
// aim + 1.1 / sin(25°) * dist * sin(pitch) radii above the centre; a cube's top is 1/√3 radii up. The tuned camera of
// 17° with the aim -0.15 put the eye under the top (0.50 < 0.58), so the top face never showed; the fit to the
// reference (this projection matched to its corners: top depth 0.27 of the near edge, faces 0.61; checked in a real
// render of the server views) is yaw -38, pitch 27.5, distance 0.92.
test("the cube's camera looks down on its top face, as its reference does", () => {
  const c = resolveObject(ROOT, "geometry-cube-cuboid").camera;
  const eye = (c.cam_aim_y ?? 0) + (1.1 / Math.sin((25 * Math.PI) / 180)) * c.cam_dist_scale * Math.sin((c.cam_pitch_deg * Math.PI) / 180);
  assert.ok(eye > 1 / Math.sqrt(3) + 0.2, `the eye is ${eye.toFixed(2)} radii up; the top is ${(1 / Math.sqrt(3)).toFixed(2)}`);
});
