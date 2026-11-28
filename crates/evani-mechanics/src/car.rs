//! The car the driving starters share (Driving, and Get in and out's car):
//! an arcade car with throttle, steering, brake and handbrake, its values as
//! parameters, and the chase camera's. Driving is this car with its own keys
//! and script; Get in and out drives the same car from the walking input.
//!
//! * The throttle speeds the car up to its top speed. The brake slows it to a
//!   stop, then backs it up to its top speed in reverse; the throttle brakes a
//!   car that is backing the same way. Coasting, the air and the road's
//!   rolling drag bring it to a stop. On the ramp its weight pulls it back
//!   down the slope; the handbrake holds it there.
//! * The steering moves to the keys or the stick at its own speed (the keys
//!   are all or nothing, the front wheels are not). The car turns less the
//!   faster it goes, not at all standing still, and the other way in reverse.
//!   Gripping, its tyres carry the velocity round with it, and scrub away a
//!   sideways slide. The handbrake locks the rear wheels and they let go of
//!   the road: the car slows, its velocity carries on its old way, and the
//!   front steers it round the front axle, so the rear swings out and slides.
//! * Four spheres at the body's corners are all the zone sees of it. They
//!   ride the ground and the ramp (each axle at the height under its two
//!   corners, the nose pitching with them), are kept out of the fixed blocks
//!   (the car stops against them: a corner is too small to climb a step or a
//!   box) and push the free boxes they run into, which slows the car by the
//!   speed it gave them. It never stands on a free box.
//!
//! The car is kinematic, in the manner of the kart racer's (speed along the
//! heading; steer +1 is right and lowers the heading). Deterministic: the
//! fixed step, and the engine's own sine and cosine.

use evani_core::camera::CameraPose;
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_physics::bodies::{Body, V3};
use evani_physics::collide::trig::{atan2, cos, radians, sin};
use evani_render::RenderWorld;

use crate::camera::{Chase, FOV_Y, wrap};
use crate::placeholder::{CAR_WHEELBASE, vehicle};
use crate::zone::{Paint, Zone};

/// The four spheres the zone sees of the car: their radius (m), and how far
/// each sits out from the middle line and ahead of or behind the middle. They
/// sit at the corners of the body (1.6 m wide, 3.7 m long), so its sides, its
/// nose and its tail meet what they run into; their centres are lower than a
/// box or a step is high, so a corner pushes against one and never rides up
/// onto it.
pub const CORNER_R: f32 = 0.45;
pub const CORNER_X: f32 = 0.4;
pub const CORNER_Z: f32 = 1.4;
/// How far an axle reaches down to stay on a slope (m).
const SNAP: f32 = 0.2;
/// Half the room the car takes up on its own axes (m): across to the
/// wheels' outer faces, up to the cabin's roof, along to the nose and the
/// tail, as the placeholder draws it ([`Car::body`]).
pub const BODY_HALF: V3 = [0.98, 0.66, 1.85];
/// The chase camera's two lags (1/s): how fast it swings round behind the
/// car, and how fast the point it looks at catches up with it.
pub const CAM_LAG: f32 = 4.0;
pub const CAM_FOLLOW: f32 = 12.0;

/// The driving values, as numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drive {
    /// Top speed forward and in reverse (m/s).
    pub top: f32,
    pub reverse: f32,
    /// Throttle, brake and handbrake strength (m/s2).
    pub accel: f32,
    pub brake: f32,
    pub handbrake: f32,
    /// Speed lost per second to the air (a share), and to the road (m/s2).
    pub drag: f32,
    pub rolling: f32,
    /// How fast it turns at low speed (rad/s), and the share of that lost at top speed.
    pub turn: f32,
    pub turn_loss: f32,
    /// The speed the steering takes to bite in full (m/s): below it the turn
    /// fades out, to none standing still.
    pub steer_in: f32,
    /// How fast the steering moves to the controls (1/s: from straight ahead
    /// to full lock in one over this many seconds).
    pub steer_speed: f32,
    /// How fast the gripping tyres scrub away a sideways slide (1/s), and
    /// the same with the handbrake on.
    pub grip: f32,
    pub slide: f32,
    /// With the handbrake on, the share of turn the rear swinging out adds.
    pub swing: f32,
    /// The pull down (m/s2) and its weight against the boxes (kg).
    pub gravity: f32,
    pub mass: f32,
}

