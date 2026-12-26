// Bound queued work in logical frames, regardless of how many GPU passes
// a renderer needs for one frame. A fence is issued after the final submit.
export const maxInFlight = 3;

export function webGpuFence(device) {
  return () => {
    // An error may arrive before this fence reaches the head of the queue.
    const done = device.queue.onSubmittedWorkDone();
    done.catch(() => {});
    return () => done;
  };
}

// Issue each fence immediately. Poll only the oldest when needed. One
// waiter at a time owns the MessageChannel, never three competing pollers.
export function webGlFence(gl) {
  const channel = new MessageChannel();
  return () => {
    const fence = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
    if (!fence) throw new Error('Failed to create a WebGL fence');
    gl.flush();
    const deadline = performance.now() + 30000;
    return async () => {
      try {
        for (;;) {
          // An older fence can already be signaled after intervening rAFs.
          const status = gl.clientWaitSync(fence, 0, 0);
          if (status === gl.ALREADY_SIGNALED || status === gl.CONDITION_SATISFIED) return;
          if (status !== gl.TIMEOUT_EXPIRED) throw new Error('WebGL fence failed');
          if (performance.now() > deadline) throw new Error('Timed out waiting for WebGL completion');
          // WebGL cannot signal a new fence until we yield to another task.
          await new Promise(resolve => {
            channel.port1.onmessage = resolve;
            channel.port2.postMessage(null);
          });
        }
      } finally {
        channel.port1.onmessage = null;
        gl.deleteSync(fence);
      }
    };
  };
}

// At most two older frames are outstanding when we begin a new draw.
// Wait before scheduling the next rAF so its timestamp remains the actual
// callback timestamp. Don't introduce a catch-up burst after backpressure.
export function frameQueue(fence) {
  const pending = [];
  return {
    submitted() {
      pending.push(fence());
      if (pending.length === maxInFlight) return pending.shift()();
    },
    async finish() {
      while (pending.length) await pending.shift()();
    },
  };
}

export async function measurePacing({ warmup, frames, seconds = 0 }, draw, fence, raf, now) {
  const queue = frameQueue(fence);
  // Keep the first timed pose at tick zero without a camera cut from the
  // last warm-up pose. All animation functions use absolute ticks.
  for (let frame = -warmup; frame < 0; ++frame) {
    await raf();
    draw(frame);
    await queue.submitted();
  }
  await queue.finish();
  const cpuMs = [], rafMs = [], rafTimestampMs = [];
  let previousStamp = await raf();
  const startTime = now();
  let previous = startTime;
  for (let frame = 0; frame < frames || previous - startTime < seconds * 1000; ++frame) {
    const start = now();
    draw(frame);
    cpuMs.push(now() - start);
    await queue.submitted();
    const stamp = await raf();
    const arrived = now();
    rafMs.push(arrived - previous);
    rafTimestampMs.push(stamp - previousStamp);
    previous = arrived;
    previousStamp = stamp;
  }
  await queue.finish();
  const rafDrainTailMs = now() - previous;
  const elapsed = previous - startTime;
  return {
    cpuMs, rafMs, rafTimestampMs, rafDrainTailMs,
    rafFps: 1000 * rafMs.length / elapsed,
    rafCompletedFps: 1000 * rafMs.length / (elapsed + rafDrainTailMs),
  };
}

// Fixed throughput batches and off-clock probes need no presentation.
// A single completion wait per small group limits memory and wait overhead.
export async function renderGroups(count, draw, drain) {
  for (let first = 0; first < count; first += maxInFlight) {
    const end = Math.min(first + maxInFlight, count);
    for (let frame = first; frame < end; ++frame) draw(frame);
    await drain();
  }
}
