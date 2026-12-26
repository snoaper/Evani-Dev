// node --test tools/studio/scene-setup.test.mjs (also run by `cargo test -p evani-xtask commons_setup`).
// The scene set-up's JS side (tools/studio/scene-setup.mjs) against the shared cases (scene-setup-cases.json, checked
// against Evani.App's real readSceneSetup / setupProblemForItem / setupNeeds) and the server's own mapping of a set-up
// to view 0's params. No browser, no GPU.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
import { readSceneSetup, problemForItem, needs, readCamera, readStudio, itemShot, setupFor, view0Params, capabilitiesOf, refusal, pitchForHorizon, sceneSun, shotSize, twoViewOut, cameraFraming, placesHorizon, horizonForPitch } from "./scene-setup.mjs";
import { objectPlan } from "./server-views.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..", "..");
const F = JSON.parse(readFileSync(join(here, "scene-setup-cases.json"), "utf8"));
const clone = (x) => JSON.parse(JSON.stringify(x));
function build(c) {
  const s = clone(F.bases[c.base]);
  for (const [p, v] of Object.entries(c.set || {})) { const ks = p.split("."); let o = s; for (const k of ks.slice(0, -1)) o = o[k]; o[ks.at(-1)] = clone(v); }
  for (const p of c.del || []) { const ks = p.split("."); let o = s; for (const k of ks.slice(0, -1)) o = o[k]; delete o[ks.at(-1)]; }
  return s;
}
const itemOf = (it) => ({ framing: it.framing, camera: readCamera(it.camera), studio: readStudio(it.studio), size: it.size, scene: it.scene });

test("every read case: the server's verdict, the field named", () => {
  for (const c of F.read) assert.equal(readSceneSetup(build(c))?.field ?? null, c.field, c.name);
  assert.ok(F.read.length >= 50);
});

test("every item case: the server's allowance round the reference", () => {
  for (const c of F.item) {
    const s = build(c);
    assert.equal(readSceneSetup(s), null, c.name + ": a valid set-up");
    assert.equal(problemForItem(s, itemOf(F.items[c.item]))?.field ?? null, c.field, c.name);
  }
});

test("every needs case: what the render app must draw", () => {
  for (const c of F.needs) assert.deepEqual(needs(build(c), c.framing), c.needs, c.name);
});

test("the scene tilt is worked out at the reference's real size (Sun and moon: 13.9, not the seed's 16.3)", () => {
  const sm = itemShot(root, "sky-sun-and-moon-discs", { judgedAs: "scene" });
  assert.equal(sm.size, "1536x864");
  assert.deepEqual([sm.scene.fov, sm.scene.pitch, sm.scene.eye], [60, 13.9, 1.7]);
  assert.equal(pitchForHorizon(60, 1.5, 0.12), 16.3, "the trap");
  assert.deepEqual(sceneSun(sm.scene), { pitch: 2 });
  assert.equal(sm.staged_kind, "skyfield");
  const s = setupFor(sm);
  assert.deepEqual(s.camera, { rig: "player", yaw_deg: 0, pitch_deg: 13.9, fov_deg: 60, stand: 0, eye_m: 1.7 });
  assert.deepEqual(s.light, { sun_yaw_deg: 180, sun_pitch_deg: 2 }, "the shown sun in front of the player at its height");
  assert.deepEqual(s.backdrop, { kind: "skyfield" });
  assert.equal(refusal(s, sm), null);
  const v = view0Params(s);
  assert.equal(v["kit.proc_field.cam_free"], 2);
  assert.equal(v["kit.proc_field.stage_set"], 2, "the sky field strip");
  assert.deepEqual(needs(s, "scene"), ["player", "stageSet"], "waits on the render app's stage_set (half B)");
});

