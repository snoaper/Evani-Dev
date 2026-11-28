//! Spaceship: fly freely in all six directions with no gravity. The start
//! of a space game.
//!
//! * W S thrust ahead and back, A D strafe, Space and C go up and down, all
//!   in the ship's own axes.
//! * The mouse (through the pointer lock, asked for only after a click), the
//!   arrow keys, the pad's right stick or a look pad on touch turn it, nose
//!   left and right, up and down; Q E roll it. It turns about all three axes
//!   and has no "up" of the world to come back to.
//! * Thrust adds velocity and nothing takes it away, except the flight
//!   assist: with it on, each of the ship's axes with no control held is
//!   braked, so letting go of everything brings the ship to a stop. With it
//!   off the ship drifts on.
//! * Boxes hang in space until the ship hits them; then they drift away and
//!   spin.
//!
//! The ship is kinematic: a place, a velocity and a turn (a unit quaternion
//! stepped with plain arithmetic and one square root, so every computer
//! gives the same bits), and two spheres for the zone, at the nose and the
//! tail. Deterministic: the fixed step only.

use evani_core::camera::CameraPose;
use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, LookPad, Stick, TouchLayout, Zone as TouchZone};
use evani_physics::bodies::{Quat, V3};
use evani_physics::collide::trig::radians;

use crate::camera::{FOV_Y, LOOK_PAD_SENSITIVITY, LookActions, MIN_EYE, action, ease, look_actions};
use crate::placeholder::{Frame, rotate, ship};
use crate::scenes::space::{GATE, HIGH, LOW};
use crate::telemetry::Player;
use crate::zone::{MARK, Scene, Zone, mark};
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where the ship starts: level, facing the gate, a run from it.
pub const START: V3 = [GATE[0], GATE[1], -40.0];
/// The sphere at the nose and at the tail (m), and how far each is from the
/// middle.
pub const HULL_R: f32 = 0.8;
const HULL_HALF: f32 = 1.1;
/// No turn: level, facing +z.
const LEVEL: Quat = [0.0, 0.0, 0.0, 1.0];

/// The ship's actions.
#[derive(Debug, Clone, Copy)]
pub struct Actions {
    pub thrust: ActionId,
    pub strafe: ActionId,
    pub up: ActionId,
    pub down: ActionId,
    pub roll_left: ActionId,
    pub roll_right: ActionId,
}

/// The ship's values, as numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fly {
    /// The main engines' push ahead and back (m/s2), and the side
    /// thrusters' (left, right, up, down).
    pub thrust: f32,
    pub side: f32,
    /// The most speed it is let reach (m/s).
    pub top: f32,
    /// Flight assist: on (over a half), each of its axes with no control
    /// held is braked this hard (m/s2).
    pub assist: f32,
    pub brake: f32,
    /// How fast Q and E roll it (rad/s).
    pub roll: f32,
    /// Its weight against the boxes (kg).
    pub mass: f32,
}

impl Default for Fly {
    fn default() -> Self {
        Self { thrust: 10.0, side: 7.0, top: 24.0, assist: 1.0, brake: 8.0, roll: 1.6, mass: 1500.0 }
    }
}

/// The ship's values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct Tune {
    thrust: F32Param,
    side: F32Param,
    top: F32Param,
    assist: F32Param,
    brake: F32Param,
    roll: F32Param,
    mass: F32Param,
    sens: F32Param,
    rate: F32Param,
    cam_distance: F32Param,
    cam_height: F32Param,
    cam_lag: F32Param,
    fov: F32Param,
}

impl Tune {
    fn values(&self, r: &ParamRegistry) -> Fly {
        Fly { thrust: r.f32(self.thrust), side: r.f32(self.side), top: r.f32(self.top), assist: r.f32(self.assist), brake: r.f32(self.brake), roll: r.f32(self.roll), mass: r.f32(self.mass) }
    }
}

/// What the pilot (or the script) asks of the ship this step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Controls {
    /// Back (-1) to ahead (1).
    pub thrust: f32,
    /// Left (-1) to right (1).
    pub strafe: f32,
    /// Down (-1) to up (1).
    pub lift: f32,
    /// This step's turn (radians): nose to the left, nose down, and a roll
    /// to the right.
    pub turn: V3,
}

