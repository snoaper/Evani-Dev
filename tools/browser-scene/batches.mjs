// Optional instance scheduling. The host owns all render resources.
function elements(matrix) {
  const values = matrix?.elements ?? matrix;
  if (values?.length !== 16) throw new TypeError("Expected a 4 by 4 matrix");
  for (let i = 0; i < 16; i++) {
    if (!Number.isFinite(values[i])) throw new RangeError("Matrix entries must be finite");
  }
  return values;
}

// Column-major placement * offset. Round only the final values for upload.
function compose(placement, offset, out) {
  for (let c = 0; c < 16; c += 4) {
    const x = offset[c], y = offset[c + 1], z = offset[c + 2], w = offset[c + 3];
    for (let r = 0; r < 4; r++) {
      const value = Math.fround(placement[r] * x + placement[r + 4] * y +
        placement[r + 8] * z + placement[r + 12] * w);
      if (!Number.isFinite(value)) throw new RangeError("Instance matrix exceeds float32 range");
      out[c + r] = value;
    }
  }
}

/**
 * Keep one ordered matrix stream per primitive. Each part has a static
 * offset. All other fields are opaque to the scheduler. See batches.md.
 */
export function createInstanceBatches({ capacity, parts } = {}) {
  if (!Number.isSafeInteger(capacity) || capacity < 0 || capacity * 16 > 0xffffffff) {
    throw new RangeError("Expected a nonnegative instance capacity within array limits");
  }
  if (!Array.isArray(parts) || !parts.length) throw new TypeError("Expected at least one part");
  let work = Array.from(parts, part => ({
    offset: new Float64Array(elements(part?.offset)),
    next: new Float32Array(16),
  }));
  let batches = Object.freeze(parts.map(part => Object.freeze({
    part, matrices: new Float32Array(capacity * 16),
  })));
  let written = new Uint8Array(capacity), prefix = 0;

  function place(index, transform) {
    if (!work) throw new Error("Instance batches disposed");
    if (!Number.isSafeInteger(index) || index < 0 || index >= capacity) {
      throw new RangeError("Instance index outside capacity");
    }
    const placement = elements(transform);
    // Stage the whole placement so an overflow on a later primitive leaves
    // every stream at its previous value. Reuse the scratch matrices.
    for (let i = 0; i < work.length; i++) {
      compose(placement, work[i].offset, work[i].next);
    }
    for (let i = 0; i < work.length; i++) {
      batches[i].matrices.set(work[i].next, index * 16);
    }
    written[index] = 1;
    while (prefix < capacity && written[prefix]) prefix++;
  }

  function finish(count) {
    if (!work) throw new Error("Instance batches disposed");
    if (!Number.isSafeInteger(count) || count < 0 || count > capacity) {
      throw new RangeError("Instance count outside capacity");
    }
    if (count > prefix) throw new RangeError("Missing placement at index " + prefix);
    return { batches, count, visible: count > 0, elementCount: count * 16 };
  }

  function dispose() {
    work = batches = written = null;
  }

  return Object.freeze({ capacity, place, finish, dispose });
}
