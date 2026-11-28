// One-off record of the 2026-11-13 tree audit, part 2: the target wording (catalog/procedural/ref_classes.json and the
// `staging` switch in library.json). Every block inside a scene is shown alone (rule R9) and its description names only
// itself (R10): a new staging, `alone`, and the staged entry of each of the eleven blocks that were still shown as a
// whole landscape. It edits the two hand-written files as text, so their layout stays; it refuses to run twice.
//   node tools/procedural/audit/leaf_targets_2026_11_13.mjs
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..", "..");
const RCF = path.join(ROOT, "catalog/procedural/ref_classes.json"), LIBF = path.join(ROOT, "catalog/procedural/library.json");
let rc = fs.readFileSync(RCF, "utf8"), lib = fs.readFileSync(LIBF, "utf8");
const crlf = rc.includes("\r\n"), libCrlf = lib.includes("\r\n"); rc = rc.replace(/\r\n/g, "\n"); lib = lib.replace(/\r\n/g, "\n");
if (rc.includes('"alone": {')) { console.error("leaf targets: ref_classes.json already has the `alone` staging"); process.exit(1); }
const swap = (text, a, b, what) => { if (!text.includes(a)) throw new Error("not found: " + what); return text.replace(a, () => b); };

const NEAR_FAR = "the camera looks down at the ground ahead, so the {s} fills the frame from about 2 m in front of the player's feet along the bottom edge to about {far} m away along the top edge; the horizon and the sky are above the top of the frame and never in the picture";
const cover = (s, far) => ({ fov: 60, horizon: "above the top of the frame (never in the picture)", aim: "pitched down about 20 degrees", frame: NEAR_FAR.replace("{s}", s).replace("{far}", far) });
const coverAuthor = (s, far, ground) => `Capture the round with the game's own camera at a standing player's eye height (1.7 m), pitched down about 20 degrees, so that only the ${s} is in the frame from about 2 m ahead to about ${far} m: no sky, no skyline. Show it ${ground} with nothing else on it; change only the ${s}.`;
const SKYSTRIP = "a thin, flat, featureless dark ground strip along the bottom tenth only places the horizon";

