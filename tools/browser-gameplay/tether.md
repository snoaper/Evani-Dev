# Planar tethers

Use this optional module when a moving point can catch a straight segment,
swing about a pivot and leave with its tangential velocity. It is a set of
pure functions. The host still chooses when to attach, how to drive the swing
and when to release. No renderer, clock, input device or persistent state is
required.

Use a common plane with positive Y up and positive X right. Angles are
radians measured from straight down toward positive X. Angular velocity is
signed radians per second. Coordinates and lengths use the same distance
unit. Point and pivot velocities are in distance units per second.

## Catch and release

```js
import { nearestGrip, grabTether, tetherPoint, releaseTether } from "./tether.mjs";

const pivot = { x: 2, y: 8, vx: 1, vy: 0 };
const point = { x: 2.4, y: 4, vx: 6, vy: -1 };
const line = { pivot, point, minLength: 1, maxLength: 5 };
const candidate = nearestGrip({ ...line, angle: 0, reach: 0.5 });
const held = candidate.inReach ? grabTether(line) : null;
if (held) {
  const position = tetherPoint(pivot, held.angle, held.length);
  const launch = releaseTether({ ...held, pivot });
  // The host can now use launch.vx and launch.vy for free flight.
}
```

The example releases immediately. During a longer swing, keep the returned
length and update the angle and angular velocity using the host simulation.
Supply the current pivot on every sample. Use the same release calculation
for aim prediction and the actual launch. Apply any intended boost afterwards.

| Function | Result |
| --- | --- |
| `tetherPoint(pivot, angle, length)` | World position `{x, y}` at the supplied length. Zero selects the pivot. |
| `nearestGrip({pivot, point, angle, minLength, maxLength, reach})` | Closest legal point on the current segment, its length from the pivot, the distance to the point and an inclusive `inReach` flag. |
| `grabTether({pivot, point, minLength, maxLength, minAngle, maxAngle})` | New `{angle, length, angularVelocity}` from a successful catch. Returns `null` at the pivot where direction is undefined. |
| `releaseTether({pivot, angle, length, angularVelocity, lengthRate})` | World position and velocity `{x, y, vx, vy}` at release. |

Nearest grip measures distance to the existing line, including its endpoints.
A grab lets the line rotate to the new point and clamps its angle and length.
The two operations are separate so a host can test several candidates before
choosing one. Supply the same positive minimum and maximum length for a fixed
handle. The reach test uses the sampled positions, so a host with fast motion
should also check crossings between ticks.

At catch the relative velocity is projected onto the constrained tangent.
At release the tangent is multiplied by angular velocity times length. A
positive length rate extends the line away from the pivot. The result
includes pivot velocity exactly once. For an intentionally stationary frame
omit the velocity fields.

## Bounds

- Points and pivots require finite `x` and `y`. Optional `vx` and `vy` default to zero.
- `maxLength` must be positive. `minLength` defaults to zero and must be between zero and the maximum. Reach defaults to zero and cannot be negative.
- Catch angle limits default to the ordered interval from −π to π and must stay within it. Sampling and release support unwrapped angles.
- Release requires positive length and explicit angular velocity. The optional `lengthRate` defaults to zero.
- Invalid numeric parameters and nonfinite results throw `RangeError`. Inputs are left untouched.

Run `node --test tether.test.mjs` in this directory for numerical checks,
including moving pivots, moving endpoints and a finite difference comparison.
