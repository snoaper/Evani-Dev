//! Import-free wasm bridge. Each selected profile has one numeric entry point
//! per operation. No pointers, heap allocation or actor state cross the ABI.

use std::cell::Cell;

#[allow(dead_code)]
#[path = "../../crates/evani-core/src/motion.rs"]
mod motion;

// The first value returns directly. JS reads the others before making any
// property writes (a setter could call the engine for another actor).
thread_local! {
    static REST: Cell<[f64; 3]> = const { Cell::new([0.0; 3]) };
}

// SAFETY: unmangled names are unique in this standalone cdylib.
#[unsafe(no_mangle)]
pub extern "C" fn second() -> f64 {
    REST.get()[0]
}

#[cfg(any(husky, trail, hedgehog, scurry, lane, hop, crawl))]
#[unsafe(no_mangle)]
pub extern "C" fn third() -> f64 {
    REST.get()[1]
}

#[cfg(any(husky, trail, hedgehog, scurry, lane))]
#[unsafe(no_mangle)]
pub extern "C" fn fourth() -> f64 {
    REST.get()[2]
}

#[cfg(penguin)]
#[unsafe(no_mangle)]
pub extern "C" fn penguin_gait(speed: f64, run: f64) -> u32 {
    match motion::penguin_gait(speed, run) {
        motion::Gait::Idle => 0,
        motion::Gait::Waddle => 1,
        motion::Gait::Run => 2,
    }
}

#[cfg(penguin)]
#[unsafe(no_mangle)]
pub extern "C" fn penguin(
    vx: f64,
    vz: f64,
    x: f64,
    z: f64,
    cx: f64,
    cz: f64,
    run: f64,
    accel: f64,
    air: f64,
    dash: f64,
    gravity: f64,
    dt: f64,
    grounded: bool,
    slip: f64,
    dash_blend: f64,
    nx: f64,
    nz: f64,
) -> f64 {
    let mut velocity = [vx, vz];
    let config = motion::Penguin {
        run,
        accel,
        air,
        dash,
        gravity,
    };
    let floor = motion::Footing {
        wish: [x, z],
        carry: [cx, cz],
        grounded,
        slip,
        dash_blend,
        normal: [nx, nz],
    };
    config.step(&mut velocity, floor, dt);
    REST.set([velocity[1], 0.0, 0.0]);
    velocity[0]
}

#[cfg(any(husky, trail, hedgehog, scurry, lane, hop))]
fn axis(position: f64, velocity: f64) -> motion::Axis {
    motion::Axis { position, velocity }
}

#[cfg(any(husky, trail, hedgehog, scurry, lane))]
fn pair(a: motion::Axis, b: motion::Axis) -> f64 {
    REST.set([b.position, a.velocity, b.velocity]);
    a.position
}

// Specialize one entry point per requested style. An unselected runner
// exports no function and contributes no style branch to a single-profile game.
#[cfg(any(husky, trail, hedgehog))]
macro_rules! runner {
    ($export:ident, $style:ident) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn $export(
            d: f64,
            x: f64,
            v: f64,
            vx: f64,
            stick: f64,
            speed: f64,
            dt: f64,
            steer: f64,
            grip: f64,
            airborne: bool,
            stunned: bool,
            boost: f64,
        ) -> f64 {
            let mut along = axis(d, v);
            let mut side = axis(x, vx);
            let drive = motion::Run {
                speed,
                stick,
                boost,
                airborne,
                stunned,
            };
            motion::Runner {
                style: motion::RunStyle::$style,
                steer,
                grip,
            }
            .step(&mut along, &mut side, drive, dt);
            pair(along, side)
        }
    };
}

#[cfg(husky)]
runner!(husky, Husky);
#[cfg(trail)]
runner!(trail, Trail);
#[cfg(hedgehog)]
runner!(hedgehog, Hedgehog);

#[cfg(scurry)]
#[unsafe(no_mangle)]
pub extern "C" fn scurry(
    x: f64,
    z: f64,
    vx: f64,
    vz: f64,
    sx: f64,
    sy: f64,
    dt: f64,
    speed: f64,
    grip: f64,
) -> f64 {
    let mut x = axis(x, vx);
    let mut z = axis(z, vz);
    motion::Scurry { speed, grip }.step(&mut x, &mut z, [sx, sy], dt);
    pair(x, z)
}

#[cfg(lane)]
#[unsafe(no_mangle)]
pub extern "C" fn lane(
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    sx: f64,
    sy: f64,
    dt: f64,
    width: f64,
    height: f64,
    agility: f64,
    snap: f64,
    steer: bool,
    looping: bool,
    free_y: bool,
) -> f64 {
    let mut x = axis(x, vx);
    let mut y = axis(y, vy);
    let lane = motion::Lane {
        half_width: (!looping).then_some(width),
        half_height: (!free_y).then_some(height),
        agility,
        snap,
    };
    lane.step(&mut x, &mut y, steer.then_some([sx, sy]), dt);
    pair(x, y)
}

#[cfg(hop)]
#[unsafe(no_mangle)]
pub extern "C" fn hop(up: f64, vy: f64, gravity: f64, dt: f64) -> f64 {
    let mut height = axis(up, vy);
    let impact = height.hop(gravity, dt);
    REST.set([height.velocity, impact, 0.0]);
    height.position
}

#[cfg(crawl)]
#[unsafe(no_mangle)]
pub extern "C" fn crawl(
    mut heading: f64,
    mut effort: f64,
    speed: f64,
    turn: f64,
    coil: f64,
    leaping: bool,
    always_move: bool,
    error: f64,
    strength: f64,
    dt: f64,
) -> f64 {
    let profile = motion::Crawl {
        speed,
        turn,
        coil,
        leaping,
        always_move,
    };
    let distance = profile.step(&mut heading, &mut effort, error, strength, dt);
    REST.set([heading, effort, 0.0]);
    distance
}
