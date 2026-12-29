# Browser camera framing and surface projection

Import the functions you need from [framing.mjs](framing.mjs). This opt-in module has no dependencies or global state. It accepts metres, seconds, a Y-up world and caller-supplied simulation time.

## Keep two or more subjects on screen

```js
import { frameSubjects } from "./framing.mjs";

const shot = frameSubjects([
  { x: -3, y: 1, z: 1, radius: .7 },
  { x:  4, y: 2, z: 0, radius: .9 },
], {
  eye: { x: 0, y: 2, z: 8 },
  target: { x: 0, y: 1, z: 0 },
  fovYDeg: 55,
  aspect: width / height,
  near: .1,
  fill: .9,
});
```

Use `shot.eye` with the original target. The function finds the smallest nonnegative `pullback` along the sight line that fits the whole of each sphere. A subject without a radius is a point. The original position is preserved for an empty list or a shot that already fits. Recompute from the authored eye each tick so the camera can move forward again.

Supply a symmetric perspective lens with a vertical field of view in degrees between 0 and 180, positive aspect and a positive near distance (default 0.01). A fill of 0.9 reserves 5% along each edge. The default is 1. For a rolled camera, pass its actual `up` direction. The default is world +Y. Coincident eye and target, a parallel up vector, invalid bounds or an invalid lens raise a RangeError. The host controls the far plane, occlusion, smoothing and cuts.

Evani’s Rust [Camera::framing](../evani-geocheck/src/image.rs) aims at the centre of one bounding box for diagnostics. This browser function keeps the author’s aim and accounts for horizontal and vertical angles, individual depths, radii and the near plane.

## Project a ray onto moving water

| Call | Result |
| --- | --- |
| `surface(x, z, t)` | Signed height of the two long waves above the mean plane. |
| `lensSlope(x, z, t, out?)` | Tangent-plane normal scaled to the 0.68 m crossing span. Returns the supplied writable XYZ vector or a new object. |
| `intersection(ray, eye, height, t, out?)` | XZ location of the original one-step projection. Pass a unit XYZ ray towards the surface and the signed lens height above the local wave. The 340 m cap and both correction fades are retained. The optional writable XZ object is returned. |
| `oceanRange(height, floorY, clearance = 6)` | Returns `air`, `depth`, `near` and `far` for visibility at the waterline. Set camera clip planes separately. |
| `createOpticsMath(ops)` | Builds the original vector expressions `phase(p, t)`, `tide(p, t)` and `intersection(ray, eye, height, t)` with the host’s math operations. Here `p` and the intersection result are two-component vectors ordered X, Z. |

For an existing vector expression graph pass its own `Fn`, `vec2`, `dot`, `sin`, `cos`, `abs`, `min`, `max` and `smoothstep` functions in `ops`. Expressions use the same arithmetic methods and swizzles as the source. The scalar functions work independently. Keep appearance, lighting, materials and rendering in the host.

## Provenance and checks

The vector adapter preserves the phase, tide and ray equations used by the CPU helpers. A host can check agreement on the same coordinates before replacing a calculation. The module has no scene geometry or shader dependency.

Run `node --test tools/browser-camera/framing.test.mjs` at the repository root. The tests cover both wave derivatives, the crossing and horizon limits, agreement between scalar and vector calculations, rolled views, portrait aspect ratios, sphere tangency, near depth and invalid inputs.