impl Default for Drive {
    fn default() -> Self {
        Self { top: 22.0, reverse: 6.0, accel: 9.0, brake: 22.0, handbrake: 9.0, drag: 0.04, rolling: 1.5, turn: 2.2, turn_loss: 0.6, steer_in: 3.0, steer_speed: 8.0, grip: 18.0, slide: 0.8, swing: 0.8, gravity: 18.0, mass: 900.0 }
    }
}

/// What the chase camera and the drawing use.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// How far behind and how high the chase camera sits, and how high
    /// above the car it looks (m).
    pub dist: f32,
    pub height: f32,
    pub look: f32,
    /// The vertical field of view (degrees).
    pub fov: f32,
    /// The front wheels' angle at full lock, as drawn (radians).
    pub lock: f32,
}

impl Default for View {
    fn default() -> Self {
        Self { dist: 8.0, height: 3.2, look: 0.8, fov: FOV_Y, lock: radians(28.0) }
    }
}

impl View {
    /// The chase camera `cam` as this view sets it.
    pub fn pose(&self, cam: &Chase) -> CameraPose {
        cam.pose_on(self.dist, self.height, self.look, self.fov)
    }

    /// Draw `car` (its front wheels turned by its steering).
    pub fn draw(&self, rw: &mut RenderWorld, paint: &Paint, car: &Car) {
        vehicle(rw, paint, car.pos, car.yaw, car.pitch(), car.steer * self.lock);
    }
}

/// The driving values and the chase camera's, as live parameters
/// ([`tune`] registers them).
#[derive(Debug, Clone, Copy)]
pub struct Tune {
    top: F32Param,
    reverse: F32Param,
    accel: F32Param,
    brake: F32Param,
    handbrake: F32Param,
    drag: F32Param,
    rolling: F32Param,
    turn: F32Param,
    turn_loss: F32Param,
    steer_in: F32Param,
    steer_speed: F32Param,
    grip: F32Param,
    slide: F32Param,
    swing: F32Param,
    gravity: F32Param,
    mass: F32Param,
    cam_distance: F32Param,
    cam_height: F32Param,
    cam_look: F32Param,
    cam_lag: F32Param,
    cam_follow: F32Param,
    fov: F32Param,
    wheel_lock: F32Param,
}

impl Tune {
    /// The driving values now.
    pub fn values(&self, r: &ParamRegistry) -> Drive {
        Drive {
            top: r.f32(self.top),
            reverse: r.f32(self.reverse),
            accel: r.f32(self.accel),
            brake: r.f32(self.brake),
            handbrake: r.f32(self.handbrake),
            drag: r.f32(self.drag),
            rolling: r.f32(self.rolling),
            turn: r.f32(self.turn),
            turn_loss: r.f32(self.turn_loss),
            steer_in: r.f32(self.steer_in),
            steer_speed: r.f32(self.steer_speed),
            grip: r.f32(self.grip),
            slide: r.f32(self.slide),
            swing: r.f32(self.swing),
            gravity: r.f32(self.gravity),
            mass: r.f32(self.mass),
        }
    }

    /// The chase camera and the drawing now.
    pub fn view(&self, r: &ParamRegistry) -> View {
        View { dist: r.f32(self.cam_distance), height: r.f32(self.cam_height), look: r.f32(self.cam_look), fov: r.f32(self.fov), lock: radians(r.f32(self.wheel_lock)) }
    }

    /// The chase camera's two lags now (1/s): how fast it swings round
    /// behind the car, and how fast the point it looks at catches up.
    pub fn lags(&self, r: &ParamRegistry) -> [f32; 2] {
        [r.f32(self.cam_lag), r.f32(self.cam_follow)]
    }
}

