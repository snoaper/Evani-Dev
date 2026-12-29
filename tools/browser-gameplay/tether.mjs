// Optional planar tether geometry. Angles in radians from down toward +X.
// The caller owns time, forces, attachment eligibility and launch assists.
function finite(name, value) {
  if (!Number.isFinite(value)) throw new RangeError(name + " must be finite");
  return value;
}

function checkPoint(name, value) {
  finite(name + ".x", value?.x);
  finite(name + ".y", value?.y);
}

function velocity(name, value) {
  return value === undefined ? 0 : finite(name, value);
}

function checkLengths(low, high) {
  if (finite("minLength", low) < 0 || finite("maxLength", high) <= 0 || high < low)
    throw new RangeError("Expected 0 <= minLength <= maxLength and positive maxLength");
}

function clamp(value, low, high) {
  return Math.max(low, Math.min(high, value));
}

function pointAt(pivot, length, sine, cosine) {
  return {
    x: finite("x", pivot.x + length * sine),
    y: finite("y", pivot.y - length * cosine),
  };
}

/** Position along the tether. Zero length selects the pivot. */
export function tetherPoint(pivot, angle, length) {
  checkPoint("pivot", pivot);
  finite("angle", angle);
  if (finite("length", length) < 0) throw new RangeError("Negative length");
  return pointAt(pivot, length, Math.sin(angle), Math.cos(angle));
}

/** Project onto a bounded segment. Test reach against the closest legal point. */
export function nearestGrip({ pivot, point, angle, minLength = 0, maxLength, reach = 0 } = {}) {
  checkPoint("pivot", pivot);
  checkPoint("point", point);
  checkLengths(minLength, maxLength);
  finite("angle", angle);
  if (finite("reach", reach) < 0) throw new RangeError("Negative reach");
  const s = Math.sin(angle), c = Math.cos(angle);
  const projection = (point.x - pivot.x) * s - (point.y - pivot.y) * c;
  const length = clamp(finite("projection", projection), minLength, maxLength);
  const { x, y } = pointAt(pivot, length, s, c);
  const distance = finite("distance", Math.hypot(point.x - x, point.y - y));
  return { x, y, length, distance, inReach: distance <= reach };
}

/**
 * Construct a taut constraint after the caller accepts a grip. A coincident
 * point has no swing direction. Project relative velocity on the final tangent.
 */
export function grabTether({
  pivot, point, minLength = 0, maxLength, minAngle = -Math.PI, maxAngle = Math.PI,
} = {}) {
  checkPoint("pivot", pivot);
  checkPoint("point", point);
  checkLengths(minLength, maxLength);
  if (finite("minAngle", minAngle) < -Math.PI || finite("maxAngle", maxAngle) > Math.PI ||
      minAngle > maxAngle) throw new RangeError("Expected -PI <= minAngle <= maxAngle <= PI");
  const dx = point.x - pivot.x, down = pivot.y - point.y;
  const vx = velocity("point.vx", point.vx) - velocity("pivot.vx", pivot.vx);
  const vy = velocity("point.vy", point.vy) - velocity("pivot.vy", pivot.vy);
  const radius = finite("radius", Math.hypot(dx, down));
  if (radius === 0) return null;
  const length = clamp(radius, minLength, maxLength);
  const angle = clamp(Math.atan2(dx, down), minAngle, maxAngle);
  const speed = vx * Math.cos(angle) + vy * Math.sin(angle);
  return { angle, length, angularVelocity: finite("angularVelocity", speed / length) };
}

/** Instantaneous world velocity, including translation and optional reeling. */
export function releaseTether({ pivot, angle, length, angularVelocity, lengthRate = 0 } = {}) {
  checkPoint("pivot", pivot);
  if (finite("length", length) <= 0) throw new RangeError("Release requires positive length");
  finite("angle", angle);
  finite("lengthRate", lengthRate);
  const speed = finite("speed", length * finite("angularVelocity", angularVelocity));
  const s = Math.sin(angle), c = Math.cos(angle);
  const vx = velocity("pivot.vx", pivot.vx) + speed * c + lengthRate * s;
  const vy = velocity("pivot.vy", pivot.vy) + speed * s - lengthRate * c;
  return { ...pointAt(pivot, length, s, c), vx: finite("vx", vx), vy: finite("vy", vy) };
}
