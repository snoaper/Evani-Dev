/** Full Evani.Dev commit, with "-dirty" on a local development build. */
export const revision: string;

export interface FixedStep {
  readonly hz: number;
  readonly maxSteps: number;
  readonly stepMs: number;
  readonly stepSeconds: number;
  readonly alpha: number;
  readonly droppedTime: boolean;
  readonly stats: Readonly<{ frames: number; ticks: number; droppedFrames: number; resets: number }>;
  /** Return the number of simulation ticks for this frame delta in milliseconds. */
  advanceBy(deltaMs: number): number;
  /** Return ticks for an absolute rAF timestamp. The first call primes the clock. */
  advanceTo(nowMs: number): number;
  /** Record a rendered frame and return Evani's rolling frames per second. */
  recordFrame(frameMs: number, cpuMs: number): number;
  /** Clear the time source and fraction before changing advance methods. Keep counters and frame samples. */
  reset(): void;
}

export function createFixedStep(options?: { hz?: number; maxSteps?: number }): FixedStep;
