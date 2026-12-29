//! Fixed-tick locomotion, enabled with the `motion` feature. See docs/MOTION.md.
//!
//! Positions are metres, velocities metres per second, angles radians, and
//! `dt` seconds from the simulation clock. The caller keeps all state and
//! handles controls, collisions, terrain and animation. No systems are
//! registered. A game can use just one operation, even on many actors.
//!
//! Use f64 here to preserve existing browser paths and narrow contact tests.
//! Only finite simulation data is supported. Invalid or paused ticks do nothing.

fn tick(dt: f64) -> bool {
    dt > 0.0 && dt.is_finite()
}

// exp(-x) for response * dt >= 0. The [5/5] Padé quotient on [0, 1/8]
// followed by squaring uses only IEEE arithmetic on both native and wasm.
// Platform exp implementations can round differently over long replays.
fn retention(mut x: f64) -> f64 {
    if x <= 0.0 {
        return 1.0;
    }
    if x >= 746.0 {
        return 0.0;
    }
    let mut squares = 0;
    while x > 0.125 {
        x *= 0.5;
        squares += 1;
    }
    let u = x * x;
    let even = 30_240.0 + u * (3_360.0 + 30.0 * u);
    let odd = x * (15_120.0 + u * (420.0 + u));
    let mut r = (even - odd) / (even + odd);
    for _ in 0..squares {
        r *= r;
    }
    r
}

fn approach(value: f64, target: f64, keep: f64) -> f64 {
    target + (value - target) * keep
}

/// One scalar degree of freedom. Used for trail distance, lane offsets and hops.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Axis {
    pub position: f64,
    pub velocity: f64,
}

impl Axis {
    fn move_by(&mut self, dt: f64) {
        self.position += self.velocity * dt;
    }

    fn steer(&mut self, target: f64, keep: f64, dt: f64) {
        self.velocity = approach(self.velocity, target, keep);
        self.move_by(dt);
    }

    fn stop_at(&mut self, half_extent: f64) {
        if self.position.abs() > half_extent {
            self.position = half_extent.copysign(self.position);
            self.velocity = 0.0;
        }
    }

    /// A free hop above the local ground. Set velocity once on takeoff.
    /// Returns the downward impact speed on the landing tick only.
    pub fn hop(&mut self, gravity: f64, dt: f64) -> f64 {
        if !tick(dt) || (self.position <= 0.0 && self.velocity == 0.0) {
            return 0.0;
        }
        self.velocity -= gravity * dt;
        self.move_by(dt);
        if self.position <= 0.0 {
            let impact = (-self.velocity).max(0.0);
            *self = Self::default();
            impact
        } else {
            0.0
        }
    }
}

/// Maximum pace, acceleration on ground and in air, belly-dash multiplier
/// (zero disables it), and gravity for downhill drift.
#[derive(Clone, Copy, Debug)]
pub struct Penguin {
    pub run: f64,
    pub accel: f64,
    pub air: f64,
    pub dash: f64,
    pub gravity: f64,
}

