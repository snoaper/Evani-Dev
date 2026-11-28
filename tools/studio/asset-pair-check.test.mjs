// node --test tools/studio/asset-pair-check.test.mjs (also run by `cargo test -p evani-xtask commons`).
// The with/without check must stay the server's rule (Evani.App platform/server/src/commonsMeasure.ts maskOf,
// protocol/commons.ts MIN_COVERAGE and pitchForHorizon) and must fail on a pair that matches: the 2026-11-14 sky
// fault, when the picture without a sky item still drew its sky.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, writeFileSync, rmSync, existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { repeatDiff, repeatProblem, compareRuns, repeatShots, lightSwap, swapProblem, MIN_LIGHT_SWAP, pairCoverage, pairProblem, toRgba, pitchForHorizon, horizonOf, sceneSun, sceneOf, pairShots, measureDir, main, MIN_COVERAGE, DIFF_THRESHOLD } from "./asset-pair-check.mjs";
import { encodePng } from "./visual-review.mjs";

const picture = (w, h, rgb) => {
  const data = Buffer.alloc(w * h * 4);
  for (let i = 0; i < w * h; i++) data.set([...rgb, 255], i * 4);
  return { width: w, height: h, data };
};
const paint = (img, n, rgb) => {
  for (let i = 0; i < n; i++) img.data.set(rgb, i * 4);
  return img;
};

test("the server's rule: floor 1%, a channel must differ by more than 14", () => {
  assert.equal(MIN_COVERAGE, 0.01);
  assert.equal(DIFF_THRESHOLD, 14);
  const a = picture(10, 10, [100, 100, 100]);
  assert.equal(pairCoverage(a, picture(10, 10, [114, 100, 100])), 0, "14 is not a difference");
  assert.equal(pairCoverage(a, picture(10, 10, [100, 100, 115])), 1, "15 in one channel is");
  assert.throws(() => pairCoverage(a, picture(5, 5, [0, 0, 0])), /differ in size/);
});