test("scene tilts are the website's live ones (its locked prompts' own words at the picture's real size); the library's staging gives the backdrop", () => {
  // 2026-11-14: Evani.App's stored framing (every card's shot.scene) is the one source. The 14.5 / 18.6 / -6.3 once pinned here came
  // from a bug on their side (category words "bottom fifth" and "upper third", and 1536x1024 for every tilt), fixed on
  // fix/commons-scene-setup (f3015013, 3bbd844d, 98ea611a). The catalogue's own camera words now say what the locked prompts say.
  const want = { "sky-volumetric-looking-clouds": [75, 0.14, 17.3], "sky-dynamic-sky-dome": [90, 0.1, 24.2], "rocks-scree-slopes": [60, 1, -20], "vegetation-short-grass": [60, 1, -20], "sky-sun-and-moon-discs": [60, 0.12, 13.9], "terrain-flat-terrain": [60, 0.74, -9.1], "water-shorelines": [60, 0.74, -9.1], "sky-distance-fog": [60, 0.5, 0] };
  for (const [a, w] of Object.entries(want)) {
    const it = itemShot(root, a, { judgedAs: "scene" });
    assert.deepEqual([it.scene.fov, it.scene.horizon, it.scene.pitch], w, a);
  }
  assert.equal(pitchForHorizon(60, 1536 / 886, 0.5), 0, "never -0");
  assert.equal(itemShot(root, "sky-distance-fog", { judgedAs: "scene" }).staged_kind, "isolated", "library.json staging");
  assert.equal(setupFor(itemShot(root, "sky-distance-fog", { judgedAs: "scene" })).backdrop.kind, "isolated");
});