/// Register the car's parameters under `prefix` (Driving's are
/// `<kit>.driving.*`), starting from [`Drive::default`] and
/// [`View::default`].
pub fn tune(kit: &mut PluginContext, prefix: &str) -> Result<Tune, PluginError> {
    let (d, v) = (Drive::default(), View::default());
    let p = |n: &str| format!("{prefix}.{n}");
    Ok(Tune {
        top: kit.param_f32(ParamDef::f32(&p("top_speed"), d.top).range(2.0, 80.0).unit("m/s").describe("Top speed"))?,
        reverse: kit.param_f32(ParamDef::f32(&p("reverse_speed"), d.reverse).range(0.0, 30.0).unit("m/s").describe("Top speed in reverse"))?,
        accel: kit.param_f32(ParamDef::f32(&p("accel"), d.accel).range(1.0, 40.0).unit("m/s2").describe("Throttle strength (and the brake's, once it backs the car up)"))?,
        brake: kit.param_f32(ParamDef::f32(&p("brake"), d.brake).range(1.0, 60.0).unit("m/s2").describe("Brake strength: the brake on a car going ahead, or the throttle on one backing"))?,
        handbrake: kit.param_f32(ParamDef::f32(&p("handbrake"), d.handbrake).range(0.0, 40.0).unit("m/s2").describe("How hard the handbrake slows the car (and holds it on the ramp)"))?,
        drag: kit.param_f32(ParamDef::f32(&p("drag"), d.drag).range(0.0, 1.0).unit("1/s").describe("Share of its speed lost to the air each second"))?,
        rolling: kit.param_f32(ParamDef::f32(&p("rolling"), d.rolling).range(0.0, 10.0).unit("m/s2").describe("What stops a coasting car"))?,
        turn: kit.param_f32(ParamDef::f32(&p("turn_rate"), d.turn).range(0.2, 6.0).unit("rad/s").describe("How fast it turns at low speed"))?,
        turn_loss: kit.param_f32(ParamDef::f32(&p("turn_loss"), d.turn_loss).range(0.0, 0.95).unit("x").describe("Share of the turn rate lost at top speed (it steers less the faster it goes)"))?,
        steer_in: kit.param_f32(ParamDef::f32(&p("steer_in_speed"), d.steer_in).range(0.5, 15.0).unit("m/s").describe("The speed the steering takes to bite in full; slower, the turn fades out, to none standing still"))?,
        steer_speed: kit.param_f32(ParamDef::f32(&p("steer_speed"), d.steer_speed).range(1.0, 40.0).unit("1/s").describe("How fast the steering follows the keys or the stick (from straight ahead to full lock in one over this many seconds)"))?,
        grip: kit.param_f32(ParamDef::f32(&p("grip"), d.grip).range(0.5, 40.0).unit("1/s").describe("How fast the gripping tyres scrub away a sideways slide"))?,
        slide: kit.param_f32(ParamDef::f32(&p("slide_grip"), d.slide).range(0.0, 10.0).unit("1/s").describe("The same with the handbrake on (lower: a longer slide)"))?,
        swing: kit.param_f32(ParamDef::f32(&p("handbrake_swing"), d.swing).range(0.0, 3.0).unit("x").describe("With the handbrake on, the share of turn the rear swinging out adds (0: it turns as with grip)"))?,
        gravity: kit.param_f32(ParamDef::f32(&p("gravity"), d.gravity).range(1.0, 60.0).unit("m/s2").describe("The pull down on the car (and down the ramp's slope)"))?,
        mass: kit.param_f32(ParamDef::f32(&p("mass"), d.mass).range(50.0, 5000.0).unit("kg").describe("Its weight against the boxes it hits"))?,
        cam_distance: kit.param_f32(ParamDef::f32(&p("cam_distance"), v.dist).range(2.0, 30.0).unit("m").describe("How far behind the chase camera sits"))?,
        cam_height: kit.param_f32(ParamDef::f32(&p("cam_height"), v.height).range(0.5, 15.0).unit("m").describe("How high the chase camera sits"))?,
        cam_look: kit.param_f32(ParamDef::f32(&p("cam_look_height"), v.look).range(0.0, 5.0).unit("m").describe("How high above the car the chase camera looks"))?,
        cam_lag: kit.param_f32(ParamDef::f32(&p("cam_lag"), CAM_LAG).range(0.5, 30.0).unit("1/s").describe("How fast the camera swings round behind the car (higher: tighter)"))?,
        cam_follow: kit.param_f32(ParamDef::f32(&p("cam_follow"), CAM_FOLLOW).range(1.0, 60.0).unit("1/s").describe("How fast the point the camera looks at catches up with the car (lower: it drops further back at speed)"))?,
        fov: kit.param_f32(ParamDef::f32(&p("fov_y"), v.fov).range(20.0, 100.0).unit("deg").describe("The vertical field of view"))?,
        wheel_lock: kit.param_f32(ParamDef::f32(&p("wheel_lock"), 28.0).range(0.0, 45.0).unit("deg").describe("The front wheels' angle at full lock, as drawn"))?,
    })
}

/// What the driver (or the script) asks of the car this step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Controls {
    /// -1 (left) to 1 (right).
    pub steer: f32,
    /// 0 to 1.
    pub throttle: f32,
    pub brake: f32,
    pub handbrake: bool,
}

