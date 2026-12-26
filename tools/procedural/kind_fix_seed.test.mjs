// node --test tools/procedural/kind_fix_seed.test.mjs
// The owner's kind-fix seed (kind_fix_seed.mjs): for the reviewed items it names the very picture the website locks
// (so only the kind, the prompt and the size change), a scene kind from the picture's camera, the corrected prompt
// with no studio wording, and the picture's own render size; a picture that differs from the lock is refused.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import crypto from "node:crypto";
import { referenceFixture } from "./reference_fixture.mjs";
import { parseArgs, build, write, pictureSize, pictureFormat, nameBytesClash, scenePrompt } from "./kind_fix_seed.mjs";
import { aimWords, websiteKind } from "./swap_locked_target.mjs";

const MAN = "tools/procedural/audit/kind_fix_2026_11_13/kinds.json";
const ROOT = await referenceFixture([MAN]);
const M = JSON.parse(fs.readFileSync(path.join(ROOT, MAN), "utf8"));
const sha = f => crypto.createHash("sha256").update(fs.readFileSync(f)).digest("hex");
const tmp = () => { const d = path.join(ROOT, ".evani", "tmp", "kind-fix-seed-test", String(process.pid)); fs.mkdirSync(d, { recursive: true }); return d; };

test("the reviewed list: every fix names the catalogue picture the website locks and what it shows; studio stills stay out", () => {
  assert.deepEqual(Object.keys(M.fix).sort(), ["sky-distance-fog", "sky-dynamic-sky-dome", "sky-sun-and-moon-discs", "terrain-caves"]);
  for (const [asset, F] of Object.entries(M.fix)) {
    assert.equal(sha(path.join(ROOT, "apps/material-view/assets/proc-refs", asset + ".jpg")), F.lock, asset);
    assert.ok(F.looked_at.length > 40, asset);
  }
  assert.match(M.not_fixed["sky-volumetric-looking-clouds"].why, /studio still/);
});

test("the seed: the same pictures, a scene kind from each picture's camera, the corrected prompt and the picture's own size", () => {
  const out = path.join(tmp(), "kind-fix-seed.json");
  const B = build(parseArgs(["--root", ROOT, "--manifest", MAN, "--seed", out]));
  assert.deepEqual(B.refused, []);
  assert.deepEqual(write(B, M), []);
  const want = { "sky-sun-and-moon-discs": [60, 0.12, 13.9, "1536x864"], "sky-dynamic-sky-dome": [90, 0.1, 24.2, "1536x864"], "sky-distance-fog": [60, 0.5, 0, "1536x886"], "terrain-caves": [70, 0.5, 0, "1536x864"] };
  for (const it of B.items) {
    assert.equal(sha(path.resolve(path.dirname(out), it.reference)), M.fix[it.asset].lock, it.asset + ": the locked picture itself");
    const [fov, horizon, pitch, size] = want[it.asset];
    assert.deepEqual([it.kind.refClass, it.kind.framing, it.kind.views], ["scene", "scene", 1], it.asset);
    assert.deepEqual([it.kind.scene.fov, it.kind.scene.horizon, it.kind.scene.pitch, it.size], [fov, horizon, pitch, size], it.asset);
    assert.doesNotMatch(it.prompt, /studio photo of|neutral grey backdrop/i, it.asset);
    assert.ok(it.kind.scene.show.length <= 400 && it.kind.scene.time.length <= 400, it.asset);
    const wh = pictureSize(fs.readFileSync(path.resolve(path.dirname(out), it.reference)));
    assert.equal(it.size, "1536x" + Math.round((1536 * wh[1]) / wh[0] / 2) * 2, it.asset);
  }
});

