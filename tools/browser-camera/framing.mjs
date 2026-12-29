// The wave and ray equations come from the supplied browser games.
// See framing.md for source hashes. All distances are metres and t is in seconds.
const unit = x => Math.max(0, Math.min(1, x));
function smooth(a, b, x) {
  const s = unit((x - a) / (b - a));
  return s * s * (3 - 2 * s);
}

export function surface(x, z, t) {
  return .14 * Math.sin(.21 * x + .15 * z + 1.6 * t)
       + .065 * Math.cos(.4 * x - .22 * z - .95 * t);
}

// Scaled tangent-plane normal at the lens. Preserve the supplied vector identity.
export function lensSlope(x, z, t, out = {}) {
  const a = Math.cos(.21 * x + .15 * z + 1.6 * t);
  const b = Math.sin(.4 * x - .22 * z - .95 * t);
  out.x = (-.0294 * a + .026 * b) * .68;
  out.y = .68;
  out.z = (-.021 * a - .0143 * b) * .68;
  return out;
}

// Water visibility distances. The host owns the camera clipping planes.
export function oceanRange(height, floorY, clearance = 6) {
  const air = smooth(-.28, .28, height);
  const depth = unit((-height - 4) / 22);
  const shelf = unit((-floorY - 10) / 26);
  const waterFar = 45 - 15 * depth - 6 * shelf;
  const near = Math.max(clearance, 6);
  return { air, depth, near, far: Math.max(near + 10, waterFar + (250 - waterFar) * air) };
}

// Approximate the surface once along a unit ray. The original projection caps
// grazing rays and fades out the correction when the lens crosses the surface.
export function intersection(ray, eye, height, t, out = {}) {
  const cosine = Math.max(.013, Math.abs(ray.y));
  const path = Math.max(.29, Math.abs(height)) / cosine;
  const sample = Math.min(340, path);
  const offset = surface(eye.x + ray.x * sample, eye.z + ray.z * sample, t) - (eye.y - height);
  const adjust = offset * smooth(.055, .22, cosine) * smooth(.18, .78, Math.abs(height));
  const delta = adjust / Math.max(.085, cosine) * Math.sign(ray.y);
  const distance = Math.min(340, path + delta);
  out.x = eye.x + ray.x * distance;
  out.z = eye.z + ray.z * distance;
  return out;
}

// Optional vector expression adapter. Pass the host's existing math operations.
// Keep phase available to consumers that differentiate the two wave components.
export function createOpticsMath({ Fn, vec2, dot, sin, cos, abs, min, max, smoothstep }) {
  const phase = Fn(([p, t]) => vec2(
    dot(p, vec2(.21, .15)).add(t.mul(1.6)),
    dot(p, vec2(.4, -.22)).sub(t.mul(.95)),
  ));
  const tide = Fn(([p, t]) => {
    const a = phase(p, t);
    return sin(a.x).mul(.14).add(cos(a.y).mul(.065));
  });
  const intersection = Fn(([ray, eye, height, t]) => {
    const cosine = max(.013, abs(ray.y));
    const path = max(.29, abs(height)).div(cosine);
    const coord = eye.xz.add(ray.xz.mul(min(340, path)));
    const offset = tide(coord, t).sub(eye.y.sub(height));
    const adjust = offset.mul(smoothstep(.055, .22, cosine)).mul(smoothstep(.18, .78, abs(height)));
    const delta = adjust.div(max(.085, cosine)).mul(ray.y.sign());
    return eye.xz.add(ray.xz.mul(min(340, path.add(delta))));
  });
  return { phase, tide, intersection };
}

function point(v) {
  if (!Number.isFinite(v?.x) || !Number.isFinite(v.y) || !Number.isFinite(v.z)) {
    throw new RangeError("Expected finite x, y and z coordinates");
  }
  return v;
}

function normal(x, y, z) {
  const length = Math.hypot(x, y, z);
  if (!Number.isFinite(length) || length === 0) throw new RangeError("Degenerate camera basis");
  return { x: x / length, y: y / length, z: z / length };
}

function cross(a, b) {
  return normal(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x);
}

/**
 * Minimum pullback along an authored sight line to fit any number of spheres.
 * The current eye and target are world positions. Supply the camera's current
 * up direction (including roll), vertical field of view in degrees and W/H.
 */
export function frameSubjects(subjects, {
  eye, target, up = { x: 0, y: 1, z: 0 }, fovYDeg, aspect, near = .01, fill = 1,
}) {
  point(eye);
  point(target);
  point(up);
  if (!(Number.isFinite(fovYDeg) && fovYDeg > 0 && fovYDeg < 180
     && Number.isFinite(aspect) && aspect > 0 && Number.isFinite(near) && near > 0
     && Number.isFinite(fill) && fill > 0 && fill <= 1)) {
    throw new RangeError("Invalid perspective or frame limits");
  }

  const back = normal(eye.x - target.x, eye.y - target.y, eye.z - target.z);
  const right = cross(up, back);
  const vertical = cross(back, right);
  const yScale = 1 / (Math.tan(fovYDeg * Math.PI / 360) * fill);
  const xScale = yScale / aspect;
  // Scale the radii by the oblique plane normals, including the depth term.
  const rx = Math.hypot(1, xScale), ry = Math.hypot(1, yScale);
  let pullback = 0;
  for (const subject of subjects) {
    point(subject);
    const r = subject.radius ?? 0;
    if (!Number.isFinite(r) || r < 0) throw new RangeError("Invalid subject radius");
    const x = subject.x - eye.x, y = subject.y - eye.y, z = subject.z - eye.z;
    const horizontal = x * right.x + y * right.y + z * right.z;
    const height = x * vertical.x + y * vertical.y + z * vertical.z;
    const depth = -(x * back.x + y * back.y + z * back.z);
    const needed = Math.max(near + r, Math.abs(horizontal) * xScale + r * rx,
      Math.abs(height) * yScale + r * ry);
    pullback = Math.max(pullback, needed - depth);
  }
  const position = point({
    x: eye.x + back.x * pullback,
    y: eye.y + back.y * pullback,
    z: eye.z + back.z * pullback,
  });
  return { eye: position, pullback };
}
