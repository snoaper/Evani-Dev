# Sampling a route

[route.mjs](route.mjs) is an optional browser module. Import it only in games that use route coordinates. It has no dependencies or start-up work. The host owns time, travel speed, checkpoint distances, branch choices and terrain.

## Follow a trail

```js
import { createRoute } from "./route.mjs";

const trail = createRoute({
  length: 684,
  curve: d => ({
    turn: d > 52 && d < 92 ? 0.016 : 0,
    drop: d > 164 && d < 194 ? 0.42 : 0.02,
  }),
});
const rider = trail.center(177.625, 3.25);
const camera = trail.center(177.625 - 4.6, 0.8);
const ahead = trail.center(177.625 + 6);
```

`center(distance, side = 0, choice = 0)` returns a fresh `{ x, y, z, yaw, pitch }`. It can replace the centreline calculation in a host's existing trail factory. A host can add bank elevation to the returned `y`. Read the same route at each rider's or camera's own distance.

- Distances and side offsets are metres. Positive side is right as seen by the traveller. The default starts toward +Z with right along −X. Set `direction: -1` to start toward −Z with right along +X. Y stays up.
- Angles are radians. The forward unit vector is `[sin(yaw) * cos(pitch), -sin(pitch), cos(yaw) * cos(pitch)]`. Yaw stays unwrapped. Positive pitch points downhill. Side offsets stay horizontal.
- At creation, `curve(d)` receives the midpoint of each forward metre, including the run-out. Return `{ turn, drop }`. A positive turn bends right in radians per metre. Drop is downhill grade, so 0.1 descends one metre per ten horizontal metres. Both default to zero. Use a deterministic function. Sampling interpolates the stored positions and angles without calling it again.
- Use `rise` in place of `drop` for a route measured in horizontal metres. Each metre adds `rise` directly to Y and keeps the full metre in the XZ plane. The returned pitch stays downhill-positive, so a positive rise produces negative pitch. A segment supplying both values throws, including when both are zero. Different segments may use different conventions.
- For a backward-facing route use `direction: -1`, `before: 60` and usually `after: 150`. The host converts `yaw - Math.PI` and `-pitch` to its local angles. A shorter run-out may use 60 m.
- A downhill trail uses `before: 48, after: 160`. These are the defaults. For a longer lead-in and run-out use `before: 60, after: 170`. Before zero the route is straight and level. Beyond the padded range samples clamp, including a 1 mm guard at the end of the run-out. Set both values to zero to clamp exactly to the playable interval.
- Supply finite numbers, positive length and whole nonnegative padding. The table uses 40 bytes per metre plus the origin, capped at one million padded metres. A branch on a route with nonzero planar rise needs another 8 bytes per metre to retain slope length. Construction takes linear time and each lookup takes constant time.

## Split and rejoin

```js
const branch = { split: 192, end: 212, span: 13, rise: 2.73 };
const flight = createRoute({ length: 260, branch });
const main = flight.center(202);
const right = flight.center(202, 0, 1);
const left = flight.center(202, 0, -1);
```

The host commits one choice before the split and reuses it for the rider, companions and camera. The choice defaults to zero for the main route. At the midpoint, +1 takes the signed lateral `span` and vertical `rise` in metres. −1 mirrors both. Rise defaults to zero. For a vertical fork, use zero span. Apply `side` relative to the chosen branch's heading. Both branches use the original distance for progress even when a detour is physically longer.

The offset and its first two derivatives vanish at each join. The branch turns and pitches with the offset, including the shorter radius on the inside of a bend. Keep the fork inside the route and its width below the bend radius. Sampling a branch that folds back on itself throws a range error.

For an existing curved flight path, use the standalone profile directly. It leaves the existing joins intact.

```js
import { sampleBranch } from "./route.mjs";

const { offset, change } = sampleBranch(197, branch, 1);
// Add offset to the existing lateral or height profile.
// Add change to its slope before computing the heading and pitch.
```

`sampleBranch(distance, { split, end, span }, choice = 1)` returns a displacement in metres and its derivative per metre. A zero choice returns zero for both.

Run `node --test tools/browser-gameplay/route.test.mjs` from the engine root. The tests cover bends, padding, fork joins, both distance conventions and signed height changes.
