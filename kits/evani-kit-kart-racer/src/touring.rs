//! Optional touring-car dynamics. Coordinates are metres, angles radians,
//! time seconds. +X is right for yaw PI, forward is [sin(yaw),cos(yaw)].
//! The environment supplies four tyre contacts and a solid-body query.
//! Track location has no authority over car position, yaw or surface height.
use crate::kart::{Controls, Kart};
use std::collections::VecDeque;
type Point = [f32; 3];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Surface {
    #[default]
    Asphalt,
    Gravel,
    Grass,
    Stone,
}

impl Surface {
    // Peak lateral grip, rolling drag, powered traction.
    fn tyre(self) -> [f32; 3] {
        match self {
            Self::Asphalt => [1.01, 0.54, 1.],
            Self::Gravel => [0.74, 1.18, 0.81],
            Self::Grass => [0.54, 2.23, 0.63],
            Self::Stone => [0.83, 0.84, 0.87],
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Contact {
    pub y: f32,
    pub surface: Surface,
}

/// The world can be a BVH, a streamed height field or a combination.
/// Return None at water, voids or surfaces not supporting a tyre.
pub trait Ground {
    /// Clearance over a single discrete stair (smooth worlds use the default).
    fn step_clearance(&self) -> f32 {
        0.173
    }
    fn contact(&self, x: f32, z: f32) -> Option<Contact>;
    /// Test an oriented footprint at the proposed pose against real solid
    /// obstacles. Half extents are [half width, half length].
    fn clear(&self, centre: Point, yaw: f32, half: [f32; 2]) -> bool;
}

#[derive(Clone, Copy, Debug)]
pub struct Chassis {
    /// Positive-right X, forward -Z. Front-right, front-left, rear-right,
    /// rear-left wheel centres projected to the ground plane.
    pub tyres: [[f32; 2]; 4],
    pub half: [f32; 2],
    pub steering_limit: f32,
    pub acceleration: f32,
    pub brake: f32,
    pub top_speed: f32,
    pub max_grade: f32,
    pub max_twist: f32,
}
impl Default for Chassis {
    fn default() -> Self {
        Self {
            tyres: [
                [0.781, -1.194],
                [-0.781, -1.194],
                [0.842, 1.180],
                [-0.842, 1.180],
            ],
            half: [0.998, 2.047],
            steering_limit: 0.555,
            acceleration: 6.25,
            brake: 10.4,
            top_speed: 43.,
            max_grade: 0.60,
            max_twist: 0.22,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Suspension {
    pub surface: Surface,
    /// Contact heights relative to the chassis origin.
    pub tyres: [f32; 4],
    pub grade: f32,
    pub camber: f32,
    pub pitch: f32,
    pub roll: f32,
    pub steering: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub from: Point,
    pub to: Point,
    pub strength: f32,
}

#[derive(Default, Debug)]
pub struct Dynamics {
    pub suspension: Suspension,
    pub lateral: f32,
    /// Heading change toward the driver's right, radians per second.
    pub turn_rate: f32,
    pub slip: f32,
    pub braking: bool,
    pub impact: bool,
    pub marks: VecDeque<Mark>,
    previous: Option<[Point; 2]>,
    pitch_rate: f32,
    roll_rate: f32,
}

struct Foot {
    y: f32,
    grade: f32,
    camber: f32,
    wheels: [Point; 4],
    ground: [Surface; 4],
}
impl Chassis {
    fn support(&self, terrain: &impl Ground, pos: Point, yaw: f32) -> Option<Foot> {
        let (s, c) = yaw.sin_cos();
        let mut wheels = [[0.; 3]; 4];
        let mut ground = [Surface::Grass; 4];
        for (i, [u, v]) in self.tyres.iter().copied().enumerate() {
            let (x, z) = (pos[0] - c * u - s * v, pos[2] + s * u - c * v);
            let hit = terrain.contact(x, z)?;
            wheels[i] = [x, hit.y, z];
            ground[i] = hit.surface;
        }
        let [a, b, c, d] = wheels.map(|v| v[1]);
        let y = (a + b + c + d) * 0.25;
        let grade = (a + b - c - d) * 0.5 / (self.tyres[2][1] - self.tyres[0][1]);
        let y = y + (self.tyres[2][1] + self.tyres[0][1]) * 0.5 * grade;
        let camber = (a - b + c - d) * 0.5 / (self.tyres[0][0] + self.tyres[2][0]);
        // A platform high-centred on the floor pan, an impassable bank,
        // or more axle articulation than the suspension can take.
        if !y.is_finite()
            || grade.hypot(camber) > self.max_grade
            || (a - b - c + d).abs() * 0.5 > self.max_twist
        {
            return None;
        }
        Some(Foot {
            y,
            grade: grade.atan(),
            camber: camber.atan(),
            wheels,
            ground,
        })
    }
    fn can_fit(&self, terrain: &impl Ground, pos: Point, yaw: f32, foot: &Foot) -> bool {
        if (pos[1] - foot.y).abs() > terrain.step_clearance().max(0.235)
            || !terrain.clear([pos[0], foot.y, pos[2]], yaw, self.half)
        {
            return false;
        }
        let (s, c) = yaw.sin_cos();
        let [w, l] = self.half;
        for [u, v] in [
            [0., 0.],
            [w, -l],
            [-w, -l],
            [w, l],
            [-w, l],
            [0., -l],
            [0., l],
            [w, 0.],
            [-w, 0.],
        ] {
            let Some(sample) = terrain.contact(pos[0] - c * u - s * v, pos[2] + s * u - c * v)
            else {
                return false;
            };
            let predicted = foot.y + u * foot.camber.tan() - v * foot.grade.tan();
            if sample.y - predicted > terrain.step_clearance() || predicted - sample.y > 0.52 {
                return false;
            }
        }
        true
    }
}

fn approach(x: f32, target: f32, delta: f32) -> f32 {
    x + (target - x).clamp(-delta, delta)
}
fn spring(x: &mut f32, velocity: &mut f32, target: f32, dt: f32) {
    *velocity += ((target - *x) * 105. - *velocity * 14.) * dt;
    *x += *velocity * dt;
}

impl Dynamics {
    /// Translate live contacts and tyre trails with a floating origin.
    pub fn translate(&mut self, delta: [f32; 2]) {
        let shift = |p: &mut Point| {
            p[0] += delta[0];
            p[2] += delta[1];
        };
        for pair in &mut self.marks {
            shift(&mut pair.from);
            shift(&mut pair.to);
        }
        if let Some(last) = &mut self.previous {
            for tyre in last {
                shift(tyre);
            }
        }
    }
    /// Stop drivetrain and remove transient motion. Keep tyre marks and ride height.
    pub fn park(&mut self, car: &mut Kart) {
        car.speed = 0.;
        self.lateral = 0.;
        self.turn_rate = 0.;
        self.slip = 0.;
        self.previous = None;
        self.braking = false;
        self.roll_rate = 0.;
        self.pitch_rate = 0.;
        self.suspension.pitch = 0.;
        self.suspension.roll = 0.;
    }
    fn skid(&mut self, foot: &Foot) {
        let now = [foot.wheels[2], foot.wheels[3]];
        if self.slip < 0.24 || !matches!(self.suspension.surface, Surface::Asphalt | Surface::Stone)
        {
            self.previous = None;
            return;
        }
        if let Some(old) = self.previous {
            let d = (now[0][0] - old[0][0]).hypot(now[0][2] - old[0][2]);
            if d < 0.13 {
                return;
            }
            if d < 0.8 {
                for i in 0..2 {
                    self.marks.push_back(Mark {
                        from: old[i],
                        to: now[i],
                        strength: self.slip,
                    });
                    if self.marks.len() > 768 {
                        self.marks.pop_front();
                    }
                }
            }
        }
        self.previous = Some(now)
    }
    /// Integrate one fixed 60 Hz driver tick. Long motion is subdivided to
    /// keep thin posts and sharp crests solid even at the speed limit.
    /// Returns signed wheel travel for a rolling model.
    pub fn drive(
        &mut self,
        car: &mut Kart,
        driver: Controls,
        spec: &Chassis,
        terrain: &impl Ground,
        dt: f32,
    ) -> f32 {
        if dt <= 0. || !dt.is_finite() {
            return 0.;
        }
        self.impact = false;
        let steps = ((car.speed.abs() + self.lateral.abs() + 1.) * dt / 0.115)
            .ceil()
            .clamp(1., 24.) as usize;
        let h = dt / steps as f32;
        let mut travel = 0.;
        let steer = driver.steer.clamp(-1., 1.);
        let throttle = driver.throttle.clamp(0., 1.);
        let brake = driver.brake.clamp(0., 1.);
        if brake < 0.05 {
            self.braking = false;
        }
        if brake >= 0.05 && car.speed > 0.0 {
            self.braking = true;
        }
        let Some(mut foot) = spec.support(terrain, car.pos, car.yaw) else {
            self.park(car);
            self.impact = true;
            return 0.;
        };
        for _ in 0..steps {
            let mut mu = 0.;
            let mut drag = 0.;
            let mut traction = 0.;
            for surface in foot.ground {
                let [g, d, p] = surface.tyre();
                mu += g * 0.25;
                drag += d * 0.25;
                traction += p * 0.25;
            }
            let v = car.speed;
            let abs = v.abs();
            // The rack moves even when the car is stationary. Yaw follows
            // signed travel through the wheelbase, including in reverse.
            let rack = spec.steering_limit / (1. + 0.0040 * v * v);
            let steering = &mut self.suspension.steering;
            *steering = approach(
                *steering,
                steer * rack,
                h * (if steer.abs() > 0.04 { 1.94 } else { 2.75 }),
            );
            car.steer_vis = *steering / spec.steering_limit;
            let reversing = brake > 0.05 && !self.braking && throttle < 0.05;
            let braking = if self.braking {
                brake
            } else if v < 0. && throttle > 0. {
                throttle
            } else {
                0.
            };
            let torque = if reversing {
                -5.8 * brake * (1. - (abs / 9.).powi(2)).max(0.)
            } else if braking > 0. {
                0.
            } else {
                spec.acceleration * throttle / (1. + 0.0016 * v * v)
            };
            let hand = driver.drift;
            let downhill = if abs > 0.18 || torque.abs() > 0.05 {
                -9.81 * foot.grade.sin()
            } else {
                0.
            };
            let resistance = drag
                + 0.0011 * v * v
                + if throttle + brake < 0.01 {
                    0.052 * abs
                } else {
                    0.
                };
            // First and reverse have enough tractive effort to pull out
            // of a rough verge. Static brake hold never becomes propulsion.
            let low_gear = (1. - abs / 6.).max(0.) * torque.abs().min(1.);
            let pull = torque.signum() * (1. - traction) * 4.1 * low_gear;
            let force = if hand { 0. } else { torque * traction + pull };
            let mut speed = approach(
                v + (force + downhill) * h,
                0.,
                h * (resistance + braking * spec.brake * mu + if hand { 5.8 * mu } else { 0. }),
            );
            if self.braking || (v < 0. && braking > 0.) {
                speed = if v < 0. { speed.min(0.) } else { speed.max(0.) };
            }
            if self.braking && v <= 0.02 || hand && abs < 0.12 {
                speed = 0.;
            }
            speed = speed.clamp(-9., spec.top_speed);
            let wheelbase = spec.tyres[2][1] - spec.tyres[0][1];
            let demand = (*steering).tan() * speed / wheelbase;
            let lateral_limit = 9.81 * mu * (1. - braking * 0.36);
            let rate_limit = lateral_limit / abs.max(1.);
            let slide = if hand {
                ((abs - 2.) / 5.).clamp(0., 1.)
            } else {
                0.
            };
            let want = demand.clamp(-rate_limit, rate_limit) * (1. + slide * 0.78);
            let target = want.clamp(-1.78, 1.78);
            let response = if hand { 8. } else { 14. * mu + 3. };
            self.turn_rate += (target - self.turn_rate) * (1. - (-response * h).exp());
            // Never rotate the body at zero displacement.
            self.turn_rate = self
                .turn_rate
                .clamp(-speed.abs() * 0.32, speed.abs() * 0.32);
            if speed.abs() < 0.03 {
                self.turn_rate = 0.;
                self.lateral = 0.;
            }
            let lateral_force = speed * self.turn_rate;
            let skid_demand = (demand.abs() * abs / lateral_limit - 0.92).max(0.);
            let rear = spec.tyres[2][1] * self.turn_rate;
            let grip = if hand { 1.5 } else { mu * 10.4 };
            let slip = slide * 0.89 + skid_demand.min(1.) * 0.28;
            self.lateral +=
                (rear - self.lateral) * (1. - (-grip * h).exp()) - lateral_force * slip * h;
            self.lateral = self.lateral.clamp(-abs * 0.62, abs * 0.62);
            let next_yaw = car.yaw - self.turn_rate * h;
            let (s, c) = ((car.yaw + next_yaw) * 0.5).sin_cos();
            let delta = [
                (speed * s - self.lateral * c) * h,
                (speed * c + self.lateral * s) * h,
            ];
            let next = [car.pos[0] + delta[0], car.pos[1], car.pos[2] + delta[1]];
            let load = ((speed - v) / h).clamp(-11., 7.);
            spring(
                &mut self.suspension.pitch,
                &mut self.pitch_rate,
                load * 0.0047,
                h,
            );
            spring(
                &mut self.suspension.roll,
                &mut self.roll_rate,
                lateral_force.clamp(-10., 10.) * 0.006,
                h,
            );
            if speed == 0. && self.lateral == 0. {
                car.speed = 0.;
                self.slip = 0.;
                self.previous = None;
                break;
            }
            let mut pose = next;
            let mut yaw = next_yaw;
            let accept = |p: Point, a: f32| {
                spec.support(terrain, p, a)
                    .filter(|f| spec.can_fit(terrain, p, a, f))
            };
            let hit = if let Some(ok) = accept(next, next_yaw) {
                ok
            } else {
                self.impact = true;
                // At a grazing contact lose the component into the
                // obstacle. Do not swivel to match an invisible rail.
                let slide = if delta[0].abs() >= delta[1].abs() {
                    [0, 2]
                } else {
                    [2, 0]
                };
                let mut solution = None;
                for k in slide {
                    let mut q = car.pos;
                    q[k] = next[k];
                    let dist = (next[k] - car.pos[k]).abs();
                    if dist > speed.abs() * h * 0.56
                        && let Some(s) = accept(q, car.yaw)
                    {
                        solution = Some((q, s));
                        break;
                    }
                }
                if let Some((q, f)) = solution {
                    speed *= 0.86;
                    self.lateral *= 0.3;
                    self.turn_rate *= 0.36;
                    pose = q;
                    yaw = car.yaw;
                    f
                } else {
                    self.park(car);
                    if brake > 0.05 {
                        self.braking = true;
                    }
                    break;
                }
            };
            foot = hit;
            let advance = (pose[0] - car.pos[0]) * s + (pose[2] - car.pos[2]) * c;
            travel += advance;
            car.speed = speed;
            car.yaw = yaw;
            car.pos = [pose[0], foot.y, pose[2]];
            self.slip = ((self.lateral - rear).abs() / 4.
                + slide * 0.83
                + skid_demand * 0.46
                + (braking - 0.81).max(0.) * 2.35)
                .min(1.)
                * ((abs - 2.) / 3.).clamp(0., 1.);
            self.suspension.surface = foot.ground[2];
            self.skid(&foot);
        }
        self.suspension.tyres = foot.wheels.map(|q| q[1] - foot.y);
        self.suspension.grade = foot.grade;
        self.suspension.camber = foot.camber;
        self.suspension.surface = foot.ground[2];
        travel
    }
}

#[cfg(test)]
mod tests;