// Every live scene item (public cards with the picture locks measured on 2026-11-14). With its card the shot is the card's, exactly; without
// it the catalogue fallback gives the same fov / horizon / pitch, except where the website still stores an older shape: every two-view
// item but Rolling hills is stored at 1536x1024 (portrait halves), while its locked picture is wider (ref_sizes, measured). For those the
// fallback works the tilt out at the real panel shape, and the test proves the stored pitch is the same words at the stored shape. Five
// of them (held on Evani.App for the owner's yes) also take the horizon their real picture shows (measured; Evani.App's helper, fact 4).
const LIVE = JSON.parse(readFileSync(join(here, "commons-tab-test", "fixtures", "live-scene-items.json"), "utf8")).items;
test("the public picture index and scene cards agree with every catalogue lock", () => {
  const load = path => JSON.parse(readFileSync(join(root, path), "utf8"));
  const { references } = load("apps/material-view/assets/proc-refs/index.json");
  const { assets } = load("catalog/procedural/references.json");
  const { ref_sizes } = load("catalog/procedural/ref_classes.json");
  const paths = Object.values(assets).map(row => row.reference).filter(Boolean);
  assert.deepEqual(Object.keys(references).sort(), [...new Set(paths)].sort());
  for (const [file, ref] of Object.entries(references)) {
    assert.match(ref.sha256, /^[0-9a-f]{64}$/, file);
    assert.match(ref.size, /^1536x[1-9]\d*$/, file);
  }
  const locked = Object.keys(ref_sizes).filter(id => ref_sizes[id].picture?.startsWith("locked "));
  assert.deepEqual(LIVE.map(item => item.asset).sort(), locked.sort());
  for (const item of LIVE) {
    const { asset, reference_sha256, picture_size } = item;
    assert.match(reference_sha256, /^[0-9a-f]{64}$/, asset);
    assert.equal(ref_sizes[asset].picture, "locked " + reference_sha256.slice(0, 12), asset);
    assert.equal(ref_sizes[asset].size, picture_size, asset);
    // Shot dimensions and original picture dimensions can differ.
    const ref = references[assets[asset]?.reference];
    if (ref) {
      assert.equal(ref.sha256, reference_sha256, asset);
      assert.equal(ref.size, item.shot.size, asset);
    }
  }
});
const HELD = { "terrain-terraced-landscapes": [0.58, -3.5], "water-lakes": [0.63, -5.7], "water-rivers": [0.65, -9.8], "roads-road-intersections": [0.56, -4], "roads-roundabouts": [0.6, -4.4] };
test("every live scene item: the card's shot when the tab has it; the catalogue fallback reproduces the live camera (table)", () => {
  assert.equal(LIVE.length, 25);
  const rows = [];
  for (const x of LIVE) {
    const sc = x.shot.scene, card = { judged_as: x.judged_as, ref_class: x.ref_class, reference_views: x.reference_views, shot: x.shot };
    const withCard = itemShot(root, x.asset, { card });
    assert.equal(withCard.source, "card", x.asset);
    assert.deepEqual([withCard.size, withCard.views, withCard.scene.fov, withCard.scene.horizon, withCard.scene.pitch], [x.shot.size, x.reference_views, sc.fov, sc.horizon, sc.pitch], x.asset + ": the card's own numbers, exactly");
    const fb = itemShot(root, x.asset, { judgedAs: "scene" });
    const [W, H] = x.picture_size.split("x").map(Number);
    assert.equal(fb.size, shotSize([W, H]), x.asset + ": the fallback's size is the locked picture's real shape");
    assert.equal(fb.views, x.reference_views, x.asset + ": views");
    assert.equal(fb.scene.fov, sc.fov, x.asset + ": fov");
    const stored = x.shot.size === fb.size;
    if (HELD[x.asset]) {
      assert.deepEqual([fb.scene.horizon, fb.scene.pitch], HELD[x.asset], x.asset + ": the horizon its real picture shows, at its real panel shape");
    } else {
      assert.equal(fb.scene.horizon, sc.horizon, x.asset + ": horizon");
      if (stored) assert.equal(fb.scene.pitch, sc.pitch, x.asset + ": pitch, exactly");
      else {
        const [sw, sh] = x.shot.size.split("x").map(Number);
        assert.equal(pitchForHorizon(sc.fov, sw / sh / x.reference_views, sc.horizon), sc.pitch, x.asset + ": the stored pitch is these words at the stored shape");
        assert.equal(fb.scene.pitch, pitchForHorizon(sc.fov, fb.size.split("x")[0] / fb.size.split("x")[1] / x.reference_views, sc.horizon), x.asset + ": the fallback's at the real shape");
      }
    }
    rows.push(x.asset);
  }
  // the exact matches: every one-view item, Rolling hills and Islands (11)
  const exact = LIVE.filter((x) => { const fb = itemShot(root, x.asset, { judgedAs: "scene" }); return fb.scene.fov === x.shot.scene.fov && fb.scene.horizon === x.shot.scene.horizon && fb.scene.pitch === x.shot.scene.pitch; }).map((x) => x.asset).sort();
  assert.deepEqual(exact, ["rocks-scree-slopes", "sky-distance-fog", "sky-dynamic-sky-dome", "sky-sun-and-moon-discs", "sky-volumetric-looking-clouds", "terrain-caves", "terrain-flat-terrain", "terrain-islands", "terrain-rolling-hills", "vegetation-short-grass", "water-shorelines"]);
  assert.equal(rows.length, 25);
});

test("a two-view scene is not in set-up v1: the shoot refuses it plainly (exit 7); its round is shot the usual way", () => {
  const it = itemShot(root, "terrain-rolling-hills", { judgedAs: "scene" });
  assert.equal(it.views, 2);
  assert.match(twoViewOut(it), /two views in one picture/);
  assert.equal(twoViewOut(itemShot(root, "sky-sun-and-moon-discs", { judgedAs: "scene" })), null);
  const run = spawnSync(process.execPath, [join(here, "scene-setup.mjs"), "plan", "--asset", "terrain-rolling-hills", "--judged-as", "scene", "--root", root], { encoding: "utf8", windowsHide: true });
  assert.equal(run.status, 7, run.stderr);
  assert.match(JSON.parse(run.stdout).not_in_v1, /without --setup/);
});

