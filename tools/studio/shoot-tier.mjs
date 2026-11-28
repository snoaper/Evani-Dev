// The tier a picture is asked for, and the tier it was really drawn at.
//
// Found 2026-11-23 (the Evani.commons clean rebuild, BUGS F-49): asset-shoot.mjs --tier high wrote the tier under
// the key `evani:render.tier`. The engine reads its saved tier from `evani:<game>:render.tier` (evani-core save.rs:
// every key of a game is under `evani:<game>:`; quality.rs SAVED_TIER_KEY), so nothing read the script's key, the
// engine ran its warm-up and picked a tier of its own (Medium on the studio PC), and no file said so. A round's
// picture and its triangle count (counted at the High tier) were then of two different tiers.
//
// Two halves, both here so every shot script uses the same ones:
//
//   tierScript(tier)   the source a script injects before the page's own code (CDP
//                      Page.addScriptToEvaluateOnNewDocument). It empties localStorage and answers the engine's
//                      read of ITS key, whatever the game is called (a build does not say its game's name up front),
//                      with the tier asked for. A tier the engine itself saves later (its warm-up's pick, a step
//                      down when graphics memory runs out) is stored as usual and answered from then on.
//   tierRecord(asked, readyState)
//                      what a shot records: { tier, tier_asked }. `tier` is the tier the engine says it drew the
//                      frame at, `readyState().notes.tier` (a dev build's ready report: docs/EVANI_COMMONS.md
//                      "Ready to shoot"; the proof game's kit writes the note each frame). It is null when the build
//                      says none: never the tier asked for, which is exactly the guess this file replaces.
//   tierProblem(record)
//                      the plain sentence when the engine drew another tier than the one asked for, else null.

/** The key the engine keeps a game's tier under: `evani:<game>:render.tier`. */
export const TIER_KEY = /^evani:[^:]+:render\.tier$/;

/** A tier id as the engine's presets name them (assets/tiers/*.json: lite, low, medium, high, ultra; a game may add its own). */
const TIER_ID = /^[a-z0-9][a-z0-9_-]{0,31}$/;

/**
 * The injected source for `tier`. Self-contained, no page globals but `localStorage` and `Storage`; safe to run
 * where neither exists.
 */
export function tierScript(tier) {
  const asked = String(tier);
  if (!TIER_ID.test(asked)) throw new Error(`shoot-tier: "${asked}" is not a tier id (lite, low, medium, high or ultra)`);
  return (
    ";(()=>{try{" +
    "localStorage.clear();" +
    `const T=${JSON.stringify(asked)},R=${TIER_KEY.toString()},P=Storage.prototype,g=P.getItem;` +
    // The engine's own key, read with nothing saved under it: the tier asked for.
    "P.getItem=function(k){const v=g.call(this,k);return v===null&&R.test(String(k))?T:v};" +
    "}catch(e){}})()"
  );
}

/** The tier the engine says it drew at (`readyState().notes.tier`), or null when the build says none. */
export function tierOf(readyState) {
  const t = readyState && readyState.notes && readyState.notes.tier;
  return typeof t === "string" && t ? t : null;
}

/** What a shot records beside its picture. */
export function tierRecord(asked, readyState) {
  return { tier: tierOf(readyState), tier_asked: String(asked) };
}

/** Why a shot's tier is wrong, in plain words; null when it is the one asked for, or when the build says none. */
export function tierProblem(record) {
  if (!record || record.tier === null || record.tier === record.tier_asked) return null;
  return `drawn at the ${record.tier} tier, not the ${record.tier_asked} tier it was asked for`;
}