// kind: which isolation the block gets (staging.alone.kinds). Each entry: camera, show, frame, exclude, time, focus, subject, context, compare, author.
const STAGED = {
  "vegetation-short-grass": (c => ({ kind: "cover", camera: { fov: c.fov, horizon: c.horizon, aim: c.aim }, frame: c.frame,
    show: "a level field of short grass and nothing else: along the bottom edge single blades about 2 m from the player's feet, each blade readable; in the middle of the frame the grass 5 to 15 m away as fine clumps and tufts with soft lighter and darker patches; along the top edge the same grass about 50 m away as one even green texture",
    exclude: "no sky, no horizon, no skyline, no clouds, no trees, no bushes, no hedges, no hills, no rocks, no flowers, no weeds, no bare patches of soil, no paths, no fences, no buildings",
    time: "Mid-morning sun from one side, soft shadows between the blades",
    focus: "the short grass only: blade shape, width, length and bend, density and clumping, its colour and the variation from blade to blade and patch to patch, the sheen on the blades, and how the detail fades from single blades near the player to one even texture far away",
    subject: "the short grass only: its blades (shape, length, bend and sheen), its density and clumping, its colour and variation, and how it reads near, in the middle distance and far away",
    context: "the ground under the grass and anything else that slips into the frame: never scored",
    compare: "Compare it band by band: the near blades along the bottom of the frame (shape, width, length, bend, sheen and density at their real size), the middle distance (clumps, patches and colour variation) and the far grass along the top (its colour and value, and how the blades fade into one texture with no shimmer and no visible line where the detail stops).",
    author: coverAuthor("short grass", 50, "on plain level ground") }))(cover("short grass", 50)),
  "vegetation-long-grass": (c => ({ kind: "cover", camera: { fov: c.fov, horizon: c.horizon, aim: c.aim }, frame: c.frame,
    show: "a level field of long grass and nothing else: along the bottom edge single knee-high blades and seed heads about 2 m from the player's feet, each one readable; in the middle of the frame the grass 5 to 15 m away as leaning clumps and swathes; along the top edge the same grass about 50 m away as one soft, streaked texture",
    exclude: "no sky, no horizon, no skyline, no clouds, no trees, no bushes, no hedges, no hills, no rocks, no flowers, no bare patches of soil, no paths, no fences, no buildings",
    time: "Mid-morning sun from one side, the seed heads catching the light",
    focus: "the long grass only: blade and seed-head shape, height, bend and lean, density and clumping, its colour and the variation between green blades and paler seed heads, and how the detail fades from single blades near the player to one streaked texture far away",
    subject: "the long grass only: its blades and seed heads (shape, height, bend and lean), its density and clumping, its colour and variation, and how it reads near, in the middle distance and far away",
    context: "the ground under the grass and anything else that slips into the frame: never scored",
    compare: "Compare it band by band: the near blades and seed heads along the bottom of the frame (shape, height, bend, lean and density at their real size), the middle distance (clumps, swathes and colour variation) and the far grass along the top (its colour and value, and how the blades fade into one texture with no shimmer and no visible line where the detail stops).",
    author: coverAuthor("long grass", 50, "on plain level ground") }))(cover("long grass", 50)),
  "agriculture-crop-rows": (c => ({ kind: "cover", camera: { fov: c.fov, horizon: c.horizon, aim: c.aim }, frame: c.frame,
    show: "a level field of crop rows and nothing else: straight, parallel lines of one low leafy crop on ridged, furrowed earth, running away from the player; along the bottom edge single plants about 2 m away, each one readable; in the middle of the frame the crop 5 to 15 m away as green lines with dark furrows between them; along the top edge the lines about 50 m away drawn together into fine stripes",
    exclude: "no sky, no horizon, no skyline, no trees, no hedges, no hills, no weeds, no paths, no fences, no machines, no buildings",
    time: "Mid-morning sun from one side, shadow in the furrows",
    focus: "the crop rows only: the plants (their shape, size and colour), their spacing in the line and the spacing of the lines, the ridges and furrows between them, and how the lines draw together and fade with distance",
    subject: "the crop rows only: the plants, their spacing, the ridges and furrows, and how the lines read near, in the middle distance and far away",
    context: "anything that slips into the frame beside the crop and its furrowed earth: never scored",
    compare: "Compare it band by band: the near plants along the bottom of the frame (leaf shape, size and colour, the gaps between plants), the middle distance (how straight and evenly spaced the lines are, the furrows' depth and shadow) and the far crop along the top (how the lines draw together and fade into stripes).",
    author: coverAuthor("crop", 50, "on plain level ground") }))(cover("crop", 50)),
  "water-ocean-waves": { kind: "cover", camera: { fov: 60, horizon: "above the top of the frame (never in the picture)", aim: "pitched down about 19 degrees" },
    frame: "the camera looks down at the water ahead, so the waves fill the frame from just in front of the viewer along the bottom edge to about 100 m away along the top edge; the horizon and the sky are above the top of the frame and never in the picture",
    show: "open ocean waves and nothing else: a moderate swell with smaller wind waves and fine ripples riding on it; along the bottom edge the waves just ahead of the viewer, dark and clear with sharp ripples and glints; in the middle of the frame crests and troughs 10 to 30 m away; along the top edge the waves about 100 m away drawn together into a fine, even pattern",
    exclude: "no sky, no horizon, no shore, no beach, no land, no rocks, no boats, no birds, no foam, no whitecaps",
    time: "Mid-morning sun from one side and out of frame, a clear sky seen only as its reflection",
    focus: "the ocean waves only: the swell's height, length and direction, the smaller waves and ripples riding on it, the colour and clarity from crest to trough, the glints and reflections, and how the pattern tightens and fades with distance",
    subject: "the ocean waves only: the swell, the smaller waves and ripples on it, their colour, clarity, glints and reflections, and how they read near, in the middle distance and far away",
    context: "anything that slips into the frame beside the waves: never scored",
    compare: "Compare it band by band: the near waves along the bottom of the frame (ripple size, sharpness, glints and colour), the middle distance (crest spacing, height and direction of the swell, the light and dark sides of each wave) and the far waves along the top (how the pattern tightens and its colour and value flatten, with no repeating tile showing).",
    author: "Capture the round with the game's own camera 1.7 m above the waves, pitched down about 19 degrees, so that only the waves are in the frame from just ahead to about 100 m: no sky, no skyline, no shore. Change only the waves." },
  "water-wave-foam": (c => ({ kind: "cover", neutral: ["water*"], camera: { fov: c.fov, horizon: c.horizon, aim: c.aim }, frame: c.frame,
    show: "white foam and nothing else, lying on plain, dark, nearly flat water that is only its staging: along the bottom edge a patch of fresh white foam about 2 m away with its bubbles and holes readable; in the middle of the frame streaks and lace patterns of thinning foam 5 to 20 m away; toward the top edge the last faint, broken lines of foam fading out about 50 m away",
    exclude: "no sky, no horizon, no shore, no beach, no sand, no rocks, no breaking waves, no boats, no birds",
    time: "Overcast, soft even daylight",
    focus: "the foam only: its whiteness and thickness, the bubbles and holes at close range, the lace and streak patterns as it thins, its soft broken edges and how it fades out",
    subject: "the foam only: its whiteness and thickness, its bubbles and holes, its lace and streak patterns, its edges and how it fades out",
    context: "the plain dark water under the foam: staging only, never scored",
    compare: "Compare it band by band: the near foam along the bottom of the frame (bubble size, holes, thickness and whiteness), the middle distance (the lace and streak patterns, how open they are and how they stretch) and the far foam toward the top (how it thins, breaks up and fades out).",
    author: "Capture the round with the game's own camera 1.7 m above plain, dark, nearly flat water, pitched down about 20 degrees, with your foam on it from about 2 m ahead to about 50 m: no sky, no skyline, no shore. Change only the foam." }))(cover("foam", 50)),
  "rocks-scree-slopes": { kind: "cover", camera: { fov: 60, horizon: "above the top of the frame (never in the picture)", aim: "pitched down about 20 degrees, looking across the slope" },
    frame: "the camera stands on the slope and looks across and down it, so the scree fills the frame from about 2 m away along the bottom edge to about 40 m away along the top edge; the skyline and the sky are above the top of the frame and never in the picture",
    show: "a scree slope and nothing else: a steep, even slope of loose, angular broken rock lying at its angle of rest; along the bottom edge single blocks and plates about 2 m away with sharp edges, flat fracture faces and dark gaps between them; in the middle of the frame the scree 5 to 15 m away sorted into bands of larger and smaller stones; along the top edge the same slope about 40 m away as one rough grey texture",
    exclude: "no sky, no skyline, no peaks, no cliffs, no grass, no moss, no plants, no snow, no water",
    time: "Mid-morning sun from one side, hard shadows in the gaps",
    focus: "the scree only: the size, shape and sorting of its broken rock, the sharp edges and fracture faces, the dark gaps and how the stones rest on each other, the slope's even angle, its colour and value, and how the detail fades into one rough texture far away",
    subject: "the scree only: its broken rock (size, shape, sorting, edges and fracture faces), the gaps between the stones, the slope's angle, its colour, and how it reads near, in the middle distance and far away",
    context: "anything that slips into the frame beside the scree, and the look of a single rock (Medium rocks is judged in its own column): never scored here",
    compare: "Compare it band by band: the near stones along the bottom of the frame (size range, sharp edges, fracture faces, the depth and darkness of the gaps), the middle distance (the sorting into bands, the slope's even angle) and the far scree along the top (its colour and value, and how the stones fade into one rough texture).",
    author: "Capture the round with the game's own camera standing on the slope at eye height (1.7 m), looking across and down it, pitched down about 20 degrees, so that only the scree is in the frame from about 2 m to about 40 m: no sky, no skyline, no peaks. Change only the scree." },
  "rocks-rock-walls": { kind: "face", camera: { fov: 60, horizon: "outside the frame (the face hides it)", aim: "level" },
    frame: "the camera stands square on to the face about 6 m back, so the rock fills the frame edge to edge; its top, the sky above it and the ground at its foot are outside the frame",
    show: "a natural rock face and nothing else, filling the frame edge to edge: near-vertical, layered, jointed rock with beds and ledges a hand to a metre thick, vertical joints and cracks, broken corners, small overhangs with shadow under them, and weathering stains running down it",
    exclude: "no sky, no ground, no scree, no plants, no moss, no trees, no water",
    time: "Mid-morning sun from one side, raking across the face",
    focus: "the rock face only: the thickness and run of its beds and ledges, the spacing and depth of its joints and cracks, its relief (ledges, overhangs and broken corners casting real shadows), its colour, value and staining, and the grain of the rock at close range",
    subject: "the rock face only: its beds and ledges, its joints and cracks, its relief and shadows, its colour and staining, and the grain of the rock",
    context: "anything that slips into the frame beside the rock: never scored",
    compare: "Compare the face area by area: the thickness and run of its beds and ledges, the spacing and depth of its joints and cracks, the relief (ledges, overhangs and broken corners casting real shadows, not painted lines), its colour, value and staining, and the grain of the rock at close range.",
    author: "Capture the round with the game's own camera at eye height (1.7 m), level and square on to the face from about 6 m, so the rock fills the frame edge to edge: no sky, no ground. Change only the rock face." },
  "sky-dynamic-sky-dome": { kind: "skyfield", neutral: [], camera: { fov: 90, horizon: "along the bottom tenth, on a thin, flat, featureless dark ground strip", aim: "tilted up so the sky fills nine tenths of the frame" },
    frame: "the sky fills the frame; " + SKYSTRIP,
    show: "the whole sky from the horizon to high overhead and nothing else: pale, milky blue-white along the horizon deepening to a clear deep blue towards the top of the frame, a few scattered fair-weather cumulus clouds in the middle sky, the sun out of frame to the upper left with its glow brightening that side of the sky",
    exclude: "no meadow, no grass, no fields, no trees, no hills, no mountains, no buildings, no birds, no aircraft",
    time: "Mid-morning, the sun out of frame to the upper left",
    focus: "the sky dome only: its colour and value from the horizon to the top of the frame, the brightening toward the sun, the paler band along the horizon, and how its clouds sit in it",
    subject: "the sky dome only: its colour and value gradient from horizon to zenith, the brightening toward the sun, the paler band along the horizon, and how its clouds and discs sit in it",
    context: "the thin ground strip that places the horizon, and the look of the clouds and of the sun and moon discs themselves (each is judged in its own column)",
    compare: "Compare the sky zone by zone: its colour and value at the horizon, a third of the way up, two thirds up and at the top of the frame; the side toward the sun against the side away from it; the width and paleness of the band along the horizon; and where the clouds sit and how the sky shows between them.",
    author: "Capture the round with the game's own camera at eye height (1.7 m), tilted up so the sky fills nine tenths of the frame over a thin, flat, featureless dark ground strip: no meadow, hills or trees along the horizon. Change only the sky dome." },
  "sky-sun-and-moon-discs": { kind: "skyfield", neutral: ["sky", "skies"], camera: { fov: 60, horizon: "along the bottom tenth, on a thin, flat, featureless dark ground strip", aim: "tilted up about 12 degrees" },
    frame: "a plain, clear, empty sky fills the frame behind the discs; " + SKYSTRIP,
    show: "the sun and the moon and nothing else, in a plain, clear, empty sky that is only their staging: the sun as a small bright disc about 2 degrees above the horizon, with a white core, a soft glow and a warm aureole round it, and a pale thin crescent moon higher up; both discs at their true apparent size (about half a degree across, as a normal lens shows them), not enlarged",
    exclude: "no clouds, no fields, no trees, no hills, no buildings, no birds, no aircraft, no stars",
    time: "Golden hour just before sunset, the sky warm orange near the sun fading to soft blue higher up",
    focus: "the sun and moon discs only: each disc's shape and true angular size, the sun's white core, limb, glow, halo and aureole and the warm light it throws close round it, and the moon's crescent, phase, tilt and brightness",
    subject: "the sun and moon discs only: each disc's shape and true angular size, the sun's white core, limb, glow, halo and aureole and the warm light it throws close round it, and the moon's crescent, phase, tilt and brightness",
    context: "the rest of the sky (its gradient away from the sun is the sky dome's, judged in its own column) and the thin ground strip that places the horizon",
    compare: "Compare disc by disc: the sun's size in degrees and pixels, its white core and limb, the size, colour and falloff of its glow and aureole, and the warm light close round it; the moon's size, its crescent's thickness, tilt and continuity, and its brightness against the sky behind it.",
    author: "Capture the round with the game's own camera at eye height (1.7 m), tilted up about 12 degrees, the discs in a plain, clear, empty sky over a thin, flat, featureless dark ground strip: no clouds, fields or tree line. Change only the discs." },
  "trees-tree-canopies": { kind: "overhead", neutral: ["sky"], camera: { fov: 80, horizon: "below the frame: the camera looks up at about 60 degrees", aim: "tilted up about 60 degrees" },
    frame: "the camera stands under the trees and looks up, so the canopy fills the frame; only a plain, even, pale sky shows through its gaps as backlight",
    show: "a broadleaf tree canopy seen from below and nothing else: branches spreading in from out of frame, layer on layer of leaves from close overhead to the top of the crown, the leaves nearest the light bright and translucent and the inner canopy darker, small gaps of plain pale sky between them",
    exclude: "no trunks in the foreground, no ground, no undergrowth, no buildings, no birds, no clouds, no sun disc",
    time: "Mid-morning, soft light through the leaves",
    focus: "the canopy only: the branch structure, the layers and density of the leaves, the leaf shape and size, the light through them (bright translucent outer leaves, a darker inner canopy) and the size and shape of the gaps",
    subject: "the canopy only: its branches, the layers and density of its leaves, their shape, size and light, and the gaps between them",
    context: "the plain pale sky seen through the gaps: staging only, never scored",
    compare: "Compare it layer by layer: the nearest branches and leaves (shape, size and translucency at their real scale), the middle of the canopy (density, overlap and the darker inner leaves) and its top (how the leaves thin toward the light and the size and shape of the gaps).",
    author: "Capture the round with the game's own camera standing under the trees at eye height (1.7 m), looking up about 60 degrees, so the canopy fills the frame against a plain, even, pale sky: no trunks in the foreground, no ground. Change only the canopy." },
  "trees-dense-forest-clusters": { kind: "stand", camera: { fov: 70, horizon: "near the middle, hidden by the trunks", aim: "level" },
    frame: "the camera stands inside the forest, so the trees fill the frame on every side; no open sky and no open ground beyond the forest are in the picture",
    show: "inside a dense conifer forest and nothing else: straight pine trunks at many depths from 2 m to 40 m away, their lower branches bare and dead, the green crowns closing overhead so that only small scraps of light come through, and the floor a plain, even carpet of fallen needles",
    exclude: "no undergrowth, no ferns, no shrubs, no grass, no flowers, no rocks, no paths, no open sky, no animals",
    time: "Mid-morning, soft light falling in shafts between the trunks",
    focus: "the forest only: how close and how evenly the trunks stand, their sizes and the depth they give from near to far, the bare lower branches, the closed crown overhead, the light and shade between the trunks, and how the trees fade into the dark with distance",
    subject: "the forest only: the spacing, number and sizes of its trunks, the depth from near to far, the closed crown overhead and the light and shade between the trunks",
    context: "the plain needle floor, and the look of a single pine (Pine trees is judged in its own column): never scored here",
    compare: "Compare it depth by depth: the nearest trunks (their spacing and size against the frame), the middle distance (how many trunks overlap, the bare lower branches) and the far forest (how the trunks crowd together and fade into the dark), then the crown overhead (how closed it is and how the light comes through).",
    author: "Capture the round with the game's own camera inside the forest at eye height (1.7 m), level, so the trees fill the frame on every side on a plain needle floor: no undergrowth, no open sky. Change only the forest (its trees' spacing, number and sizes)." },
};