test("a matching pair fails with a plain reason; a pair over the floor passes", () => {
  const w = picture(100, 100, [200, 120, 60]);
  const same = picture(100, 100, [200, 120, 60]);
  const cov = pairCoverage(w, same);
  assert.equal(cov, 0);
  assert.match(pairProblem("view0", cov), /view0: the pictures with and without the asset differ on 0\.00% of the pixels, under the server's 1% floor/);
  // Half a percent (the half-degree discs alone) is still under it.
  assert.ok(pairProblem("view0", pairCoverage(w, paint(picture(100, 100, [200, 120, 60]), 50, [0, 0, 0]))));
  // Two percent passes.
  assert.equal(pairProblem("view0", pairCoverage(w, paint(picture(100, 100, [200, 120, 60]), 200, [0, 0, 0]))), null);
});

test("the server's staging: the sky items' pitches at 1536x864", () => {
  const aspect = 1536 / 864;
  assert.equal(pitchForHorizon(60, aspect, 0.12), 13.9, "sun and moon discs");
  assert.equal(pitchForHorizon(90, aspect, 0.1), 24.2, "sky dome");
  assert.deepEqual(horizonOf("low in the frame, about 12% up from the bottom"), { horizon: 0.12 });
  assert.deepEqual(horizonOf("along the bottom fifth"), { horizon: 0.2 });
  assert.deepEqual(sceneSun("the sun as a small bright disc", "Golden hour, the sun about 2 degrees above the horizon"), { pitch: 2 });
  assert.equal(sceneSun("the sky over open country", "the sun about 8 degrees above the horizon"), null);
});

test("the discs' scene comes from ref_classes.json as the server reads it", () => {
  const rc = {
    categories: { sky: { camera: { fov: 75, horizon: "along the bottom fifth" }, show: "the sky", time: "afternoon" } },
    assets: { "sky-sun-and-moon-discs": { camera: { fov: 60, horizon: "about 12% up" }, show: "the sun as a small bright disc", time: "the sun about 2 degrees above the horizon" } },
  };
  const sc = sceneOf(rc, "sky-sun-and-moon-discs", "1536x864");
  assert.equal(sc.fov, 60);
  assert.equal(sc.pitch, 13.9);
  const shots = pairShots(sc);
  assert.deepEqual(shots.map((s) => s.file), ["view0.png", "view0-off.png", "light.png", "light-off.png"]);
  assert.equal(shots[0].params["kit.proc_field.subject_off"], 0);
  assert.equal(shots[1].params["kit.proc_field.subject_off"], 1);
  // The sun in front of the player at the reference's height; the light change moves it.
  assert.equal(shots[0].params["kit.proc_field.sun_pitch_deg"], 2);
  assert.equal(shots[0].params["kit.proc_field.sun_yaw_deg"], 180);
  assert.notEqual(shots[2].params["kit.proc_field.sun_pitch_deg"], 2);
  // The dome's category camera: no sun in its words, so the server's own (to the side, 35 up).
  const dome = pairShots(sceneOf(rc, "sky-dynamic-sky-dome", "1536x864"));
  assert.equal(dome[0].params["kit.proc_field.sun_pitch_deg"], 35);
});

test("an RGB picture (a browser screenshot) is read as 4 channels a pixel, so every row is measured", () => {
  // Two pixels, RGB: the second one differs. Read as RGBA it would mix the rows up.
  const rgb = { width: 2, height: 1, bpp: 3, data: Buffer.from([10, 20, 30, 200, 100, 50]) };
  const r = toRgba(rgb);
  assert.deepEqual([...r.data], [10, 20, 30, 255, 200, 100, 50, 255]);
  const same = toRgba({ width: 2, height: 1, bpp: 3, data: Buffer.from([10, 20, 30, 10, 20, 30]) });
  assert.equal(pairCoverage(r, same), 0.5);
  assert.throws(() => toRgba(null), /can't be read/);
});

test("the light change: a sun that didn't move the light fails, one that did passes (the server's 0.03)", () => {
  assert.equal(MIN_LIGHT_SWAP, 0.03);
  const sky = picture(20, 10, [200, 120, 60]);
  const none = picture(20, 10, [40, 40, 40]);
  // The recipe's own sun in both views: the light change is the same picture.
  assert.equal(lightSwap(sky, none, picture(20, 10, [200, 120, 60]), none), 0);
  assert.match(swapProblem(0), /light is painted on/);
  // The passed sun 35 degrees up: a bright day sky, far over the floor.
  const day = picture(20, 10, [190, 215, 250]);
  assert.ok(lightSwap(sky, none, day, none) > 0.2);
  assert.equal(swapProblem(lightSwap(sky, none, day, none)), null);
});

test("measure: a matching pair on disk exits 1 and writes the difference picture", () => {
  const dir = mkdtempSync(join(tmpdir(), "pair-check-"));
  try {
    const a = picture(40, 20, [180, 90, 40]);
    writeFileSync(join(dir, "view0.png"), encodePng(40, 20, a.data));
    writeFileSync(join(dir, "view0-off.png"), encodePng(40, 20, a.data));
    const rows = measureDir(dir, ["view0"]);
    assert.equal(rows[0].coverage, 0);
    assert.ok(existsSync(join(dir, "view0-diff.png")));
    assert.equal(main(["measure", "--dir", dir]), 1);
    // The asset left out: the pair now differs everywhere and passes.
    writeFileSync(join(dir, "view0-off.png"), encodePng(40, 20, picture(40, 20, [120, 120, 120]).data));
    assert.equal(main(["measure", "--dir", dir, "--json", join(dir, "c.json")]), 0);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

// The repeat check: the same set-up must always give the same picture (2026-11-14: two shots of the same sky dome
// view differed on 3.3% of the pixels, by up to 53 of 255, and the distance fog's on 41%, by up to 4, as their clouds
// and wisps drifted with the time the page had run; the maker's and the server's pictures could never match).
test("repeat: identical runs pass; a single changed value fails with a plain reason, whatever its size", () => {
  const a = picture(20, 10, [120, 140, 160]);
  assert.deepEqual(repeatDiff(a, picture(20, 10, [120, 140, 160])), { differing_px: 0, differing_pct: 0, max_channel_diff: 0 });
  assert.equal(repeatProblem("view0.png", 2, repeatDiff(a, picture(20, 10, [120, 140, 160]))), null);
  // One pixel, one channel, one step: the fog's kind of difference is still a failure (no threshold).
  const b = paint(picture(20, 10, [120, 140, 160]), 1, [121, 140, 160]);
  const d = repeatDiff(a, b);
  assert.deepEqual(d, { differing_px: 1, differing_pct: 0.5, max_channel_diff: 1 });
  assert.match(repeatProblem("view0.png", 2, d), /view0\.png: run 2 differs from run 1 on 1 pixels \(0\.5%\), by up to 1 of 255, with the same set-up: the render app's picture is not a pure function of its params/);
  // The dome's kind: a band of cloud edge moved.
  assert.equal(repeatDiff(a, paint(picture(20, 10, [120, 140, 160]), 40, [173, 140, 160])).max_channel_diff, 53);
  assert.throws(() => repeatDiff(a, picture(10, 10, [0, 0, 0])), /differ in size/);
});

test("repeat: two folders on disk; measure-repeat exits 1 on a moved picture and writes where it moved", () => {
  const dir = mkdtempSync(join(tmpdir(), "repeat-check-"));
  try {
    const [r1, r2] = [join(dir, "run-1"), join(dir, "run-2")];
    mkdirSync(r1);
    mkdirSync(r2);
    const still = picture(30, 20, [90, 100, 110]);
    for (const r of [r1, r2]) writeFileSync(join(r, "light.png"), encodePng(30, 20, still.data));
    writeFileSync(join(r1, "view0.png"), encodePng(30, 20, still.data));
    writeFileSync(join(r2, "view0.png"), encodePng(30, 20, paint(picture(30, 20, [90, 100, 110]), 25, [94, 100, 110]).data));
    const rows = compareRuns(r1, r2, ["light.png", "view0.png"], { out: dir });
    assert.equal(rows[0].problem, null);
    assert.equal(rows[1].differing_px, 25);
    assert.ok(existsSync(join(dir, "view0-repeat-2.png")) && !existsSync(join(dir, "light-repeat-2.png")));
    assert.equal(main(["measure-repeat", "--a", r1, "--b", r2, "--json", join(dir, "r.json")]), 1);
    assert.equal(main(["measure-repeat", "--a", r1, "--b", r2, "--names", "light.png"]), 0);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("repeat: its default views are the server's view0 and light change with the asset", () => {
  const sc = sceneOf({ categories: { sky: { camera: { fov: 90, horizon: "along the bottom tenth, 10%" } } } }, "sky-dynamic-sky-dome", "1536x864");
  const shots = repeatShots(sc);
  assert.deepEqual(shots.map((s) => s.file), ["view0.png", "light.png"]);
  assert.ok(shots.every((s) => s.params["kit.proc_field.subject_off"] === 0));
});

// ---- The staging check (staging-lost, 2026-11-14): a picture must show the staging its params ask for, never the
// engine's bare background, and be shot when the engine said ready. Runs wrong the same way every time pass the repeat
// comparison; this catches them. ----
import { wantedStaging, stagingProblems, stagingRows, topCorners, isBare, BARE, SWEEP_GREY, GREY_TOL } from "./asset-pair-check.mjs";

const K = (o) => Object.fromEntries(Object.entries(o).map(([k, v]) => [`kit.proc_field.${k}`, v]));
const readyState = (staging, more = {}) => ({ ready: true, settled: 30, need: 30, frame: 900, waiting: [], notes: { staging, backdrop: "0.5,0.64,0.82", ...(staging === "sweep" ? { haze: "8.2,250" } : {}) }, ...more });
const grey = (g) => [g, g, g];

test("the staging a shot's params ask for is the kit's own rule (sweep_wanted, stage_set_for)", () => {
  assert.equal(wantedStaging(K({ cam_free: 1 })), "sweep", "an object's orbit view: the grey sweep (auto)");
  assert.equal(wantedStaging(K({ cam_free: 1, staging: 2 })), "sky");
  assert.equal(wantedStaging(K({ cam_free: 2 })), "sky", "the player camera keeps the sky");
  assert.equal(wantedStaging(K({ cam_free: 2, staging: 1 })), "sweep");
  assert.equal(wantedStaging(K({ cam_free: 1, view_preset: 1 })), "sky", "a landform preset keeps the sky");
  assert.equal(wantedStaging(K({ cam_free: 1, stage_set: 1 })), "isolated", "stage_set wins over staging");
  assert.equal(wantedStaging(K({ cam_free: 1, staging: 1, stage_set: 2 })), "skyfield");
  assert.equal(wantedStaging(K({ cam_free: 1, stage_set: 1, test_scene: 1 })), "sky", "a test scene keeps its own");
  assert.equal(wantedStaging({}), "sky", "the field's fixed camera");
});

test("the bare background fails in plain words; the staging asked for passes", () => {
  assert.deepEqual(BARE, [3, 13, 26]);
  assert.ok(isBare(BARE) && !isBare([117, 149, 185]) && !isBare(grey(SWEEP_GREY)));
  const sky = K({ cam_free: 1, staging: 2 });
  // The old fault: a sky view with the engine's clear colour in both corners.
  const bad = stagingProblems("orbit.png", sky, readyState("sky"), [BARE, BARE]);
  assert.equal(bad.length, 2);
  assert.match(bad[0], /orbit.png: the top-left corner is \(3, 13, 26\), the engine's bare background .* the "sky" staging the params ask for is missing/);
  assert.deepEqual(stagingProblems("orbit.png", sky, readyState("sky"), [[117, 149, 185], [117, 149, 185]]), []);
  // The sweep: its backdrop grey within the tolerance, the per-object grey when asked.
  const sweep = K({ cam_free: 1 });
  assert.deepEqual(stagingProblems("s.png", sweep, readyState("sweep"), [grey(SWEEP_GREY + GREY_TOL), grey(SWEEP_GREY - GREY_TOL)]), []);
  assert.match(stagingProblems("s.png", sweep, readyState("sweep"), [grey(SWEEP_GREY + GREY_TOL + 1), grey(SWEEP_GREY)])[0], /top-left corner's grey is 149 .* not the sweep's backdrop 136/);
  assert.deepEqual(stagingProblems("s.png", { ...sweep, ...K({ studio_backdrop: 200 }) }, readyState("sweep"), [grey(200), grey(195)]), []);
  assert.equal(stagingProblems("s.png", { ...sweep, ...K({ studio_backdrop: 200 }) }, readyState("sweep"), [grey(SWEEP_GREY), grey(200)]).length, 1);
  // Another exposure scales the grey: only the bare background is checked then.
  assert.deepEqual(stagingProblems("s.png", { ...sweep, ...K({ exposure: 2 }) }, readyState("sweep"), [grey(250), grey(250)]), []);
});

test("the engine's own word at the shot: ready, the staging it drew, the sweep's haze", () => {
  const sky = K({ cam_free: 1, staging: 2 });
  const ok = [[117, 149, 185], [117, 149, 185]];
  assert.match(stagingProblems("a.png", sky, null, ok)[0], /no ready state was recorded/);
  assert.match(stagingProblems("a.png", sky, readyState("sky", { ready: false, waiting: ["shaders or pipelines building"] }), ok)[0], /wasn't ready when this was shot \(still: shaders or pipelines building\)/);
  assert.match(stagingProblems("a.png", sky, readyState("sweep"), ok)[0], /staged "sweep" but the shot's params ask for "sky"/);
  const sweep = K({ cam_free: 1 });
  assert.match(stagingProblems("s.png", sweep, readyState("sweep", { notes: { staging: "sweep", haze: "0,0" } }), [grey(136), grey(136)])[0], /without its haze/);
});

test("the staging check reads a folder: the params in force accumulate shot by shot; the CLI fails on the bare background", () => {
  const dir = mkdtempSync(join(tmpdir(), "staging-check-"));
  try {
    const pic = (rgb) => encodePng(48, 32, picture(48, 32, rgb).data);
    writeFileSync(join(dir, "orbit.png"), pic([117, 149, 185]));
    writeFileSync(join(dir, "orbit-light.png"), pic([117, 149, 185]));
    const shots = [
      { view: 0, file: "orbit.png", params: K({ cam_free: 1, staging: 2, sun_yaw_deg: 135 }) },
      { view: 0, file: "orbit-light.png", params: K({ sun_yaw_deg: 255 }) },
    ];
    const states = { "orbit.png": { ...readyState("sky"), params: shots[0].params }, "orbit-light.png": { ...readyState("sky"), params: shots[1].params } };
    writeFileSync(join(dir, "shot-state.json"), JSON.stringify(states));
    const rows = stagingRows(dir, shots, states);
    assert.deepEqual(rows.map((r) => [r.want, r.problem]), [["sky", null], ["sky", null]], "the second shot is still staged on the sky");
    assert.deepEqual(topCorners(toRgba(picture(48, 32, [9, 9, 9])), 8), [[9, 9, 9], [9, 9, 9]]);
    assert.equal(main(["staging", "--dir", dir]), 0);
    // The second picture lost its staging: exit 1.
    writeFileSync(join(dir, "orbit-light.png"), pic(BARE));
    assert.equal(main(["staging", "--dir", dir]), 1);
    // An old folder (no shot-state.json) fails: nothing says the pictures were final.
    rmSync(join(dir, "shot-state.json"));
    writeFileSync(join(dir, "orbit-light.png"), pic([117, 149, 185]));
    const sf = join(dir, "shots.json");
    writeFileSync(sf, JSON.stringify(shots));
    assert.equal(main(["staging", "--dir", dir, "--shots-file", sf]), 1);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

// ---------- first-view (2026-11-15): every item's view 0 as the server shoots it, item by item ----------
import { firstViewPlan, firstViewShots, firstViewRow, firstViewReport, halfSize, partFiles, shootSaid, FIRST_VIEW_RESET, SHOOT_NO_PICTURE } from "./asset-pair-check.mjs";
import { fileURLToPath } from "node:url";
import { dirname, resolve } from "node:path";
const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");

test("first-view plans each item's view 0 as the server does: object orbit, scene player, two-view halves, behaviour none", () => {
  // An object with a reference camera and studio (references.json): the orbit camera with them, the item's size.
  const cube = firstViewPlan(ROOT, "geometry-cube-cuboid");
  assert.equal(cube.framing, "object");
  assert.equal(cube.parts.length, 1);
  assert.equal(cube.parts[0].params["kit.proc_field.cam_free"], 1);
  assert.equal(cube.parts[0].params["kit.proc_field.cam_yaw_deg"], -38);
  assert.ok(cube.parts[0].params["kit.proc_field.studio_backdrop"] > 0);
  // An object without one: the server's DEFAULT_CAMERA.
  const barn = firstViewPlan(ROOT, "buildings-barns").parts[0].params;
  assert.deepEqual([barn["kit.proc_field.cam_yaw_deg"], barn["kit.proc_field.cam_pitch_deg"], barn["kit.proc_field.cam_dist_scale"], barn["kit.proc_field.sun_yaw_deg"], barn["kit.proc_field.sun_pitch_deg"]], [0, 20, 1, 135, 40]);
  // A live two-view scene from its card: two half-width panels, the overview 45 degrees down and the player inside.
  const card = { judged_as: "scene", reference_views: 2, shot: { camera: null, studio: null, size: "1536x1024", scene: { fov: 60, horizon: 0.667, pitch: -14.4, eye: 1.7 } } };
  const mtn = firstViewPlan(ROOT, "terrain-mountains", { card });
  assert.equal(mtn.source, "card");
  assert.deepEqual(mtn.parts.map((p) => [p.name, p.size, p.params["kit.proc_field.cam_free"]]), [["a", "768x1024", 1], ["b", "768x1024", 2]]);
  assert.equal(mtn.parts[0].params["kit.proc_field.cam_pitch_deg"], 45);
  assert.equal(mtn.parts[1].params["kit.proc_field.cam_pitch_deg"], -14.4);
  assert.equal(halfSize("1536x864"), "768x864");
  // A behaviour: judged by its test scene's motion, no first view.
  const rig = firstViewPlan(ROOT, "humans-skeletal-rigs");
  assert.equal(rig.framing, "behaviour");
  assert.deepEqual(rig.parts, []);
});

test("first-view shots: with and without the asset, every reset param, and `only` on a many-asset build", () => {
  const plans = [firstViewPlan(ROOT, "buildings-barns"), firstViewPlan(ROOT, "furniture-chairs")];
  const shots = firstViewShots(plans, "1536x1024", (f) => (f === "furniture-chairs" ? 7 : 2));
  assert.deepEqual(shots.map((s) => s.file), ["buildings-barns.view0.png", "buildings-barns.view0-off.png", "furniture-chairs.view0.png", "furniture-chairs.view0-off.png"]);
  assert.deepEqual(shots.map((s) => s.params["kit.proc_field.subject_off"]), [0, 1, 0, 1]);
  assert.deepEqual(shots.map((s) => s.params["kit.proc_field.only"]), [2, 2, 7, 7]);
  // Nothing one item's view set stays for the next: every reset param is in every shot.
  for (const s of shots) for (const k of Object.keys(FIRST_VIEW_RESET)) assert.ok(k in s.params, k);
  // A one-asset build (the server's) sends no `only`.
  assert.ok(!("kit.proc_field.only" in firstViewShots(plans, "1536x1024")[0].params));
});

test("first-view fails an item whose view 0 shows nothing, per item, with no retake; a missing picture is no-picture, not a fail", () => {
  const dir = mkdtempSync(join(tmpdir(), "first-view-"));
  try {
    const plan = (f) => ({ feature: f, framing: "object", source: "catalogue", size: "60x30", views: 1, parts: [{ name: "view0", size: "60x30", params: { "kit.proc_field.cam_free": 1, "kit.proc_field.staging": 2 } }] });
    const put = (f, img) => writeFileSync(join(dir, f), encodePng(img.width, img.height, img.data));
    const sky = [117, 149, 185];
    const state = { ready: true, notes: { staging: "sky" } };
    // seen: 10% of the picture is the asset.
    const [sw, so] = partFiles("seen", "view0");
    put(sw, paint(picture(60, 30, sky), 180, [30, 30, 30]));
    put(so, picture(60, 30, sky));
    // faint: 0.5%, under the floor.
    const [fw, fo] = partFiles("faint", "view0");
    put(fw, paint(picture(60, 30, sky), 9, [30, 30, 30]));
    put(fo, picture(60, 30, sky));
    // flat: the shooter refused its one-colour picture (no file, its reason in capture-paths.json).
    // gone: the shoot ended before it (no file, no reason).
    const paths = { "flat.view0.png": { path: "failed", why: "browser: uniform (brightness spread 0.4 of 255); offscreen: no live" } };
    const states = { [sw]: state, [fw]: state };
    const runs = { "60x30": { code: SHOOT_NO_PICTURE, said: "no picture taken: the run stalled with nothing left to wait for (during shooting gone.view0.png)" } };
    const rows = ["seen", "faint", "flat", "gone"].map((f) => firstViewRow(dir, plan(f), { paths, states, runs }));
    assert.deepEqual(rows.map((r) => r.status), ["pass", "fail", "fail", "no-picture"]);
    assert.equal(rows[0].coverage, 0.1);
    assert.match(rows[1].problem, /under the server's 1% floor/);
    assert.match(rows[2].problem, /view 0 shows nothing of the asset \(the shooter refused its picture: browser: uniform/);
    assert.match(rows[3].problem, /no picture taken: the run stalled/);
    // A behaviour and a refusal are listed, never counted as passes.
    const all = [...rows, { feature: "rig", status: "behaviour", note: "x" }, { feature: "grass", status: "refused", refused: "drawn by the grass module" }];
    assert.equal(firstViewReport(all, dir), 1);
    assert.match(readFileSync(join(dir, "first-view.md"), "utf8"), /6 items: 1 pass, 2 fail, 1 no picture, 1 refused, 1 behaviour/);
    assert.equal(firstViewReport([rows[0], rows[3]], dir), SHOOT_NO_PICTURE, "no picture alone: its own exit");
    assert.equal(firstViewReport([rows[0]], dir), 0);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("a run with no picture is said as that, never read as a picture that differs", () => {
  const dir = mkdtempSync(join(tmpdir(), "repeat-gone-"));
  try {
    const [r1, r4] = [join(dir, "run-1"), join(dir, "run-4")];
    mkdirSync(r1);
    mkdirSync(r4);
    writeFileSync(join(r1, "sweep.png"), encodePng(4, 4, picture(4, 4, [1, 2, 3]).data));
    const [row] = compareRuns(r1, r4, ["sweep.png"], { run: 4 });
    assert.equal(row.no_picture, true);
    assert.match(row.problem, /run 4 took no picture/);
    assert.equal(shootSaid("asset-shoot: a.png: camera ...\nasset-shoot: no picture taken: the browser didn't start: x (during starting the headless browser)"), "no picture taken: the browser didn't start: x (during starting the headless browser)");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

import { firstViewListing, listingFailed, SHOOT_REFUSED } from "./asset-pair-check.mjs";

test("first-view: a listing that took no picture says so (exit 10), never 'a one-asset build'", () => {
  // 2026-11-15: two 30-item pages came back "needs --items ... for a one-asset build" when the listing shoot had ended
  // without its stats line.
  assert.equal(listingFailed(0), false);
  assert.equal(listingFailed(SHOOT_REFUSED), false);
  assert.equal(listingFailed(10), true);
  assert.equal(listingFailed(1), true);
  const lost = firstViewListing({ code: 10, said: "no picture taken: the page ended (during taking the stats)" });
  assert.equal(lost.exit, SHOOT_NO_PICTURE);
  assert.match(lost.why, /no picture taken while listing/);
  assert.match(lost.why, /a run to repeat, not a fault of any item/);
  assert.doesNotMatch(lost.why, /one-asset/);
  assert.equal(firstViewListing({ code: null }).exit, SHOOT_NO_PICTURE);
  // A real one-asset build (listed fine, no items) still asks for --items; with them it goes on.
  assert.match(firstViewListing({ code: 0 }).why, /one-asset build/);
  assert.equal(firstViewListing({ code: 0 }).exit, 2);
  assert.equal(firstViewListing({ code: 0, items: ["terrain-caves"] }), null);
  // A listed many-asset build goes on; a refused build stays refused.
  assert.equal(firstViewListing({ code: 0, list: ["a", "b"] }), null);
  assert.equal(firstViewListing({ code: SHOOT_REFUSED, said: "refused by the render app: x" }).exit, SHOOT_REFUSED);
  // Items given and the listing lost: per-item no-picture rows follow (not a stop here).
  assert.equal(firstViewListing({ code: 10, items: ["a"] }), null);
});