/// Horizontal pairs are [x, z]. Supply a unit-disc command, the carrier's
/// current velocity, and the horizontal components of the surface normal.
/// The game owns carrier decay, jump eligibility and dash energy.
#[derive(Clone, Copy, Debug, Default)]
pub struct Footing {
    pub wish: [f64; 2],
    pub carry: [f64; 2],
    pub grounded: bool,
    pub slip: f64,
    pub dash_blend: f64,
    pub normal: [f64; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gait {
    Idle,
    Waddle,
    Run,
}

/// Classify ordinary travel by speed relative to the carrier. A game can
/// override this while airborne, hurt or belly sliding.
pub fn penguin_gait(relative_speed: f64, run: f64) -> Gait {
    if relative_speed > run * 0.5 {
        Gait::Run
    } else if relative_speed > 0.3 {
        Gait::Waddle
    } else {
        Gait::Idle
    }
}

impl Penguin {
    /// Update horizontal velocity before jumping and collision checks.
    /// Limit the change as a vector, so diagonal starts get no extra thrust.
    pub fn step(&self, velocity: &mut [f64; 2], floor: Footing, dt: f64) {
        if !tick(dt) {
            return;
        }
        let [x, z] = floor.wish;
        let neutral = x * x + z * z < 0.01;
        let slip = if floor.grounded {
            floor.slip.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let accel = if floor.grounded {
            self.accel * (1.0 - 0.82 * slip) * if neutral { 0.75 } else { 1.0 }
        } else {
            self.air * if neutral { 0.35 } else { 1.0 }
        };
        let extra = if self.dash == 0.0 {
            0.0
        } else {
            self.dash - 1.0
        };
        let pace = self.run * (1.0 + extra * floor.dash_blend);
        let dx = x * pace + floor.carry[0] - velocity[0];
        let dz = z * pace + floor.carry[1] - velocity[1];
        let distance = (dx * dx + dz * dz).sqrt();
        let budget = accel.max(0.0) * dt;
        let fraction = if distance > budget {
            budget / distance
        } else {
            1.0
        };
        velocity[0] += dx * fraction;
        velocity[1] += dz * fraction;
        if slip > 0.05 {
            for (v, normal) in velocity.iter_mut().zip(floor.normal) {
                *v += normal * self.gravity * slip * 0.9 * dt;
            }
        }
    }
}

/// How a trail runner slows and regains speed after an obstacle.
#[derive(Clone, Copy, Debug)]
pub enum RunStyle {
    /// A zero boost means no active boost. Other styles allow a full stop.
    Husky,
    /// Shared by the fox and elephant.
    Trail,
    /// Slower through a bump, quicker to recover.
    Hedgehog,
}

/// Lateral speed at full deflection and grip response in inverse seconds.
#[derive(Clone, Copy, Debug)]
pub struct Runner {
    pub style: RunStyle,
    pub steer: f64,
    pub grip: f64,
}

/// Current trail command. Base speed may change with the route.
/// Supply a boost of one for ordinary travel.
#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub speed: f64,
    pub stick: f64,
    pub boost: f64,
    pub airborne: bool,
    pub stunned: bool,
}

impl Runner {
    /// Run along a trail. Apply external impulses first and resolve banks,
    /// obstacles and landings with the new distance afterwards.
    pub fn step(&self, forward: &mut Axis, side: &mut Axis, drive: Run, dt: f64) {
        if !tick(dt) {
            return;
        }
        let (slow, recovery, boost) = match self.style {
            RunStyle::Husky => (
                0.45,
                2.2,
                if drive.boost == 0.0 { 1.0 } else { drive.boost },
            ),
            RunStyle::Trail => (0.40, 2.2, drive.boost),
            RunStyle::Hedgehog => (0.35, 2.4, drive.boost),
        };
        let target = drive.speed * if drive.stunned { slow } else { 1.0 } * boost;
        let response = if drive.stunned { 7.0 } else { recovery };
        let grip = self.grip * if drive.airborne { 0.6 } else { 1.0 };
        forward.steer(target, retention(response * dt), dt);
        side.steer(drive.stick * self.steer, retention(grip * dt), dt);
    }
}

/// Free ground travel, with up on the stick pointing along negative Z.
/// The game keeps its own facing rule, terrain and obstacle response.
#[derive(Clone, Copy, Debug)]
pub struct Scurry {
    pub speed: f64,
    pub grip: f64,
}

impl Scurry {
    /// Limit diagonal input to full speed while preserving partial deflection.
    pub fn step(&self, x: &mut Axis, z: &mut Axis, stick: [f64; 2], dt: f64) {
        if !tick(dt) {
            return;
        }
        let [sx, sy] = stick;
        let norm = (sx * sx + sy * sy).sqrt().max(1.0);
        let keep = retention(self.grip * dt);
        x.steer(sx / norm * self.speed, keep, dt);
        z.steer(-sy / norm * self.speed, keep, dt);
    }
}

/// Shared flight and swimming corridor. None for width means a looping
/// horizontal axis (leave distance unwrapped). None for height lets a
/// ground character own vertical acceleration and velocity.
#[derive(Clone, Copy, Debug)]
pub struct Lane {
    pub half_width: Option<f64>,
    pub half_height: Option<f64>,
    pub agility: f64,
    pub snap: f64,
}

impl Lane {
    /// A missing stick means coast without steering. Zero input brakes.
    /// Forward travel, sleep/pace modifiers and obstacle tests stay in the game.
    pub fn step(&self, x: &mut Axis, y: &mut Axis, stick: Option<[f64; 2]>, dt: f64) {
        if !tick(dt) {
            return;
        }
        if let Some([sx, sy]) = stick {
            let keep = retention(self.snap * dt);
            x.velocity = approach(x.velocity, sx * self.agility, keep);
            if self.half_height.is_some() {
                y.velocity = approach(y.velocity, sy * self.agility, keep);
            }
        }
        x.move_by(dt);
        y.move_by(dt);
        if let Some(width) = self.half_width {
            x.stop_at(width);
        }
        if let Some(height) = self.half_height {
            y.stop_at(height);
        }
    }
}

/// A winding path uses distance travelled, not elapsed time. The game
/// supplies its shortest signed bearing error in radians and stick length.
#[derive(Clone, Copy, Debug)]
pub struct Crawl {
    pub speed: f64,
    pub turn: f64,
    pub coil: f64,
    pub leaping: bool,
    pub always_move: bool,
}

impl Crawl {
    /// Advance heading and effort, and return the distance to travel along
    /// that heading. Coiling adds pace and reduces the available turn rate.
    pub fn step(
        &self,
        heading: &mut f64,
        effort: &mut f64,
        error: f64,
        strength: f64,
        dt: f64,
    ) -> f64 {
        if !tick(dt) {
            return 0.0;
        }
        let steering = strength > 0.15;
        if steering {
            let limit = (self.turn * (1.0 - self.coil * 0.42) * dt).max(0.0);
            *heading += error.abs().min(limit).copysign(error);
        }
        let target = if self.coil > 0.5 || self.leaping {
            1.0
        } else if steering {
            strength.min(1.0)
        } else if self.always_move {
            0.75
        } else {
            0.0
        };
        let rate = if steering { 7.0 } else { 5.0 };
        *effort = approach(*effort, target, retention(rate * dt));
        let multiplier = 1.0 + self.coil * 0.6 + if self.leaping { 0.7 } else { 0.0 };
        self.speed * *effort * multiplier * dt
    }
}

#[cfg(test)]
#[path = "motion_tests.rs"]
mod tests;