// ---- ref_classes.json
const one = v => JSON.stringify(v).replace(/":/g, '": ').replace(/,"/g, ', "').replace(/\{"/g, '{ "').replace(/"\}/g, '" }'); // one line, spaced like the file
for (const [key, st] of Object.entries(STAGED)) {
  const lines = rc.split("\n"), i = lines.findIndex(l => l.startsWith(`  "${key}": {`));
  if (i >= 0) { // it has its own entry on one line: add its staged entry at the end
    if (!/ \},?$/.test(lines[i])) throw new Error(key + ": its entry is not on one line");
    lines[i] = lines[i].replace(/ \}(,?)$/, (_, c) => `, "staged": ${one(st)} }${c}`);
  } else { // no entry yet: a new line before the effects entries
    const at = lines.findIndex(l => l.startsWith('  "effects-smoke": {')); if (at < 0) throw new Error("no effects-smoke line");
    lines.splice(at, 0, `  "${key}": { "staged": ${one(st)} },`);
  }
  rc = lines.join("\n");
}
const ALONE = {
  label: "One block alone, the only subject of the picture",
  reference: "A still of the block alone, framed so that it is the only subject: a ground or water cover from a standing player's eye height looking down ahead, filling the frame from the near ground to the far field with no skyline; a rock face square on, filling the frame; the sky over a thin featureless ground strip; a canopy from below; a forest from inside.",
  kinds: { cover: "a ground or water cover, or a slope: standing eye height, looking down ahead, the cover fills the frame from the near ground to the far field; no sky, no skyline (a straight-down close-up would lose the near-to-far falloff a game shows)", face: "a rock face: level and square on from a few metres back, the face fills the frame edge to edge; no sky, no ground", skyfield: "the sky or a thing in it: the sky fills the frame over a thin, flat, featureless dark ground strip that only places the horizon", overhead: "a canopy: from below, looking up, filling the frame against a plain pale sky", stand: "a stand of trees: from inside, the trees filling the frame on every side" },
  template: "{lead} {what} shown alone, as the only subject of the picture: {show}. Camera at a standing player's eye height (1.7 m), {aim}, {fov} degree horizontal field of view; {frame}. {time}. Nothing else is in the picture: {exclude}, no people, no animals, no text. {style} reference for a 3D game's procedural {attribute}, subject-only framing.",
  lead_photoreal: "Photo of", lead_other: "{style} render of", marker: "subject-only framing", neutral: [],
  head: "ONE BLOCK ALONE IN THE FRAME", short: "the subject-only framing", box: "the block alone in the frame", flag: "this one shows a whole landscape; {name} is judged alone, as the only subject of the picture.",
  author: "Capture the round with the game's own camera framed as the reference, so that the block is the only subject of the picture. Change only the block; never add scenery to fill the frame.",
  review: [
    "ONE BLOCK ALONE: score only the {attribute} ({focus}). Anything else that shows is staging or a framing slip: never scored, never a 'wrong' line, a Blocker or a fix; say once if the capture lets it in.",
    "{compare}",
    "The capture must use the reference's framing ({frame}). A capture framed as a whole landscape with a skyline and scenery, or as a studio object, scores at most 2, however good its {attribute}, because it can't be compared like for like.",
  ],
};
rc = swap(rc, '\n  "isolated": {\n   "label": "Volumetric air effect (FX) on neutral staging",', `\n  "alone": ${one(ALONE)},\n  "isolated": {\n   "neutral": ["sky", "skies"],\n   "label": "Volumetric air effect (FX) on neutral staging",`, "staging.isolated");
// Wording that named things the trees don't list (R10), and R12 for the scene categories.
rc = swap(rc, "hedgerows and a few trees along the field edges, a farm track winding across, more hills fading into the distance", "hedgerows and a few trees along the field edges, more hills fading into the distance", "rolling hills aerial");
rc = swap(rc, "a worn stony soil patch on a steeper bank, meadow grass at the player's feet", "a worn stony soil patch on a steeper bank, short grass at the player's feet", "rolling hills player");
rc = swap(rc, "dropping to a narrow floor with a dry stream bed, and the plateau around it", "dropping to a narrow floor with a dry wash, and the plateau around it", "canyons aerial");
rc = swap(rc, '"terrain": { "subject": "the {name} landform: its shape and scale, its surfaces near to far, and how it sits in the land", "context": "the sky, clouds and any plants or props placed on it" }',
  '"terrain": { "subject": "the {name} landform: its shape and scale, its surfaces near to far, how it sits in the land, and how its building blocks are placed and fit together on it", "context": "the look of each building block itself (the sky and its clouds, the haze, each plant, rock and tree: each is judged in its own column) and anything else in the frame" }', "subjects terrain");