/// `q` turned by the small turn `w` about its own axes (x: nose down, y:
/// nose left, z: roll right; radians), and made a unit quaternion again.
/// Plain arithmetic and one square root.
pub fn turned(q: Quat, w: V3) -> Quat {
    let [x, y, z, s] = q;
    let h = [w[0] * 0.5, w[1] * 0.5, w[2] * 0.5];
    let n = [x + s * h[0] + y * h[2] - z * h[1], y + s * h[1] - x * h[2] + z * h[0], z + s * h[2] + x * h[1] - y * h[0], s - x * h[0] - y * h[1] - z * h[2]];
    let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2] + n[3] * n[3]).sqrt().max(1e-9);
    [n[0] / l, n[1] / l, n[2] / l, n[3] / l]
}

fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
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

/// The ship.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Craft {
    /// Its middle (m).
    pub pos: V3,
    /// Its velocity (m/s).
    pub vel: V3,
    /// How it is turned.
    pub rot: Quat,
    /// Boxes it has touched, counted once a step.
    pub bumps: u32,
}

impl Craft {
    /// At rest at `pos`, level, facing +z.
    pub fn at(pos: V3) -> Self {
        Self { pos, vel: [0.0; 3], rot: LEVEL, bumps: 0 }
    }

    /// Its own axes in the world: to its left, up, ahead.
    pub fn axes(&self) -> [V3; 3] {
        [rotate(self.rot, [1.0, 0.0, 0.0]), rotate(self.rot, [0.0, 1.0, 0.0]), rotate(self.rot, [0.0, 0.0, 1.0])]
    }

    /// Its speed (m/s).
    pub fn speed(&self) -> f32 {
        dot(self.vel, self.vel).sqrt()
    }

    /// One fixed step.
    pub fn step(&mut self, zone: &mut Zone, c: &Controls, t: &Fly, dt: f32) {
        // Turn about its own axes.
        self.rot = turned(self.rot, c.turn);
        let [left, up, ahead] = self.axes();
        // Along each of its axes: the thruster, or with flight assist on
        // and no control held, the brake.
        let assist = t.assist > 0.5;
        let push = [(-c.strafe.clamp(-1.0, 1.0), t.side, left), (c.lift.clamp(-1.0, 1.0), t.side, up), (c.thrust.clamp(-1.0, 1.0), t.thrust, ahead)];
        let mut vel = [0.0f32; 3];
        for (ask, power, axis) in push {
            let mut v = dot(self.vel, axis);
            if ask != 0.0 {
                v += ask * power * dt;
            } else if assist {
                v = toward_zero(v, t.brake * dt);
            }
            for k in 0..3 {
                vel[k] += axis[k] * v;
            }
        }
        let speed = dot(vel, vel).sqrt();
        if speed > t.top && speed > 0.0 {
            let k = t.top / speed;
            vel = [vel[0] * k, vel[1] * k, vel[2] * k];
        }
        self.vel = vel;
        for k in 0..3 {
            self.pos[k] += self.vel[k] * dt;
        }
        // Kept between the lowest and the highest level (the zone keeps it
        // inside the width).
        if self.pos[1] < LOW {
            self.pos[1] = LOW;
            self.vel[1] = self.vel[1].max(0.0);
        } else if self.pos[1] > HIGH {
            self.pos[1] = HIGH;
            self.vel[1] = self.vel[1].min(0.0);
        }
        // The nose and the tail: out of boxes; what they ram is pushed and
        // pushes back (half the ship's weight is on each).
        let mut shift = [0.0f32; 3];
        let mut hits = 0;
        for side in [1.0f32, -1.0] {
            let at = [self.pos[0] + ahead[0] * HULL_HALF * side, self.pos[1] + ahead[1] * HULL_HALF * side, self.pos[2] + ahead[2] * HULL_HALF * side];
            let mut c3 = at;
            let touch = zone.bump(&mut c3, HULL_R, self.vel, t.mass * 0.5);
            let into = dot(self.vel, touch.wall).min(0.0);
            for k in 0..3 {
                shift[k] += (c3[k] - at[k]) * 0.5;
                self.vel[k] += touch.recoil[k] * 0.5 - touch.wall[k] * into;
            }
            hits += touch.hits;
        }
        for (p, d) in self.pos.iter_mut().zip(shift) {
            *p += d;
        }
        self.bumps += u32::from(hits > 0);
    }
}

