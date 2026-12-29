// One deterministic pass over a small group of discs on the XZ plane.
// Position and radius accessors let the host reuse its own actor objects.
const identity = actor => actor;
const memberRadius = actor => actor.radius;
const half = () => 0.5;

function extent(value) {
  if (!Number.isFinite(value) || value < 0) {
    throw new RangeError("radius must be finite and nonnegative");
  }
  return value;
}

/** Resolve overlaps in array order. Return the number of corrections made. */
export function separateGroupXZ(members, {
  position = identity, radius = memberRadius, share = half, onContact,
} = {}) {
  if (!Array.isArray(members)) throw new TypeError("members must be an array");
  if (typeof position !== "function" || typeof radius !== "function" ||
      typeof share !== "function" || onContact !== undefined && typeof onContact !== "function") {
    throw new TypeError("group callbacks must be functions");
  }

  let count = 0;
  for (let i = 0; i < members.length; i++) {
    for (let j = i + 1; j < members.length; j++) {
      const a = members[i], b = members[j];
      const weight = share(a, b, i, j);
      if (weight === null) continue;
      if (!Number.isFinite(weight) || weight < 0 || weight > 1) {
        throw new RangeError("share must return null or a number in [0, 1]");
      }
      const p = position(a), q = position(b);
      if (p === q) throw new TypeError("members need distinct positions");
      if (!Number.isFinite(p?.x) || !Number.isFinite(p?.z) ||
          !Number.isFinite(q?.x) || !Number.isFinite(q?.z)) {
        throw new RangeError("positions must have finite x and z");
      }
      const dx = q.x - p.x, dz = q.z - p.z;
      const distance = Math.hypot(dx, dz);
      const depth = extent(radius(a)) + extent(radius(b)) - distance;
      if (depth <= 0) continue;
      if (!Number.isFinite(depth)) throw new RangeError("overlap out of range");

      // Equal centres have no direction. Split in stable index order along X.
      const nx = distance ? dx / distance : 1, nz = distance ? dz / distance : 0;
      if (weight > 0) {
        p.x -= nx * depth * weight;
        p.z -= nz * depth * weight;
      }
      if (weight < 1) {
        q.x += nx * depth * (1 - weight);
        q.z += nz * depth * (1 - weight);
      }
      count++;
      onContact?.(a, b, nx, nz, depth);
    }
  }
  return count;
}