test("the catalogue's camera words: placed horizons, a ground cover's tilt, a look-up", () => {
  assert.deepEqual(cameraFraming({ fov: 60, horizon: "above the top of the frame (never in the picture)", aim: "pitched down about 20 degrees, looking across the slope" }, 1536 / 886), { fov: 60, horizon: 1, pitch: -20 });
  assert.deepEqual(cameraFraming({ fov: 90, horizon: "along the bottom tenth, a thin strip" }, 1536 / 864), { fov: 90, horizon: 0.1, pitch: 24.2 });
  assert.deepEqual(cameraFraming({ fov: 80, horizon: "below the frame: the camera looks up at about 45 degrees" }, 1.5).pitch, 45);
  assert.equal(placesHorizon("hidden by the cliff face, a strip of sky along the top of the frame"), false);
  assert.equal(placesHorizon("a little above the middle, about 58% up from the bottom"), true);
  assert.equal(horizonForPitch(60, 1536 / 886, -20), 1);
});

test("the card's own values win over the catalogue", () => {
  const card = { judged_as: "object", shot: { camera: { cam_yaw_deg: 30, cam_pitch_deg: 10 }, studio: { backdrop_grey: 120, floor_grey: 130 }, size: "1536x1024", scene: null } };
  const it = itemShot(root, "buildings-apartment-buildings", { card });
  assert.equal(it.source, "card");
  assert.equal(it.camera.cam_yaw_deg, 30);
  const s = setupFor(it);
  assert.deepEqual([s.camera.yaw_deg, s.camera.pitch_deg, s.backdrop.backdrop_grey, s.backdrop.warmth], [30, 10, 120, 0]);
});

test("an object's view 0 params are exactly the server's (server-views objectPlan view0, Evani.App's drawPlan)", () => {
  for (const asset of ["rocks-pebbles", "buildings-apartment-buildings"]) {
    const it = itemShot(root, asset, { judgedAs: "object" });
    const s = setupFor(it);
    assert.equal(refusal(s, it), null, asset);
    assert.deepEqual(view0Params(s), objectPlan(1, it.camera, it.studio)[0].params, asset);
  }
});

test("a move past the allowance is refused naming the field; within it is taken", () => {
  const it = itemShot(root, "rocks-pebbles", { judgedAs: "object" });
  assert.equal(refusal(setupFor(it, { "camera.yaw_deg": it.camera.cam_yaw_deg + 25 }), it)?.field, "camera.yaw_deg");
  assert.equal(refusal(setupFor(it, { "camera.yaw_deg": it.camera.cam_yaw_deg + 8 }), it), null);
  assert.equal(refusal(setupFor(it, { "camera.pitch_deg": 120 }), it)?.field, "camera.pitch_deg", "the range first");
});