/// The starter's state.
pub struct Spaceship {
    actions: Actions,
    look: LookActions,
    tune: Tune,
    pub craft: Craft,
    /// The camera's own turn: it trails the ship's.
    cam: Quat,
    view: [f32; 3],
    top_speed: f32,
}

/// The touch layout: a stick on the left (strafe, and thrust ahead and
/// back), a look pad on the right to turn; Up, Down and the two rolls as
/// buttons; the pause button.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::two_axis("fly", "strafe", "thrust").dynamic(TouchZone::LEFT_HALF).at(Anchor::BottomLeft, 8.0, 16.0).label("Fly"))
        .look_pad(LookPad::new("look", "aim_x", "aim_y").zone(TouchZone::RIGHT_HALF).sensitivity(LOOK_PAD_SENSITIVITY))
        .button(Button::hold("up", "up", "Up").at(Anchor::BottomRight, 4.0, 28.0))
        .button(Button::hold("down", "down", "Down").at(Anchor::BottomRight, 4.0, 6.0))
        .button(Button::hold("roll_left", "roll_left", "Roll L").at(Anchor::BottomRight, 22.0, 28.0))
        .button(Button::hold("roll_right", "roll_right", "Roll R").at(Anchor::BottomRight, 22.0, 6.0))
        .pause("pause")
}

/// Register the starter under `prefix` (parameters `<prefix>.spaceship.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Spaceship, PluginError> {
    let actions = Actions {
        // Stick up is ahead: the axis is negative ahead, as a stick gives it.
        thrust: action(kit, ActionDef::axis("thrust", &["keys:KeyW/KeyS", "pad:axis:1"]), "Thrust ahead and back.")?,
        strafe: action(kit, ActionDef::axis("strafe", &["keys:KeyA/KeyD", "pad:axis:0"]), "Strafe left and right.")?,
        up: action(kit, ActionDef::button("up", &["key:Space", "pad:button:0"]), "Thrust up.")?,
        down: action(kit, ActionDef::button("down", &["key:KeyC", "pad:button:1"]), "Thrust down.")?,
        roll_left: action(kit, ActionDef::button("roll_left", &["key:KeyQ", "pad:button:4"]), "Roll to the left.")?,
        roll_right: action(kit, ActionDef::button("roll_right", &["key:KeyE", "pad:button:5"]), "Roll to the right.")?,
    };
    let look = look_actions(kit)?;
    kit.touch_controls(touch_layout())?;
    let d = Fly::default();
    let p = |n: &str| format!("{prefix}.spaceship.{n}");
    let tune = Tune {
        thrust: kit.param_f32(ParamDef::f32(&p("thrust"), d.thrust).range(1.0, 60.0).unit("m/s2").describe("The main engines' push, ahead and back"))?,
        side: kit.param_f32(ParamDef::f32(&p("side_thrust"), d.side).range(1.0, 60.0).unit("m/s2").describe("The side thrusters' push: left, right, up and down"))?,
        top: kit.param_f32(ParamDef::f32(&p("top_speed"), d.top).range(2.0, 100.0).unit("m/s").describe("The most speed it is let reach"))?,
        assist: kit.param_f32(ParamDef::f32(&p("flight_assist"), d.assist).range(0.0, 1.0).step(1.0).describe("1: an axis with no control held is braked, so letting go stops the ship; 0: it drifts on"))?,
        brake: kit.param_f32(ParamDef::f32(&p("assist_brake"), d.brake).range(0.5, 60.0).unit("m/s2").describe("How hard the flight assist brakes"))?,
        roll: kit.param_f32(ParamDef::f32(&p("roll_rate"), d.roll).range(0.2, 6.0).unit("rad/s").describe("How fast it rolls"))?,
        mass: kit.param_f32(ParamDef::f32(&p("mass"), d.mass).range(50.0, 20000.0).unit("kg").describe("Its weight against the boxes it hits"))?,
        sens: kit.param_f32(ParamDef::f32(&p("mouse_sens"), 0.1).range(0.01, 1.0).unit("deg/px").describe("Turn per pixel of mouse or look pad"))?,
        rate: kit.param_f32(ParamDef::f32(&p("turn_rate"), 80.0).range(10.0, 360.0).unit("deg/s").describe("Turn rate on the arrow keys and the pad's right stick"))?,
        cam_distance: kit.param_f32(ParamDef::f32(&p("cam_distance"), 9.0).range(2.0, 40.0).unit("m").describe("How far behind the camera sits"))?,
        cam_height: kit.param_f32(ParamDef::f32(&p("cam_height"), 2.4).range(0.0, 15.0).unit("m").describe("How far above the ship (by its own up) the camera sits"))?,
        cam_lag: kit.param_f32(ParamDef::f32(&p("cam_lag"), 6.0).range(0.5, 60.0).unit("1/s").describe("How fast the camera turns after the ship (higher: tighter)"))?,
        fov: kit.param_f32(ParamDef::f32(&p("fov_y"), 60.0).range(20.0, 100.0).unit("deg").describe("The vertical field of view"))?,
    };
    Ok(Spaceship { actions, look, tune, craft: Craft::at(START), cam: LEVEL, view: [9.0, 2.4, FOV_Y], top_speed: 0.0 })
}

