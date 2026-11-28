// The render app's plain reason for an asset it can't draw (examples/proc-field/kits/evani-kit-proc-field commons.rs
// `refused_line` and the stats line's `refused`, since 7d112b21): a module-drawn asset whose engine module this build
// doesn't install. asset-shoot.mjs reads it and stops with that reason (exit 8), so a hand-made undrawable package
// no longer ends with the generic "shows almost nothing of the asset". Pure: tested by field-refused.test.mjs.

export const REFUSED_PREFIX = "evani-field-refused ";
/** Exit status of asset-shoot.mjs (and scene-setup.mjs, which passes it on) when the render app refuses the asset. */
export const REFUSED_EXIT = 8;

/** The reason in an `evani-field-refused {"reason":"..."}` console line (the JSON after the prefix), or null. */
export function reasonOfLine(json) {
  try {
    const r = JSON.parse(String(json || "")).reason;
    return typeof r === "string" && r.trim() ? r.trim().slice(0, 400) : null;
  } catch {
    return null;
  }
}

/** The reason in a stats object (`evani-field-stats {..., "refused": "..."}`), or null. */
export function reasonOfStats(stats) {
  const r = stats && typeof stats === "object" ? stats.refused : null;
  return typeof r === "string" && r.trim() ? r.trim().slice(0, 400) : null;
}

/** The line asset-shoot prints, and the one the server's worker (and the tab's fail-cause) can match. */
export const refusedMessage = (why) => `asset-shoot: refused by the render app: ${why} (no picture taken: the server would draw nothing of this asset either)`;

/** The page hook that keeps the line (console.log is wrapped before the app starts). */
export const REFUSED_HOOK = ";(()=>{const o=console.log;console.log=function(){try{const s=String(arguments[0]);if(s.startsWith('" + REFUSED_PREFIX + "'))window.__fieldRefused=s.slice(" + REFUSED_PREFIX.length + ")}catch(e){}return o.apply(this,arguments)}})()";
