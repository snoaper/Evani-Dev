// build.mjs wraps this factory in either an ES module or a classic script.
function evaniClock(revision, encodedWasm) {
  const bytes = Uint8Array.from(atob(encodedWasm), c => c.charCodeAt(0));
  const module = new WebAssembly.Module(bytes);

  function createFixedStep({ hz = 60, maxSteps = 6 } = {}) {
    for (const [name, value] of [["hz", hz], ["maxSteps", maxSteps]]) {
      if (!Number.isInteger(value) || value < 1 || value > 65535) {
        throw new RangeError(name + " must be an integer from 1 to 65535");
      }
    }
    const wasm = new WebAssembly.Instance(module).exports;
    const stepMs = wasm.init(hz, maxSteps);
    let lastMs = 0, fps = 0;
    let mode = "";
    let frames = 0, ticks = 0, droppedFrames = 0, resets = 0;

    function selectMode(next) {
      if (mode && mode !== next) {
        throw new TypeError("Call reset() before switching between advanceBy and advanceTo");
      }
      mode = next;
    }

    function advance(ms, absolute) {
      const steps = wasm.advance(ms, absolute);
      frames++;
      ticks += steps;
      droppedFrames += wasm.dropped();
      return steps;
    }

    return Object.freeze({
      hz, maxSteps, stepMs, stepSeconds: 1 / hz,
      advanceBy(deltaMs) {
        selectMode("advanceBy");
        return advance(Number.isFinite(deltaMs) ? deltaMs : 0, false);
      },
      advanceTo(nowMs) {
        selectMode("advanceTo");
        // Keep a bad timestamp from moving FixedStep's absolute baseline.
        if (!Number.isFinite(nowMs) || nowMs < lastMs) return advance(0, false);
        lastMs = nowMs;
        return advance(nowMs, true);
      },
      recordFrame(frameMs, cpuMs) {
        // Reject invalid samples before narrowing to f32. Keep extreme values
        // from overflowing the rolling sum or the reciprocal frame time.
        if (Number.isFinite(frameMs) && frameMs >= Number.EPSILON && frameMs <= Number.MAX_SAFE_INTEGER &&
            Number.isFinite(cpuMs) && cpuMs >= 0 && cpuMs <= Number.MAX_SAFE_INTEGER) {
          fps = wasm.record_frame(frameMs, cpuMs);
        }
        return fps;
      },
      reset() {
        wasm.reset();
        mode = "";
        lastMs = 0;
        resets++;
      },
      get alpha() { return wasm.alpha(); },
      get droppedTime() { return Boolean(wasm.dropped()); },
      get stats() { return { frames, ticks, droppedFrames, resets }; },
    });
  }

  return Object.freeze({ createFixedStep, revision });
}
