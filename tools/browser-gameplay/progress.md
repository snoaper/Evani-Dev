# Checkpoints and personal bests

Import only the functions you need from [progress.mjs](progress.mjs). A bank belongs to one run. A save belongs to the player. Restoring the run never writes the save. The module has no dependencies and does no I/O.

## Count a pickup once

Give every pickup or scored action a stable ID. Include the group or round when a number can recur. Use the same ID after a retry, even if a sprite or actor was rebuilt.

```js
import { createPickupBank } from "./progress.mjs";

const bank = createPickupBank();
bank.checkpoint("start", { distance: 0, lane: 1 });

function touch(item) {
  if (!bank.collect(item.id)) return;
  item.hide();
  playPickup();
  showCount(bank.size);
}

function passMarker(marker, rider) {
  if (!rider.active || rider.falling) return;
  const data = { distance: rider.distance, lane: rider.lane };
  if (bank.checkpoint(marker.id, data)) refillHearts();
}

function retry(items) {
  clearPendingEvents();
  const data = bank.restore();
  if (data === undefined) return;
  restartAt(data);
  for (const item of items) item.setCollected(bank.has(item.id));
  showCount(bank.size);
}
```

- `collect(id)` returns true only when it adds a pickup. Gate sounds, rewards and on-screen counts on that result. `has(id)`, `size` and iteration expose the credited IDs. The host checks that the action happened and the ID belongs to this run.
- `checkpoint(id, scene)` remembers the current IDs and a structured clone of the scene data. The first visit to each marker returns true. Repeated visits, including a late event from an earlier marker, return false. Give successive laps distinct IDs. Keep eligibility rules such as player input, cooldowns and fall state in the host.
- `restore()` returns fresh scene data or `undefined` before the first checkpoint. It reinstates exactly the committed IDs. Missed items behind a marker stay missed. Items earned after the marker can be collected again if the fall rolled them back. A count stored in scene data grants no credit.
- `keep(id)` commits one already collected reward between checkpoints. It returns false for unknown or committed IDs and before the first checkpoint. Other temporary pickups still roll back. Keep any associated world changes in the host.
- IDs are nonblank strings or nonnegative safe integers. Keep the type stable because `1` and `"1"` are different IDs. Invalid IDs return false. Use plain scene data suitable for `structuredClone`. A clone failure throws and leaves the previous checkpoint intact. Start a new bank for a new run.

## Save without losing a previous record

Pass parsed JSON objects from one save version. The host owns schema checks, migrations, chapter bounds and the storage key. Read the latest object before writing and pass only changed fields. A settings change can be as small as `{ voice: false }`.

```js
import { readBest, mergeSave } from "./progress.mjs";

const previous = {
  version: 1, unlocked: 25, settings: { style: "dawn", voice: true },
  best: { 25: { drops: 121, total: 121, time: 88, falls: 3 } },
};
const update = {
  settings: { voice: false },
  best: { 25: { drops: 105, total: 105, time: 84, falls: 1 } },
};
const save = mergeSave(previous, update, { field: "drops" });
const record = readBest(save.best[25], "drops");
// 121 of 121, 84 seconds, one fall. The "dawn" style is still present.
```

`readBest(record, field = "score")` returns a copy or `null`. A count must be a nonnegative safe integer. There is no two-digit limit or numeric string conversion. Supply `total` only if it is known for that run. The count cannot exceed its own total. Omit legacy sentinel totals during migration. Missing or damaged optional metrics stay absent. Times are finite and nonnegative, and falls are nonnegative safe integers. A host that requires a timed finish should also check `record?.time !== undefined`.

`mergeBest(previous, attempt, field = "score")` picks the higher count and its own total, the shortest valid time and the fewest valid falls. On a tie it keeps the older total when known. Invalid attempts cannot improve another metric. With no valid record it returns `null`. Game-specific medals or completion rules belong in the host. Compute any permanent award maximum there before sending a patch.

`mergeSave(stored, patch, { field, unlockField })` applies that rule to each patched entry in `best`. The highest valid `unlocked` value survives. Use `unlockField: "open"` for another key or `unlockField: null` to disable this rule. No chapter opens implicitly. Use `mergeSave({}, parsed, options)` to validate an imported table. Other object fields merge recursively, including unfamiliar settings and styles. Arrays replace whole lists. Inputs remain unchanged. The keys `__proto__`, `prototype` and `constructor` are ignored throughout saved data and forbidden as configured field names.

Run `node --test tools/browser-gameplay/progress.test.mjs` from the engine root.