/// The car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Car {
    /// The point on the ground under its middle (m).
    pub pos: V3,
    /// Its heading.
    pub yaw: f32,
    /// Its velocity along the ground, (x, z) (m/s).
    pub vel: [f32; 2],
    /// The height of the ground under the front and the rear corners, and
    /// how fast each axle is falling.
    pub axle_y: [f32; 2],
    pub axle_vy: [f32; 2],
    /// Front and rear axle on the ground.
    pub grounded: [bool; 2],
    /// The free box a corner rests on (never, on the shared zone: a corner
    /// is lower than any box is high).
    pub on_box: Option<usize>,
    /// The steering as it stands: -1 (full lock left) to 1 (full lock right).
    pub steer: f32,
}

fn toward_zero(v: f32, by: f32) -> f32 {
    if v > by {
        v - by
    } else if v < -by {
        v + by
    } else {
        0.0
    }
}

/// Forward and left over the ground, (x, z), at heading `yaw`.
fn frame(yaw: f32) -> ([f32; 2], [f32; 2]) {
    let (s, c) = (sin(yaw), cos(yaw));
    ([s, c], [c, -s])
}

fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

/// One pedal on `v`, the speed its own way (ahead for the throttle, back
/// for the brake), pressed `p` (0 to 1): against a car going the other way
/// it brakes at `brake` to a stop; then it speeds the car up at `accel` to
/// `top`, never cutting short a speed already over it (down the ramp).
fn pedal(v: f32, p: f32, accel: f32, brake: f32, top: f32, dt: f32) -> f32 {
    if p <= 0.0 {
        v
    } else if v < 0.0 {
        (v + brake * p * dt).min(0.0)
    } else if v < top {
        (v + accel * p * dt).min(top)
    } else {
        v
    }
}

impl Car {
    /// Standing at `pos`, heading `yaw`.
    pub fn at(pos: V3, yaw: f32) -> Self {
        Self { pos, yaw, vel: [0.0; 2], axle_y: [pos[1]; 2], axle_vy: [0.0; 2], grounded: [true; 2], on_box: None, steer: 0.0 }
    }

    /// Its speed along its heading (m/s; negative in reverse).
    pub fn forward_speed(&self) -> f32 {
        dot(self.vel, frame(self.yaw).0)
    }

    /// Its speed across its heading (m/s; positive to its left): a slide.
    pub fn slide_speed(&self) -> f32 {
        dot(self.vel, frame(self.yaw).1)
    }

    /// Nose up (radians), from the axles' heights.
    pub fn pitch(&self) -> f32 {
        atan2(self.axle_y[0] - self.axle_y[1], CORNER_Z * 2.0)
    }

    /// Its front and rear axles' places over the ground, (x, z) each.
    pub fn axles(&self) -> [[f32; 2]; 2] {
        let (f, h) = (frame(self.yaw).0, CAR_WHEELBASE * 0.5);
        [[self.pos[0] + f[0] * h, self.pos[2] + f[1] * h], [self.pos[0] - f[0] * h, self.pos[2] - f[1] * h]]
    }

    /// The place over the ground, (x, z), of a point given on the car's own
    /// axes: `(left, ahead)` of its middle (m).
    pub fn point(&self, local: [f32; 2]) -> [f32; 2] {
        let (f, l) = frame(self.yaw);
        [self.pos[0] + l[0] * local[0] + f[0] * local[1], self.pos[2] + l[1] * local[0] + f[1] * local[1]]
    }

    /// The other way: a place over the ground, (x, z), on the car's own
    /// axes, `(left, ahead)` of its middle (m).
    pub fn local(&self, at: [f32; 2]) -> [f32; 2] {
        let (f, l) = frame(self.yaw);
        let d = [at[0] - self.pos[0], at[1] - self.pos[2]];
        [dot(d, l), dot(d, f)]
    }

    /// The room the car takes up, as a fixed box on its heading
    /// ([`BODY_HALF`]): what a biped is kept out of and an orbit camera stops
    /// in front of. It is not a box of the zone: the free boxes meet the
    /// car's four corner spheres.
    pub fn body(&self) -> Body {
        let h = self.yaw * 0.5;
        Body::fixed([self.pos[0], self.pos[1] + BODY_HALF[1], self.pos[2]], BODY_HALF).rotated([0.0, sin(h), 0.0, cos(h)])
    }

