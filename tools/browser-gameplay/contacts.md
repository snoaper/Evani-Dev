# Capsule contacts and travel

Import [contacts.mjs](contacts.mjs) to measure clearance or test one movement against a stationary capsule. The module has no dependencies or persistent state. All vectors are objects with finite `x`, `y` and `z` in metres. Each result is a fresh object.

```js
import { capsuleContact, castCapsule } from "./contacts.mjs";

const rail = { a: { x: -1, y: 0, z: 0 }, b: { x: 1, y: 2, z: 0 }, radius: 0.2 };
const start = { x: 0, y: 1, z: 1 };
const motion = { x: 0, y: 0, z: -2 };
const gap = capsuleContact(start, rail, 0.1);   // 0.7 metres clear
const hit = castCapsule(start, motion, rail, 0.1);
const fraction = hit?.fraction ?? 1;          // 0.35 here
```

Pass the displacement for one [simulation step](../../docs/BROWSER_CLOCK.md) as `motion`. The game decides how much motion to apply, whether to slide and how to react. A moving obstacle that translates as a whole can be queried with relative displacement. Recompute the endpoints for each step when a shape opens or turns. A cast assumes fixed endpoints throughout that step.

## Queries

- `pointSegment(point, a, b)` returns the closest `point` on the finite segment and its fraction `t` from 0 to 1.
- `capsuleContact(point, { a, b, radius }, probeRadius = 0)` measures a point or a sphere against that segment with rounded ends. The two radii must be nonnegative. Coincident endpoints describe a sphere.
- `castCapsule(point, motion, capsule, probeRadius = 0)` returns the first blocking contact with `fraction` from 0 to 1 and `distance` travelled in metres. Free travel and motions of at most 1e-9 m return `null`. If already touching or inside, moving farther in blocks immediately. Sliding and moving out are free. At the exact core a cast allows escape.

Both capsule queries return the closest `axisPoint`, its `axisT`, and the outward unit `normal`. The surface `point` belongs to the stationary capsule. `clearance` is the signed distance between surfaces. It is negative inside. `separation` is the nonnegative gap and `depth` the nonnegative penetration. `overlap` requires depth greater than `CONTACT_EPS` (0.0001 m). The `onAxis` flag identifies a degenerate direction. A static query there supplies a deterministic perpendicular, or +X for a sphere. Invalid inputs and numeric overflow in the coordinates or radii raise a range error.

## Open and closed orbits

`sampleCapsuleOrbit(halfGap, radius, distance)` follows a horizontal capsule by signed arc length. The positive radius includes the desired clearance. The result contains `x`, `y` equal to zero, `z`, the clamped `halfGap` and `perimeter` equal to `4 * halfGap + 2 * Math.PI * radius`. The path starts at the front of the left cap, runs towards +X, rounds the right side, returns along the back and rounds the left side. Distance wraps in both directions. A negative opening clamps to zero and gives a circle.

For example, the split tree in Snake chapter 24 exposes the displacement of each half. Its orbit uses that half-gap, the current body radius and a squeeze allowance. The host owns vertical travel and the placement of riders.

```js
import { sampleCapsuleOrbit } from "./contacts.mjs";

function orbit(visibleHalfGap, bodyRadius, squeeze, travelled) {
  const g = Math.max(0, visibleHalfGap);
  const r = 0.95 + bodyRadius + 0.02 + 0.015 * g - 0.004 * squeeze;
  return sampleCapsuleOrbit(g, r, g + 0.15 * r + travelled);
}
```

## Reference checks

[Native segment projection](../../crates/evani-physics/src/collide/closest.rs) supplies the clamped interval and the squared length threshold of 1e-20. [Native casts](../../crates/evani-physics/src/collide/cast.rs) supply the motion fraction, surface normal, contact tolerance and conservative advancement rule. A grazing approach can stop slightly early, including when it comes within tolerance. After 48 advances the cast reports its conservative stopping point. This browser query uses JavaScript doubles and one capsule obstacle. Native triangle indexing, world queries and movement resolution remain separate.

Run `node --test tools/browser-gameplay/contacts.test.mjs` from the engine root. The tests adapt the native wall, box edge, resting and high-speed cases to their local contact features. They also check orbit continuity, two body radii, signed gaps and oblique contacts.
