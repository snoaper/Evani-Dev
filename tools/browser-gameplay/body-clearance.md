# Body clearance

Use `body-clearance.mjs` with its sibling `contacts.mjs` when both shapes have a finite axis or when a shape changes within a step. For a single point or sphere moving against a fixed capsule, `castCapsule` already provides a blocking cast with slide and departure handling.

Pass each shape as `{a, b, radius, endRadius}`. The endpoints are world-space `{x, y, z}` positions in metres. Radii are finite, nonnegative metres. Omitting `endRadius` gives a capsule. Otherwise the radius varies linearly from `radius` at `a` to `endRadius` at `b`. Coincident endpoints give a sphere with the larger radius.

```js
import { bodyClearance, sweepBody } from "./body-clearance.mjs";

const current = bodyClearance(link, barrier);
const first = sweepBody(previousLink, link, previousBarrier, barrier);
```

## Static query

`bodyClearance(body, obstacle)` minimises the distance between two points on the finite axes minus both radii at those points. A changing radius can move the minimum away from the closest pair of axis points. Each call returns a fresh record.

- `clearance` is signed. Positive means clear, zero means touching and negative means penetrating.
- `separation` and `depth` give the nonnegative clear distance and penetration respectively. `overlap` becomes true when depth exceeds `CONTACT_EPS` from `contacts.mjs`.
- `axisT` and `bodyT` are fractions from each first endpoint to its second. `axisPoint` and `bodyAxisPoint` give the corresponding centres. `point` and `bodyPoint` give their facing sphere surfaces.
- `normal` points from obstacle to body. When the centres coincide, `onAxis` is true and the query chooses a deterministic perpendicular or fallback direction. Penetration measures the local gap. Moving a crossing pair by that amount along a fallback normal may still leave an overlap.

## Motion query

`sweepBody(from, to, obstacle, obstacleTo = obstacle)` evaluates both shapes over a common step. The endpoints and all radii interpolate linearly in time. Preserve endpoint identity between samples. Subdivide curved motion when the chord approximation matters.

The result is `null` for a clear sweep. A hit includes the static record at `fraction` in [0, 1] and a `conservative` flag. A distance within `CONTACT_EPS` at the current sample counts as contact, including at the start of a departing step. Use the initial clearance and your movement policy to handle resting pairs.

The query advances to the first possible crossing of a separating plane. Along its normal the four endpoint-pair gaps are linear, and their minimum bounds the gap between any two interpolated points. This allows both the closest pair and the axes to change between samples. When progress stalls or reaches the limit of 48 advances, `conservative: true` reports a safe stopping fraction. For precise events, subdivide and check the remaining interval before treating that result as a confirmed touch.

Run `node --test tools/browser-gameplay/body-clearance.test.mjs` from the repository root.