test("a picture that is not the website's lock is refused, and nothing is written", () => {
  const d = tmp(), man = path.join(d, "kinds.json"), out = path.join(d, "never.json");
  fs.writeFileSync(man, JSON.stringify({ ...M, fix: { "terrain-caves": { ...M.fix["terrain-caves"], lock: "0".repeat(64) } } }));
  const B = build(parseArgs(["--root", ROOT, "--manifest", man, "--seed", out]));
  assert.equal(B.items.length, 0); assert.match(B.refused[0], /not the website's lock/);
  assert.equal(fs.existsSync(out), false);
});

test("every picture the seed names has a name that agrees with its bytes; Distance fog (a PNG saved as .jpg) is named by a .png copy", () => {
  const out = path.join(tmp(), "names", "kind-fix-seed.json");
  const B = build(parseArgs(["--root", ROOT, "--manifest", MAN, "--seed", out]));
  assert.deepEqual(write(B, M), []);
  assert.deepEqual(B.copies.map(c => c.asset), ["sky-distance-fog"]);
  const fog = JSON.parse(fs.readFileSync(out, "utf8")).items.find(i => i.asset === "sky-distance-fog");
  assert.equal(fog.reference, "kind-fix-refs/sky-distance-fog.png");
  for (const it of B.items) {
    const f = path.resolve(path.dirname(out), it.reference), b = fs.readFileSync(f);
    assert.equal(nameBytesClash(f, b), null, it.asset);
    assert.equal(path.extname(f).slice(1), pictureFormat(b), it.asset);
  }
});

test("a picture whose name and bytes disagree is refused by name; one that is no picture at all is refused", () => {
  const png = fs.readFileSync(path.join(ROOT, "apps/material-view/assets/proc-refs/sky-distance-fog.jpg"));
  assert.equal(pictureFormat(png), "png");
  assert.match(nameBytesClash("x/sky-distance-fog.jpg", png), /named jpg but its bytes are PNG/);
  assert.equal(nameBytesClash("x/sky-distance-fog.png", png), null);
  assert.equal(nameBytesClash("x/a.jpeg", Buffer.from([0xff, 0xd8, 0xff, 0xe0, 0, 0])), null);
  assert.match(nameBytesClash("x/a.png", Buffer.from("not a picture at all")), /not a PNG, JPEG or WebP/);
  // A seed that would name the misnamed catalogue file itself is never written.
  const out = path.join(tmp(), "bad", "seed.json");
  const B = build(parseArgs(["--root", ROOT, "--manifest", MAN, "--seed", out]));
  B.copies.length = 0;
  const fog = B.items.find(it => it.asset === "sky-distance-fog");
  fog.reference = path.relative(path.dirname(out), path.join(ROOT, "apps/material-view/assets/proc-refs/sky-distance-fog.jpg")).replace(/\\/g, "/");
  const bad = write(B, M);
  assert.equal(bad.length, 1, bad.join("; "));
  assert.match(bad[0], /^sky-distance-fog: sky-distance-fog\.jpg is named jpg but its bytes are PNG/);
  assert.equal(fs.existsSync(out), false);
});

test("a scene-class item gets the scene template (a still from the player's camera), never studio wording; the seed agrees with the website", () => {
  const RC = JSON.parse(fs.readFileSync(path.join(ROOT, "catalog/procedural/ref_classes.json"), "utf8"));
  assert.equal(RC.classes.scene.lead_photoreal, "Player-camera photo of");
  // the same template text the tab carries (and Evani.App's copy of it, classes.js)
  assert.ok(fs.readFileSync(path.join(ROOT, "tools/evani-commons-tab/classes.js"), "utf8").includes(JSON.stringify(RC.classes.scene.template)));
  const out = path.join(tmp(), "scene", "kind-fix-seed.json");
  const B = build(parseArgs(["--root", ROOT, "--manifest", MAN, "--seed", out]));
  assert.deepEqual(B.refused, []);
  for (const it of B.items) {
    const F = M.fix[it.asset], L = F.live;
    assert.doesNotMatch(it.prompt, /studio photo of|neutral grey backdrop|whole object in frame/i, it.asset);
    if (F.words === "staged") assert.ok(F.words_why.length > 40, it.asset);
    else assert.ok(it.prompt.startsWith("Player-camera photo of "), it.asset + ": " + it.prompt.slice(0, 40));
    assert.equal(it.size, L.size, it.asset + " size as live");
    if (it.asset === "sky-sun-and-moon-discs") {
      // corrected to the picture on 2026-11-14 and re-applied live: the seed's text is the website's, word for word,
      // "tilted up about 14 degrees" from its pitch 13.9 (the template's {aim}) and its horizon words
      assert.ok(F.reapply.length > 40);
      assert.equal(it.prompt, L.prompt, "Sun and moon's prompt as live, word for word");
      assert.match(it.prompt, /on the ground, tilted up about 14 degrees, 60 degree horizontal field of view, horizon low in the frame, about 12% up from the bottom, a thin dark strip of open fields/);
      assert.deepEqual([it.kind.scene.horizon, it.kind.scene.pitch], [0.12, 13.9]);
      continue;
    }
    assert.deepEqual([it.kind.framing, it.kind.scene.fov, it.kind.scene.horizon, it.kind.scene.pitch, it.kind.scene.eye], [L.framing, L.scene.fov, L.scene.horizon, L.scene.pitch, L.scene.eye], it.asset + " camera as live");
    if (it.asset === "sky-dynamic-sky-dome") {
      assert.ok(F.reapply.length > 40);
      // the one correction: the live prompt is the staged one ("no meadow, no hills") against a picture that shows them
      assert.match(L.prompt, /no meadow.*no hills/);
      assert.match(it.prompt, /horizon along the bottom tenth, a thin strip of open meadow and distant low hills/);
      assert.match(it.prompt, /on the ground, tilted up about 24 degrees, 90 degree/, "its tilt from its pitch 24.2");
    } else {
      assert.equal(it.prompt, L.prompt, it.asset + " prompt as live");
      assert.deepEqual([it.kind.scene.show, it.kind.scene.time], [L.scene.show, L.scene.time], it.asset + " words as live");
    }
  }
  // the template filled from the catalogue's own player-camera words alone
  assert.match(scenePrompt(ROOT, "terrain-caves"), /^Player-camera photo of Caves \(Terrain and landforms\): inside a cave passage.*70 degree horizontal field of view, horizon near the middle\. .*as the player sees it\.$/);
  assert.match(scenePrompt(ROOT, "terrain-caves"), /on the ground, level, 70 degree/);
  assert.throws(() => scenePrompt(ROOT, "geometry-cube-cuboid"), /not a scene-class asset|not in library/);
});

test("the scene template says level only for a level camera, else tilted up or down about N degrees from the item's own pitch", () => {
  const RC = JSON.parse(fs.readFileSync(path.join(ROOT, "catalog/procedural/ref_classes.json"), "utf8"));
  assert.ok(RC.classes.scene.template.includes("on the ground, {aim}, {fov} degree"));
  assert.doesNotMatch(RC.classes.scene.template, /on the ground, level/);
  assert.equal(aimWords({ fov: 70, horizon: "near the middle" }), "level");
  assert.equal(aimWords({ fov: 60, horizon: "low in the frame, about 12% up from the bottom" }, "1536x864"), "tilted up about 14 degrees");
  assert.equal(aimWords({ fov: 60, horizon: "on the upper third" }), "tilted down about 6 degrees");
  assert.equal(aimWords({ fov: 60, horizon: "high in the frame, about 74% up from the bottom" }, "1536x886"), "tilted down about 9 degrees");
  assert.equal(aimWords({ fov: 75, horizon: "along the bottom quarter", aim: "tilted up about 12 degrees" }), "tilted up about 12 degrees", "a camera's own aim words win");
  assert.equal(aimWords({}, "1536x864", 24.2), "tilted up about 24 degrees", "a kept pitch");
  assert.equal(aimWords({}, "1536x864", 0.4), "level");
  // the words agree with the pitch the website kind gets, at the picture's own size
  for (const [asset, size] of [["terrain-flat-terrain", "1536x886"], ["water-shorelines", "1536x886"], ["terrain-caves", "1536x864"]]) {
    const k = websiteKind(ROOT, asset, size), n = Math.round(Math.abs(k.scene.pitch));
    assert.ok(scenePrompt(ROOT, asset, "photoreal", { size }).includes(n < 1 ? "on the ground, level," : "on the ground, tilted " + (k.scene.pitch > 0 ? "up" : "down") + " about " + n + " degrees,"), asset);
  }
  // the tab's copy carries the same words for every one-view, unstaged scene asset (refclass.js fills {aim} from it)
  const js = fs.readFileSync(path.join(ROOT, "tools/evani-commons-tab/classes.js"), "utf8");
  const AS = JSON.parse(js.slice(js.indexOf("{"), js.lastIndexOf("}") + 1));
  assert.equal(AS.scene_aim["terrain-flat-terrain"], "tilted down about 9 degrees");
  assert.equal(AS.scene_aim["terrain-caves"], "level");
  assert.ok(!("sky-volumetric-looking-clouds" in AS.scene_aim), "a staged asset takes its staged camera's aim");
  assert.ok(fs.readFileSync(path.join(ROOT, "tools/evani-commons-tab/refclass.js"), "utf8").includes("aim: sceneAim(k, F)"));
});

test("staged words or pinned values without their reason are refused", () => {
  const d = tmp(), man = path.join(d, "kinds-noreason.json");
  const fog = { ...M.fix["sky-distance-fog"] }; delete fog.words_why;
  const sun = { ...M.fix["sky-sun-and-moon-discs"] }; delete sun.pin_why;
  fs.writeFileSync(man, JSON.stringify({ ...M, fix: { "sky-distance-fog": fog, "sky-sun-and-moon-discs": sun } }));
  const B = build(parseArgs(["--root", ROOT, "--manifest", man, "--seed", path.join(d, "never2.json")]));
  assert.equal(B.items.length, 0);
  assert.ok(B.refused.some(x => /sky-distance-fog: .*words_why/.test(x)) && B.refused.some(x => /sky-sun-and-moon-discs: .*pin_why/.test(x)), B.refused.join("; "));
});
