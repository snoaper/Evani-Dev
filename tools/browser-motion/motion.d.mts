/** Full Evani.Dev commit. A local development build may have a "-dirty" suffix. */
export const revision: string;

// profile penguin
type XZ = { x: number; z: number };
export interface PenguinConfig {
  run: number;
  accel: number;
  air: number;
  dash: number;
  g: number;
}
/** Update x,z velocity only. Supply a unit-disc wish and carrier velocity in m/s. */
export function stepPenguin(velocity: XZ, wish: XZ, carry: XZ, cfg: PenguinConfig,
  dt: number, grounded: boolean, slip?: number, blend?: number, normal?: XZ | null): void;
export function penguinGait(relativeSpeed: number, run: number): "idle" | "waddle" | "run";

// profile runner
interface Run {
  d: number; v: number;
  air?: boolean; dizzy?: number; boost?: number;
}
interface Steering { steer: number; grip: number }

// profile husky
export interface HuskyRunner extends Run { x: number; vx: number }
/** Integrate distance, lateral offset and both velocities. Pass speed before boost or stun. */
export function stepHusky(runner: HuskyRunner, stickX: number, speed: number, dt: number, cfg: Steering): void;

// profile trail
export interface TrailRunner extends Run { x: number; vx: number }
/** Fox or elephant. Pass speed before boost or stun. A zero boost brakes to a stop. */
export function stepTrail(runner: TrailRunner, stickX: number, speed: number, dt: number, cfg: Steering): void;

// profile hedgehog
export interface HedgehogRunner extends Run { s: number; vs: number }
/** Integrate distance and strip offset. Pass speed before boost or stun. */
export function stepHedgehog(runner: HedgehogRunner, stickX: number, speed: number, dt: number, cfg: Steering): void;

// profile scurry
/** Ground movement in X/Z, with up on the stick pointing along negative Z. */
export function stepScurry(actor: {x: number; z: number; vx: number; vz: number},
  input: {x: number; y: number}, dt: number, speed?: number, grip?: number): void;

// profile lane
export interface MotionLane {
  x: number; y: number; vx: number; vy: number;
  hx: number; hy: number; agility: number; snap: number; loop?: number | boolean;
}
/** Update the two offsets. Coast with steer=false. Use freeY for a ballistic vertical axis. */
export function stepLane(lane: MotionLane, input: {x: number; y?: number} | null,
  dt: number, steer?: boolean, freeY?: boolean): void;

// profile hop
/** Integrate a free hop. Return the downward speed on the landing tick, otherwise 0. */
export function stepHop(body: {up: number; vy: number; grav?: number}, dt: number, gravity?: number): number;

// profile crawl
export interface Crawler {
  a: number; go: number; speed: number; turn: number; hoop: number; leap: number | boolean;
}
/** Supply shortest signed heading error in radians. Updates a and go, returns metres along the path. */
export function stepCrawl(crawl: Crawler, error: number, strength: number, dt: number, always?: boolean): number;