/// One run of the script: the thrusters, and the turning in degrees a
/// second (nose left, nose down, roll right).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Auto {
    thrust: f32,
    strafe: f32,
    lift: f32,
    turn: V3,
}

const REST: Auto = Auto { thrust: 0.0, strafe: 0.0, lift: 0.0, turn: [0.0; 3] };
const AHEAD: Auto = Auto { thrust: 1.0, ..REST };

/// The automatic run: full ahead at the gate, then everything let go: the
/// ship coasts through the gate (its boxes are knocked away, spinning) while
/// the flight assist brakes it to a stop in front of the wall of boxes.
/// Then one move on each axis in turn: a strafe to the right, up, a roll to
/// the right and back to level, and a quarter turn to the left with the
/// nose coming up a little; ahead again the new way, and let go: the flight
/// assist stops it. (Turning while still rolled would leave the nose
/// pointing straight up, at nothing but grey: the grid is below.)
const SCRIPT: &[(u32, Auto)] = &[
    (20, REST),
    (107, AHEAD),
    (170, REST),
    (50, Auto { strafe: 1.0, ..REST }),
    (50, Auto { lift: 1.0, ..REST }),
    (60, Auto { turn: [0.0, 0.0, 60.0], ..REST }),
    (60, Auto { turn: [0.0, 0.0, -60.0], ..REST }),
    (90, Auto { turn: [60.0, -10.0, 0.0], ..REST }),
    (60, AHEAD),
    (160, REST),
];