    /// One fixed step.
    pub fn step(&mut self, zone: &mut Zone, c: &Controls, t: &Drive, dt: f32) {
        // The steering moves to the controls at its own speed.
        let by = t.steer_speed * dt;
        self.steer += (c.steer.clamp(-1.0, 1.0) - self.steer).clamp(-by, by);
        let (f, left) = frame(self.yaw);
        let (mut fwd, lat) = (dot(self.vel, f), dot(self.vel, left));
        let grounded = self.grounded[0] || self.grounded[1];
        if grounded {
            // The throttle drives it ahead and the brake backs it up; each
            // first brakes it to a stop when it is going the other way.
            let (throttle, brake) = (c.throttle.clamp(0.0, 1.0), c.brake.clamp(0.0, 1.0));
            fwd = pedal(fwd, throttle, t.accel, t.brake, t.top, dt);
            fwd = -pedal(-fwd, brake, t.accel, t.brake, t.reverse, dt);
            // Its weight down the slope it stands on.
            let (rise, span) = (self.axle_y[0] - self.axle_y[1], CORNER_Z * 2.0);
            fwd -= t.gravity * rise / (rise * rise + span * span).sqrt() * dt;
            // Drag: the air always, the road when coasting, the locked rear
            // wheels while the handbrake is on.
            fwd -= fwd * t.drag * dt;
            if throttle == 0.0 && brake == 0.0 {
                fwd = toward_zero(fwd, t.rolling * dt);
            }
            if c.handbrake {
                fwd = toward_zero(fwd, t.handbrake * dt);
            }
            // Steering: less at speed, fading to none standing still, the
            // other way in reverse.
            let fast = (fwd.abs() / t.top.max(0.1)).min(1.0);
            let rate = t.turn * (1.0 - t.turn_loss * fast) * (fwd / t.steer_in.max(0.1)).clamp(-1.0, 1.0);
            let turn = -self.steer * rate * dt;
            if c.handbrake {
                // The rear has let go: the front steers the car round the
                // front axle, further than the grip would let it turn, and
                // the rear swings out.
                let front = self.axles()[0];
                self.yaw = wrap(self.yaw + turn * (1.0 + t.swing));
                let (nf, h) = (frame(self.yaw).0, CAR_WHEELBASE * 0.5);
                self.pos[0] = front[0] - nf[0] * h;
                self.pos[2] = front[1] - nf[1] * h;
            } else {
                self.yaw = wrap(self.yaw + turn);
            }
        }
        // The tyres. Gripping, they carry the velocity round with the car and
        // scrub away a sideways slide (left by the handbrake or a push). With
        // the handbrake on, the locked rear lets the velocity carry on its old
        // way over the ground (the slide), only slowly taken up. Either way the
        // road's rolling drag ends what is left of a slide. In the air nothing
        // holds it.
        let (f2, left2) = frame(self.yaw);
        let scrub = |lat: f32, rate: f32| toward_zero(lat * (1.0 - rate * dt).clamp(0.0, 1.0), t.rolling * dt);
        let (fwd, lat) = if !grounded {
            let v = [f[0] * fwd + left[0] * lat, f[1] * fwd + left[1] * lat];
            (dot(v, f2), dot(v, left2))
        } else if c.handbrake {
            let v = [f[0] * fwd + left[0] * lat, f[1] * fwd + left[1] * lat];
            (dot(v, f2), scrub(dot(v, left2), t.slide))
        } else {
            (fwd, scrub(lat, t.grip))
        };
        self.vel = [f2[0] * fwd + left2[0] * lat, f2[1] * fwd + left2[1] * lat];
        self.pos[0] += self.vel[0] * dt;
        self.pos[2] += self.vel[1] * dt;

        // The corners: each axle falls, and its two corner spheres ride the
        // surface under them, are kept out of the fixed blocks and push the
        // free boxes; the car moves out by the most any corner needs, each way.
        self.on_box = None;
        let (mut lo, mut hi) = ([0.0f32; 2], [0.0f32; 2]);
        for (k, along) in [CORNER_Z, -CORNER_Z].into_iter().enumerate() {
            self.axle_vy[k] -= t.gravity * dt;
            self.axle_y[k] += self.axle_vy[k] * dt;
            let reach = if self.grounded[k] { SNAP } else { 0.0 };
            let (mut y, mut on) = (0.0f32, false);
            for across in [CORNER_X, -CORNER_X] {
                let at = [self.pos[0] + f2[0] * along + left2[0] * across, self.axle_y[k] + CORNER_R - reach, self.pos[2] + f2[1] * along + left2[1] * across];
                let mut c3 = at;
                let touch = zone.stand(&mut c3, CORNER_R, [self.vel[0], self.axle_vy[k], self.vel[1]], t.mass * 0.25);
                if !touch.grounded {
                    c3[1] += reach;
                }
                y += (c3[1] - CORNER_R) * 0.5;
                if touch.grounded {
                    on = true;
                    self.on_box = self.on_box.or(touch.on_box);
                }
                for (a, d) in [c3[0] - at[0], c3[2] - at[2]].into_iter().enumerate() {
                    lo[a] = lo[a].min(d);
                    hi[a] = hi[a].max(d);
                }
                // What it pushed pushes back (a quarter of the car's weight
                // is on each corner); it stops against a wall.
                let into = (self.vel[0] * touch.wall[0] + self.vel[1] * touch.wall[2]).min(0.0);
                self.vel[0] += touch.recoil[0] * 0.25 - touch.wall[0] * into;
                self.vel[1] += touch.recoil[2] * 0.25 - touch.wall[2] * into;
            }
            self.axle_y[k] = y;
            self.grounded[k] = on;
            if on {
                self.axle_vy[k] = self.axle_vy[k].max(0.0);
            }
        }
        self.pos[0] += lo[0] + hi[0];
        self.pos[2] += lo[1] + hi[1];
        self.pos[1] = (self.axle_y[0] + self.axle_y[1]) * 0.5;
    }
}