rc = swap(rc, '"water": { "subject": "the {name}: the water\'s surface, colour, transparency, reflections, motion cues and its edge", "context": "the sky and the land, plants and props around it" }',
  '"water": { "subject": "the {name}: the water\'s surface, colour, transparency, reflections, motion cues and its edge, and how its building blocks are placed and fit together round it", "context": "the look of each building block itself (the sky and its clouds, the haze, each plant, rock and tree: each is judged in its own column) and anything else in the frame" }', "subjects water");
{ const back = JSON.parse(rc); // the text edits must give exactly the data above
  for (const [key, st] of Object.entries(STAGED)) if (JSON.stringify(back.assets[key].staged) !== JSON.stringify(st)) throw new Error(key + ": its staged entry did not survive the text edit");
  if (JSON.stringify(back.staging.alone) !== JSON.stringify(ALONE)) throw new Error("staging.alone did not survive the text edit"); }
fs.writeFileSync(RCF, crlf ? rc.replace(/\n/g, "\r\n") : rc);

// ---- library.json: the staging switch, set per asset (never guessed)
for (const key of Object.keys(STAGED)) {
  const feature = ` "feature": "${key}",\n`;
  if (!lib.includes(feature)) throw new Error("library.json: no asset with feature " + key);
  const at = lib.indexOf(feature), next = lib.indexOf('"id":', at + feature.length), body = lib.slice(at, next < 0 ? lib.length : next);
  if (/"staging":/.test(body)) continue;
  lib = lib.slice(0, at) + feature + lib.slice(at + feature.length).replace(/^(\s*)/, (m, sp) => `${sp}"staging": "alone",\n${sp}`);
}
fs.writeFileSync(LIBF, libCrlf ? lib.replace(/\n/g, "\r\n") : lib);
console.log("leaf targets: the `alone` staging, " + Object.keys(STAGED).length + " staged entries and the staging switches are written");