impl Mechanic for Spaceship {
    fn id(&self) -> &'static str {
        "spaceship"
    }

    fn scene(&self) -> Scene {
        Scene::Space
    }

    fn reset(&mut self, _zone: &mut Zone) {
        self.craft = Craft::at(START);
        self.cam = LEVEL;
        self.top_speed = 0.0;
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let (t, sens, rate, lag) = {
            let r = s.world.res::<ParamRegistry>();
            let u = &self.tune;
            self.view = [r.f32(u.cam_distance), r.f32(u.cam_height), r.f32(u.fov)];
            (u.values(&r), r.f32(u.sens), r.f32(u.rate), r.f32(u.cam_lag))
        };
        let controls = match s.auto {
            Some(step) => {
                let a = script_at(SCRIPT, step).unwrap_or_default();
                Controls { thrust: a.thrust, strafe: a.strafe, lift: a.lift, turn: [radians(a.turn[1]) * s.dt, radians(a.turn[0]) * s.dt, radians(a.turn[2]) * s.dt] }
            }
            None => {
                let (left, down) = self.look.turn(s.world, sens, rate, s.dt);
                let i = s.world.res::<Input>();
                let a = self.actions;
                let held = |on: ActionId, off: ActionId| f32::from(u8::from(i.down(on))) - f32::from(u8::from(i.down(off)));
                Controls { thrust: -i.value(a.thrust), strafe: i.value(a.strafe), lift: held(a.up, a.down), turn: [down, left, held(a.roll_right, a.roll_left) * t.roll * s.dt] }
            }
        };
        self.craft.step(s.zone, &controls, &t, s.dt);
        self.top_speed = self.top_speed.max(self.craft.speed());
        // The camera's turn closes on the ship's by the short way round.
        let k = ease(lag, s.dt);
        let q = self.craft.rot;
        let same = self.cam[0] * q[0] + self.cam[1] * q[1] + self.cam[2] * q[2] + self.cam[3] * q[3];
        let sign = if same < 0.0 { -1.0 } else { 1.0 };
        let mut n = self.cam;
        for (n, q) in n.iter_mut().zip(q) {
            *n += (q * sign - *n) * k;
        }
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2] + n[3] * n[3]).sqrt().max(1e-9);
        self.cam = [n[0] / l, n[1] / l, n[2] / l, n[3] / l];
    }

    fn player(&self) -> Player {
        Player { pos: self.craft.pos, on_box: None }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn draw(&self, d: &mut Draw<'_>) {
        // Behind and above the ship by the camera's own axes, so a roll shows.
        let [dist, height, fov] = self.view;
        let (up, ahead) = (rotate(self.cam, [0.0, 1.0, 0.0]), rotate(self.cam, [0.0, 0.0, 1.0]));
        let p = self.craft.pos;
        let eye = [p[0] - ahead[0] * dist + up[0] * height, (p[1] - ahead[1] * dist + up[1] * height).max(MIN_EYE), p[2] - ahead[2] * dist + up[2] * height];
        let target = [p[0] + ahead[0] * 6.0, p[1] + ahead[1] * 6.0, p[2] + ahead[2] * 6.0];
        d.rw.camera = CameraPose { eye, target, up, fov_y_deg: fov };
        ship(d.rw, &d.paint, &Frame { pos: p, rot: self.craft.rot });
        // A mark on the grid straight below, to read its place and height by.
        mark(d.rw, &d.paint, [p[0], 0.01, p[2]], [1.2, 1.2], MARK);
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        let c = &self.craft;
        let [_, up, ahead] = c.axes();
        vec![("top_speed", self.top_speed), ("speed", c.speed()), ("bumps", c.bumps as f32), ("up_y", up[1]), ("ahead_x", ahead[0]), ("ahead_y", ahead[1])]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// Open space, away from every box.
    const OPEN: V3 = [-40.0, 30.0, -40.0];

    fn fly(c: &mut Craft, z: &mut Zone, k: Controls, t: &Fly, seconds: f32) {
        for _ in 0..(seconds * 60.0) as u32 {
            c.step(z, &k, t, DT);
            z.step(DT);
        }
    }

    const REST: Controls = Controls { thrust: 0.0, strafe: 0.0, lift: 0.0, turn: [0.0; 3] };

    #[test]
    fn thrust_adds_velocity_and_only_the_flight_assist_takes_it_away() {
        let mut z = Zone::new(Scene::Space);
        let on = Fly::default();
        let off = Fly { assist: 0.0, ..on };
        // Assist off: it drifts on at the speed it had, for ever.
        let mut c = Craft::at(OPEN);
        fly(&mut c, &mut z, Controls { thrust: 1.0, ..REST }, &off, 1.0);
        assert!((c.vel[2] - 10.0).abs() < 0.05 && c.vel[0] == 0.0 && c.vel[1] == 0.0, "{c:?}");
        let v = c.vel;
        fly(&mut c, &mut z, REST, &off, 2.0);
        assert_eq!(c.vel, v, "nothing slows it");
        // Assist on: let go, and it stops.
        fly(&mut c, &mut z, REST, &on, 1.5);
        assert_eq!(c.vel, [0.0; 3], "braked to a stop");
        // Every direction of its own, and a top speed.
        fly(&mut c, &mut z, Controls { strafe: 1.0, lift: 1.0, ..REST }, &on, 1.0);
        assert!(c.vel[0] < -6.0 && c.vel[1] > 6.0 && c.vel[2].abs() < 1e-3, "to its right (-x) and up: {c:?}");
        let mut c = Craft::at([0.0, 30.0, -50.0]);
        fly(&mut c, &mut z, Controls { thrust: 1.0, ..REST }, &on, 3.0);
        assert!((c.speed() - on.top).abs() < 1e-3, "{}", c.speed());
        // With assist on, a strafe held while the engines are let go keeps the strafe and loses the rest.
        fly(&mut c, &mut z, Controls { strafe: -1.0, ..REST }, &on, 3.5);
        assert!(c.vel[2].abs() < 1e-3 && c.vel[0] > 6.0, "{c:?}");
    }

    #[test]
    fn it_turns_about_all_three_axes_and_thrusts_the_way_it_points() {
        let quarter = core::f32::consts::FRAC_PI_2;
        let turn = |w: V3| {
            let mut c = Craft::at(OPEN);
            for _ in 0..90 {
                c.rot = turned(c.rot, [w[0] / 90.0, w[1] / 90.0, w[2] / 90.0]);
            }
            let l = c.rot.iter().map(|v| v * v).sum::<f32>().sqrt();
            assert!((l - 1.0).abs() < 1e-5, "still a unit turn: {l}");
            c.axes()
        };
        let near = |a: V3, b: V3| (0..3).all(|k| (a[k] - b[k]).abs() < 2e-3);
        // A quarter turn nose left: ahead is now +x (the world's left of +z), up unchanged.
        let [_, up, ahead] = turn([0.0, quarter, 0.0]);
        assert!(near(ahead, [1.0, 0.0, 0.0]) && near(up, [0.0, 1.0, 0.0]), "{ahead:?} {up:?}");
        // A quarter turn nose down: ahead is straight down.
        let [_, up, ahead] = turn([quarter, 0.0, 0.0]);
        assert!(near(ahead, [0.0, -1.0, 0.0]) && near(up, [0.0, 0.0, 1.0]), "{ahead:?} {up:?}");
        // A quarter roll to the right: its left wing points up, ahead unchanged.
        let [left, _, ahead] = turn([0.0, 0.0, quarter]);
        assert!(near(left, [0.0, 1.0, 0.0]) && near(ahead, [0.0, 0.0, 1.0]), "{left:?} {ahead:?}");
        // Nose down a quarter, then thrust: it goes down, as far as the lowest level and no further.
        let mut z = Zone::new(Scene::Space);
        let mut c = Craft::at(OPEN);
        let t = Fly::default();
        fly(&mut c, &mut z, Controls { turn: [quarter / 60.0, 0.0, 0.0], ..REST }, &t, 1.0);
        fly(&mut c, &mut z, Controls { thrust: 1.0, ..REST }, &t, 4.0);
        assert!(c.pos[1] == LOW && c.pos[0] == OPEN[0] && (c.pos[2] - OPEN[2]).abs() < 0.3, "{c:?}");
    }

    #[test]
    fn hanging_boxes_stay_put_until_hit_then_drift_away_and_spin() {
        let mut z = Zone::new(Scene::Space);
        for _ in 0..240 {
            z.step(DT);
        }
        assert_eq!((z.knocked(), z.moved()), (0, 0), "nothing drifts on its own");
        assert!(z.bodies.bodies.iter().all(|b| b.asleep), "every box hangs at rest");
        assert!(z.free_boxes() >= 30);
        // Through the gate: its two cubes and the tall box past them.
        let t = Fly::default();
        let mut c = Craft::at(START);
        fly(&mut c, &mut z, Controls { thrust: 1.0, ..REST }, &t, 2.8);
        fly(&mut c, &mut z, REST, &t, 2.0);
        assert!(c.bumps >= 2 && z.moved() >= 3 && z.knocked() >= 2, "bumps {}, moved {}, spun past 45 degrees {}", c.bumps, z.moved(), z.knocked());
        let gate = z.bodies.bodies[0];
        assert!(!gate.asleep && (gate.ang[0].abs() + gate.ang[1].abs() + gate.ang[2].abs()) > 0.05, "still spinning: {gate:?}");
    }
}