/// No pedal and no steering: a car left to coast.
pub const COAST: Controls = Controls { steer: 0.0, throttle: 0.0, brake: 0.0, handbrake: false };
/// Full throttle, straight ahead.
pub const GAS: Controls = Controls { throttle: 1.0, ..COAST };
/// Full brake (reverse once stopped), straight ahead.
pub const BRAKE: Controls = Controls { brake: 1.0, ..COAST };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::Scene;

    const DT: f32 = 1.0 / 60.0;

    fn drive(car: &mut Car, zone: &mut Zone, c: Controls, seconds: f32) {
        let t = Drive::default();
        for _ in 0..(seconds * 60.0) as u32 {
            car.step(zone, &c, &t, DT);
            zone.step(DT);
        }
    }

    /// An open corner of the zone, away from every box.
    const OPEN: V3 = [18.0, 0.0, -27.0];

    #[test]
    fn throttle_reaches_top_speed_braking_stops_then_reverses_and_a_coasting_car_stops() {
        let mut z = Zone::new(Scene::Shared);
        let mut car = Car::at(OPEN, 0.0);
        drive(&mut car, &mut z, GAS, 1.0);
        let v1 = car.forward_speed();
        assert!(v1 > 7.0 && v1 < 9.5, "{v1}");
        drive(&mut car, &mut z, GAS, 1.7);
        assert!((car.forward_speed() - 22.0).abs() < 1.5, "near the top speed: {}", car.forward_speed());
        drive(&mut car, &mut z, GAS, 0.3);
        assert!(car.forward_speed() <= 22.0, "never past it: {}", car.forward_speed());
        // The brake: about 1 s to a stop from 22 m/s, then it backs up.
        drive(&mut car, &mut z, BRAKE, 1.1);
        assert!(car.forward_speed() < 0.5, "braked: {}", car.forward_speed());
        drive(&mut car, &mut z, BRAKE, 1.5);
        assert!(car.forward_speed() < -3.0 && car.forward_speed() >= -6.01, "reversing: {}", car.forward_speed());
        // The throttle brakes the backing car (at the brake's strength, not the throttle's).
        let back = car.forward_speed();
        drive(&mut car, &mut z, GAS, 0.1);
        assert!(car.forward_speed() - back > 22.0 * 0.1 * 0.9, "the throttle brakes it: {back} to {}", car.forward_speed());
        drive(&mut car, &mut z, BRAKE, 1.0);
        drive(&mut car, &mut z, COAST, 6.0);
        assert_eq!(car.forward_speed(), 0.0, "drag stops a coasting car");
        // A car backing faster than the reverse top speed is not cut short by the brake.
        let mut car = Car::at(OPEN, 0.0);
        car.vel = [0.0, -10.0];
        car.step(&mut z, &BRAKE, &Drive::default(), DT);
        assert!(car.forward_speed() < -9.5, "{}", car.forward_speed());
    }

    #[test]
    fn it_steers_right_less_at_speed_and_not_at_all_standing_still() {
        let turned = |speed_up: f32| {
            let mut z = Zone::new(Scene::Shared);
            let mut car = Car::at([-24.0, 0.0, -26.0], 0.0);
            drive(&mut car, &mut z, GAS, speed_up);
            let before = car.yaw;
            drive(&mut car, &mut z, Controls { steer: 1.0, ..GAS }, 0.25);
            (wrap(car.yaw - before), car.slide_speed())
        };
        let ((slow, _), (fast, slip)) = (turned(0.5), turned(2.2));
        assert!(slow < -0.3, "steering right lowers the heading: {slow}");
        assert!(fast < 0.0 && fast.abs() < slow.abs() * 0.8, "less at speed: {fast} against {slow}");
        assert!(slip.abs() < 0.2, "the tyres carry it round the turn: {slip} m/s sideways");
        // The steering follows the keys at its own speed: a step after the key, a step's worth.
        let mut z = Zone::new(Scene::Shared);
        let mut car = Car::at(OPEN, 0.0);
        car.step(&mut z, &Controls { steer: 1.0, ..COAST }, &Drive::default(), DT);
        assert!((car.steer - 8.0 / 60.0).abs() < 1e-6, "{}", car.steer);
        drive(&mut car, &mut z, Controls { steer: 1.0, ..COAST }, 1.0);
        assert_eq!((car.steer, car.yaw), (1.0, 0.0), "full lock, and no turning on the spot");
    }

    #[test]
    fn the_handbrake_swings_the_rear_out_round_the_front_axle_into_a_slide() {
        // The same right turn at the same speed, gripping and on the
        // handbrake: the heading turned, the car's slide, and how far the
        // front and the rear axles travelled.
        let turn = |handbrake: bool| {
            let mut z = Zone::new(Scene::Shared);
            let mut car = Car::at([-20.0, 0.0, -26.0], 0.0);
            drive(&mut car, &mut z, GAS, 1.6);
            drive(&mut car, &mut z, Controls { steer: 1.0, ..GAS }, 0.15);
            let (yaw, mut path) = (car.yaw, [0.0f32; 2]);
            let t = Drive::default();
            for _ in 0..24 {
                let before = car.axles();
                car.step(&mut z, &Controls { steer: 1.0, handbrake, throttle: if handbrake { 0.0 } else { 1.0 }, ..COAST }, &t, DT);
                for (k, (a, b)) in before.iter().zip(car.axles()).enumerate() {
                    path[k] += ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
                }
            }
            (wrap(car.yaw - yaw), car.slide_speed().abs(), path)
        };
        let ((grip_turn, grip_slide, grip_path), (hand_turn, hand_slide, hand_path)) = (turn(false), turn(true));
        assert!(grip_slide < 0.2 && (grip_path[0] - grip_path[1]).abs() < 0.05, "gripping, it holds its line: {grip_slide} m/s sideways, the axles travel alike {grip_path:?}");
        assert!(hand_turn < grip_turn * 1.3 && hand_turn < 0.0, "on the handbrake it turns further: {hand_turn} against {grip_turn}");
        assert!(hand_slide > 2.0 && hand_slide > grip_slide * 10.0, "and slides: {hand_slide} m/s sideways");
        assert!(hand_path[1] > hand_path[0] + 0.3, "the rear swings out further than the front goes: {hand_path:?}");
    }

    #[test]
    fn it_climbs_the_ramp_rolls_back_down_it_and_the_handbrake_holds_it_there() {
        // Up the ramp: both axles ride it, nose up on the way.
        let mut z = Zone::new(Scene::Shared);
        let mut car = Car::at([-10.0, 0.0, 0.0], 0.0);
        let mut nose_up = 0.0f32;
        let t = Drive::default();
        for _ in 0..140 {
            car.step(&mut z, &Controls { throttle: 0.6, ..COAST }, &t, DT);
            nose_up = nose_up.max(car.pitch());
        }
        assert!(nose_up > 0.2 && car.pos[1] > 1.0 && car.grounded == [true; 2], "on the ramp: {car:?}, nose up {nose_up}");
        // Left on it, it rolls back down; the handbrake holds it.
        let on_ramp = |handbrake: bool| {
            let mut z = Zone::new(Scene::Shared);
            let mut car = Car::at([-10.0, 1.0, 10.0], 0.0);
            drive(&mut car, &mut z, Controls { handbrake: true, ..COAST }, 0.5);
            let from = car.pos;
            drive(&mut car, &mut z, Controls { handbrake, ..COAST }, 1.5);
            (from, car)
        };
        let (from, rolled) = on_ramp(false);
        assert!(rolled.forward_speed() < -2.0 && rolled.pos[2] < from[2] - 2.0, "it rolls back: from {from:?} to {rolled:?}");
        let (from, held) = on_ramp(true);
        assert!(from[1] > 0.8 && held.forward_speed() == 0.0 && (held.pos[2] - from[2]).abs() < 0.01, "the handbrake holds it: from {from:?} to {held:?}");
    }

    #[test]
    fn it_stops_against_every_step_and_never_climbs_a_box() {
        // Into the side of each step (from the +x side, heading -x; they
        // span x 7.5 to 10.5): stopped, not through it or up onto it.
        for z_at in [-1.0f32, 2.0, 5.0] {
            let mut z = Zone::new(Scene::Shared);
            let mut car = Car::at([15.0, 0.0, z_at], -core::f32::consts::FRAC_PI_2);
            drive(&mut car, &mut z, GAS, 2.0);
            assert!(car.pos[0] > 10.5 + CORNER_R + CORNER_Z - 0.05 && car.forward_speed() < 1.0 && car.pos[1] < 0.05, "{car:?}");
        }
        // Down the lane through the low box, the tall box and the pyramid,
        // coasting: boxes knocked over, never ridden, and the car slower
        // than the same coast with nothing in the way.
        let coast = |start: V3| {
            let mut z = Zone::new(Scene::Shared);
            let mut car = Car::at(start, 0.0);
            car.vel = [0.0, 15.0];
            let t = Drive::default();
            let mut rode = false;
            for _ in 0..110 {
                car.step(&mut z, &COAST, &t, DT);
                z.step(DT);
                rode |= car.on_box.is_some() || car.pos[1] > 0.05;
            }
            for _ in 0..180 {
                z.step(DT);
            }
            (car.forward_speed(), z.knocked(), z.moved(), rode)
        };
        let (hit, knocked, moved, rode) = coast([0.0, 0.0, -6.0]);
        let (free, ..) = coast([20.0, 0.0, -6.0]);
        assert!(hit < free - 0.5, "the boxes slowed it: {hit} against {free} m/s");
        assert!(knocked >= 2 && moved >= 4 && !rode, "knocked {knocked} moved {moved}, rode a box {rode}");
    }

    #[test]
    fn the_chase_camera_trails_behind_with_a_lag_and_catches_up() {
        let mut z = Zone::new(Scene::Shared);
        let mut car = Car::at(OPEN, 0.0);
        let mut cam = Chase::behind(OPEN, 0.0);
        let t = Drive::default();
        let mut run = |car: &mut Car, cam: &mut Chase, c: Controls, steps: u32| {
            for _ in 0..steps {
                car.step(&mut z, &c, &t, DT);
                cam.follow_split(car.pos, car.yaw, CAM_LAG, CAM_FOLLOW, DT);
            }
        };
        let gap = |car: &Car, cam: &Chase| ((car.pos[0] - cam.focus[0]).powi(2) + (car.pos[2] - cam.focus[2]).powi(2)).sqrt();
        // At speed, the point it looks at trails the car (speed over the lag), behind it.
        run(&mut car, &mut cam, GAS, 150);
        let (lag, v) = (gap(&car, &cam), car.forward_speed());
        assert!(lag > 0.5 && (lag - v / CAM_FOLLOW).abs() < 0.4 && cam.focus[2] < car.pos[2], "{lag} m behind at {v} m/s");
        let eye = cam.pose_on(8.0, 3.2, 0.8, FOV_Y).eye;
        assert!(eye[2] < car.pos[2] - 8.0 && eye[1] > 3.0, "behind and above: {eye:?} for the car at {:?}", car.pos);
        // A turn: the camera swings round after the car, a little behind its heading, and settles behind it.
        run(&mut car, &mut cam, Controls { steer: 1.0, ..GAS }, 40);
        let late = wrap(cam.yaw - car.yaw);
        assert!(late > 0.15, "it lags the turn: {late} rad");
        run(&mut car, &mut cam, BRAKE, 50);
        run(&mut car, &mut cam, COAST, 240);
        assert!(car.forward_speed() == 0.0 && gap(&car, &cam) < 0.01 && wrap(cam.yaw - car.yaw).abs() < 0.01, "caught up: {} m, {} rad", gap(&car, &cam), wrap(cam.yaw - car.yaw));
    }
}
