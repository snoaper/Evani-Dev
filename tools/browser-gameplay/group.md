# Group separation on the XZ plane

Call `separateGroupXZ(members, options)` after moving a small group on a fixed simulation tick. Each member has a mutable position with finite `x` and `z` coordinates and a finite nonnegative `radius`, all in the same units. The return value counts resolved overlaps.

```js
import { separateGroupXZ } from "./group.mjs";

const members = [
  { point: { x: 0, z: 0 }, size: 1 },
  { point: { x: 1, z: 0 }, size: 1, fixed: true },
];
const count = separateGroupXZ(members, {
  position: m => m.point,
  radius: m => m.size,
  share(a, b) {
    if (a.fixed && b.fixed) return null;
    return a.fixed ? 0 : b.fixed ? 1 : 0.5;
  },
});
// count is 1. The first member moves to x = -1. The fixed member stays at x = 1.
```

The function visits each pair once in array order, with the lower index first. Keep the array order stable across ticks. Each correction affects the next pair immediately. Dense groups may need more than one pass. The host chooses the number of passes. Each pass takes quadratic time and constant extra space.

- `position(member)` defaults to the member itself. Use a distinct, live position per member.
- `radius(member)` defaults to `member.radius`.
- `share(a, b, i, j)` runs before geometry access. Return `null` to exclude a pair, for example by height or membership. Return a number in [0, 1] for the fraction of the correction applied to A. B takes the remainder. The default splits the correction equally. A zero share leaves that position untouched.
- `onContact(a, b, nx, nz, depth)` runs immediately after each correction. The unit normal points from A to B before correction. It points along positive X for coincident centres. Depth is the original penetration. Exact tangency produces no contact.

The host controls speed, impulses, steering and bounds. Callbacks must preserve array order and position references. Repeated passes can report the same pair several times, so apply any once-per-tick response in the host.

Run `node --test tools/browser-gameplay/group.test.mjs` from the repository root.
