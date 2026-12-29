// build.mjs places only the selected sections inside the module factory.
// Read all output before assigning properties to support reentrant setters.

// profile penguin
function stepPenguin(velocity, wish, carry, cfg, dt, grounded, slip = 0, blend = 0, normal) {
  const w = wasm();
  const x = w.penguin(velocity.x, velocity.z, wish.x, wish.z, carry.x, carry.z,
    cfg.run, cfg.accel, cfg.air, cfg.dash, cfg.g, dt, !!grounded, slip, blend, normal?.x ?? 0, normal?.z ?? 0);
  const z = w.second();
  velocity.x = x;
  velocity.z = z;
}
const gaits = ["idle", "waddle", "run"];
function penguinGait(relativeSpeed, run) {
  return gaits[wasm().penguin_gait(relativeSpeed, run)];
}

// profile runner
function run(profile, runner, stickX, speed, dt, cfg, offset, lateral) {
  const w = wasm();
  const d = w[profile](runner.d, runner[offset], runner.v, runner[lateral], stickX, speed, dt,
    cfg.steer, cfg.grip, !!runner.air, runner.dizzy > 0, runner.boost ?? 1);
  const x = w.second(), v = w.third(), vx = w.fourth();
  runner.d = d;
  runner[offset] = x;
  runner.v = v;
  runner[lateral] = vx;
}

// profile husky
function stepHusky(runner, stickX, speed, dt, cfg) {
  run("husky", runner, stickX, speed, dt, cfg, "x", "vx");
}

// profile trail
function stepTrail(runner, stickX, speed, dt, cfg) {
  run("trail", runner, stickX, speed, dt, cfg, "x", "vx");
}

// profile hedgehog
function stepHedgehog(runner, stickX, speed, dt, cfg) {
  run("hedgehog", runner, stickX, speed, dt, cfg, "s", "vs");
}

// profile scurry
function stepScurry(actor, input, dt, speed = 7, grip = 9) {
  const w = wasm();
  const x = w.scurry(actor.x, actor.z, actor.vx, actor.vz, input.x, input.y, dt, speed, grip);
  const z = w.second(), vx = w.third(), vz = w.fourth();
  actor.x = x;
  actor.z = z;
  actor.vx = vx;
  actor.vz = vz;
}

// profile lane
function stepLane(lane, input, dt, steer = true, freeY = false) {
  const w = wasm();
  const x = w.lane(lane.x, lane.y, lane.vx, lane.vy, input?.x ?? 0, input?.y ?? 0, dt,
    lane.hx, lane.hy, lane.agility, lane.snap, !!steer, !!lane.loop, !!freeY);
  const y = w.second(), vx = w.third(), vy = w.fourth();
  lane.x = x;
  lane.y = y;
  lane.vx = vx;
  lane.vy = vy;
}

// profile hop
function stepHop(body, dt, gravity = body.grav ?? 14) {
  const w = wasm();
  const up = w.hop(body.up, body.vy, gravity, dt);
  const vy = w.second(), impact = w.third();
  body.up = up;
  body.vy = vy;
  return impact;
}

// profile crawl
function stepCrawl(crawl, error, strength, dt, always = false) {
  const w = wasm();
  const distance = w.crawl(crawl.a, crawl.go, crawl.speed, crawl.turn, crawl.hoop,
    !!crawl.leap, !!always, error, strength, dt);
  const heading = w.second(), effort = w.third();
  crawl.a = heading;
  crawl.go = effort;
  return distance;
}