test("a build's words say what it draws; the shoot refuses what it can't (exit 7) and a set-up the server refuses (exit 6)", () => {
  assert.deepEqual(capabilitiesOf("kit.proc_field.cam_eye_m kit.proc_field.cam_fov_deg kit.proc_field.staging"), ["player", "staging"]);
  const dist = mkdtempSync(join(tmpdir(), "scene-setup-dist-"));
  writeFileSync(join(dist, "app.js"), "kit.proc_field.cam_eye_m kit.proc_field.cam_fov_deg kit.proc_field.staging kit.proc_field.studio_backdrop kit.proc_field.cam_aim_y kit.proc_field.cam_lens_deg");
  const run = (...a) => spawnSync(process.execPath, [join(here, "scene-setup.mjs"), ...a, "--root", root], { encoding: "utf8", windowsHide: true });
  const sky = run("shoot", "--asset", "sky-sun-and-moon-discs", "--judged-as", "scene", "--dist", dist, "--out", join(dist, "out"));
  assert.equal(sky.status, 7, sky.stderr);
  assert.match(sky.stderr, /can't draw stageSet/);
  const far = run("shoot", "--asset", "rocks-pebbles", "--judged-as", "object", "--set", "camera.pitch_deg=60", "--dist", dist, "--out", join(dist, "out"));
  assert.equal(far.status, 6, far.stderr);
  assert.match(far.stderr, /staging\.setup camera\.pitch_deg/);
  const plan = run("plan", "--asset", "rocks-pebbles", "--judged-as", "object");
  assert.equal(plan.status, 0, plan.stderr);
  assert.equal(JSON.parse(plan.stdout).setup.backdrop.kind, "sweep");
});

test("a build without the stage_set and exposure words draws neither: the shoot refuses such a set-up (exit 7)", () => {
  assert.deepEqual(capabilitiesOf("kit.proc_field.cam_eye_m kit.proc_field.cam_fov_deg kit.proc_field.staging"), ["player", "staging"]);
  assert.deepEqual(capabilitiesOf("kit.proc_field.cam_eye_m kit.proc_field.cam_fov_deg kit.proc_field.stage_set kit.proc_field.exposure"), ["player", "stageSet", "exposure"]);
  const sm = itemShot(root, "sky-sun-and-moon-discs", { judgedAs: "scene" });
  const s = setupFor(sm, { "light.exposure": 1.2 });
  assert.deepEqual(needs(s, "scene").filter((n) => !capabilitiesOf("kit.proc_field.cam_eye_m kit.proc_field.cam_fov_deg").includes(n)), ["stageSet", "exposure"]);
  assert.equal(view0Params(s)["kit.proc_field.exposure"], 1.2);
});

test("the render app's plain refusal is read from its console line and its stats line (asset-shoot exit 8)", async () => {
  const { reasonOfLine, reasonOfStats, refusedMessage, REFUSED_HOOK, REFUSED_EXIT } = await import("./field-refused.mjs");
  assert.equal(reasonOfLine('{"reason":"grass \'x\' can\'t be drawn by this render app"}'), "grass 'x' can't be drawn by this render app");
  assert.equal(reasonOfLine("not json"), null);
  assert.equal(reasonOfLine(null), null);
  assert.equal(reasonOfStats({ triangles: 0, refused: "the grass module isn't in this build" }), "the grass module isn't in this build");
  assert.equal(reasonOfStats({ triangles: 10 }), null);
  assert.equal(REFUSED_EXIT, 8);
  assert.match(refusedMessage("why"), /^asset-shoot: refused by the render app: why/);
  // The page hook keeps the line the app logs (the kit's refused_line format).
  const { runInNewContext } = await import("node:vm");
  const ctx = { window: {}, console: { log: () => {} }, String };
  runInNewContext(REFUSED_HOOK + ';console.log(\'evani-field-refused {"reason":"no grass"}\');', ctx);
  assert.equal(reasonOfLine(ctx.window.__fieldRefused), "no grass");
  // asset-shoot.mjs reads it and stops with exit 8.
  const src = readFileSync(join(here, "asset-shoot.mjs"), "utf8");
  assert.match(src, /REFUSED_HOOK \+/);
  assert.match(src, /code = REFUSED_EXIT/);
});

test("the shot waits on the ready signal when the build has it, else the measured 40 s (staging-lost)", async () => {
  const { warmFor, WARM_WITH_SIGNAL_MS, WARM_FIXED_MS, NOT_READY_EXIT } = await import("./scene-setup.mjs");
  assert.equal(warmFor("...kit.proc_field.cam_free...pipelinesBusy...readyToShoot...readyState..."), WARM_WITH_SIGNAL_MS);
  assert.equal(warmFor("...kit.proc_field.cam_free...pipelinesBusy..."), WARM_FIXED_MS);
  assert.equal(WARM_FIXED_MS, 40000);
  // Its own exit for "not ready", apart from its refusals (6, 7) and the render app's refusal (8).
  assert.ok(![0, 6, 7, 8].includes(NOT_READY_EXIT));
  // asset-shoot.mjs takes the ceiling and says "not ready to shoot" (Evani.App's worker reads both words).
  const shoot = readFileSync(join(here, "asset-shoot.mjs"), "utf8");
  for (const w of ["readyToShoot", "ready-timeout-s", "not ready to shoot"]) assert.ok(shoot.includes(w), w);
});
