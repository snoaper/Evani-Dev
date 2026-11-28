//! Flight: a simple plane with throttle, pitch, roll and yaw, that takes off
//! from the runway and lands again. The start of a flying game.
//!
//! * W pushes the nose down and S pulls it up; A D roll; Q E are the rudder;
//!   Shift (or R) opens the throttle and Z (or F) closes it. The throttle is
//!   a lever: it stays where it is left. (Not Ctrl: in a browser Ctrl with W
//!   closes the tab.)
//! * Lift grows with speed. Above the stall speed the plane flies where its
//!   nose points; below it the wings carry less than its weight, it sinks and
//!   the nose drops until it has its speed back.
//! * Roll banks it, and a banked plane turns. With the stick let go it rolls
//!   level again by itself.
//! * On its wheels it speeds up under throttle, steers with the rudder and
//!   lifts off once it is past the stall speed with the stick held back. It
//!   lands on its wheels (or on whatever touches first) and rolls to a stop:
//!   it never goes through the ground, a touchdown never springs it back
//!   into the air (only a pull at flying speed lifts it off again), and
//!   there is nothing to crash into for good.
//! * Flying low into box stacks knocks them over; they slow it a little.
//!
//! The plane is kinematic: a speed along its nose, a sink when lift is
//! short, and four spheres for the zone (the wheels stand, the nose and the
//! two wing tips bump). The airfield's edge is a wall of air: it holds the
//! plane in. Deterministic: the fixed step only.

use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, Stick, TouchLayout};
use evani_physics::bodies::V3;
use evani_physics::collide::trig::{cos, sin};

use crate::camera::{Chase, FOV_Y, action, ease, wrap};
use crate::placeholder::{Frame, PLANE_HALF_SPAN, plane};
use crate::scenes::airfield::RUNWAY_X;
use crate::telemetry::Player;
use crate::zone::{Scene, Touch, Zone};
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where the plane starts: on the runway, near its start.
pub const START: V3 = [RUNWAY_X, 0.0, -130.0];
/// The plane's middle above the point under its wheels (m).
pub const HULL_Y: f32 = 1.1;
/// The wheels' sphere, the nose's and a wing tip's (m).
const GEAR_R: f32 = 0.5;
const HULL_R: f32 = 0.9;
const TIP_R: f32 = 0.5;
/// How far the wheels reach down to stay on the ground (m).
const SNAP: f32 = 0.2;
/// On its wheels: how fast the nose settles back onto its wheel with the
/// stick not held back, and the wings come level (1/s); the speed at which
/// the wheels steer it fully (m/s). Parts of the placeholder's undercarriage,
/// not of how it flies.
const NOSE_SETTLE: f32 = 4.0;
const WINGS_SETTLE: f32 = 6.0;
const TAXI_FULL: f32 = 4.0;
/// The highest it flies by default (m): under the airfield's edge of air,
/// well inside the chase camera's reach.
pub const CEILING: f32 = 90.0;

/// The flight actions.
#[derive(Debug, Clone, Copy)]
pub struct Actions {
    pub pitch: ActionId,
    pub roll: ActionId,
    pub yaw: ActionId,
    pub throttle_up: ActionId,
    pub throttle_down: ActionId,
}

/// The flight values, as numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fly {
    /// Full throttle's push (m/s2) and the share of its speed the air takes
    /// each second: the top speed is the one over the other.
    pub thrust: f32,
    pub drag: f32,
    /// Below this speed the wings carry less than the plane's weight (m/s).
    pub stall: f32,
    /// The pull down (m/s2).
    pub gravity: f32,
    /// How fast the stick tilts, banks and the rudder turns it (rad/s).
    pub pitch_rate: f32,
    pub roll_rate: f32,
    pub yaw_rate: f32,
    /// How fast a full bank turns it (rad/s).
    pub bank_turn: f32,
    /// How fast it rolls level with the stick let go (1/s).
    pub level: f32,
    /// How fast the nose drops in a stall (rad/s).
    pub stall_drop: f32,
    /// How fast the sink dies away once the wings carry it again (1/s).
    pub recover: f32,
    /// The most it banks and the most its nose tilts up or down in the air,
    /// and the most the nose lifts on its wheels for take-off (rad).
    pub max_bank: f32,
    pub max_pitch: f32,
    pub rotate: f32,
    /// The highest it flies (m).
    pub ceiling: f32,
    /// How fast the throttle lever moves (1/s).
    pub lever: f32,
    /// What stops it on its wheels with the throttle closed (m/s2).
    pub rolling: f32,
    /// How fast it steers on the ground (rad/s).
    pub taxi: f32,
    /// Its weight against the boxes (kg).
    pub mass: f32,
}

impl Default for Fly {
    fn default() -> Self {
        Self {
            thrust: 9.0,
            drag: 0.3,
            stall: 14.0,
            gravity: 9.81,
            pitch_rate: 0.9,
            roll_rate: 1.6,
            yaw_rate: 0.5,
            bank_turn: 0.9,
            level: 1.2,
            stall_drop: 0.8,
            recover: 3.0,
            max_bank: 1.1,
            max_pitch: 1.1,
            rotate: 0.3,
            ceiling: CEILING,
            lever: 0.8,
            rolling: 3.0,
            taxi: 0.9,
            mass: 600.0,
        }
    }
}

/// The flight values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct Tune {
    thrust: F32Param,
    drag: F32Param,
    stall: F32Param,
    gravity: F32Param,
    pitch_rate: F32Param,
    roll_rate: F32Param,
    yaw_rate: F32Param,
    bank_turn: F32Param,
    level: F32Param,
    stall_drop: F32Param,
    recover: F32Param,
    max_bank: F32Param,
    max_pitch: F32Param,
    rotate: F32Param,
    ceiling: F32Param,
    lever: F32Param,
    rolling: F32Param,
    taxi: F32Param,
    mass: F32Param,
    cam_distance: F32Param,
    cam_height: F32Param,
    cam_lag: F32Param,
    fov: F32Param,
}

impl Tune {
    fn values(&self, r: &ParamRegistry) -> Fly {
        Fly {
            thrust: r.f32(self.thrust),
            drag: r.f32(self.drag),
            stall: r.f32(self.stall),
            gravity: r.f32(self.gravity),
            pitch_rate: r.f32(self.pitch_rate),
            roll_rate: r.f32(self.roll_rate),
            yaw_rate: r.f32(self.yaw_rate),
            bank_turn: r.f32(self.bank_turn),
            level: r.f32(self.level),
            stall_drop: r.f32(self.stall_drop),
            recover: r.f32(self.recover),
            max_bank: r.f32(self.max_bank),
            max_pitch: r.f32(self.max_pitch),
            rotate: r.f32(self.rotate),
            ceiling: r.f32(self.ceiling),
            lever: r.f32(self.lever),
            rolling: r.f32(self.rolling),
            taxi: r.f32(self.taxi),
            mass: r.f32(self.mass),
        }
    }
}

/// What the pilot (or the script) asks of the plane this step, each -1 to 1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Controls {
    /// Nose down (-1) to nose up (1).
    pub pitch: f32,
    /// Roll left (-1) to right (1).
    pub roll: f32,
    /// Rudder left (-1) to right (1).
    pub yaw: f32,
    /// Close (-1) or open (1) the throttle.
    pub throttle: f32,
}

/// The plane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plane {
    /// The point under its wheels (m): on the ground, the ground.
    pub pos: V3,
    /// Its heading, how far its nose is up and how far it is banked to the
    /// right (radians).
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    /// Its speed along its nose (m/s).
    pub speed: f32,
    /// How fast it sinks for want of lift (m/s, zero or below).
    pub sink: f32,
    /// The throttle lever, 0 to 1.
    pub throttle: f32,
    /// Its velocity (m/s).
    pub vel: V3,
    /// On its wheels (or resting on whatever touched).
    pub grounded: bool,
    /// In the air below the stall speed: the wings carry less than its
    /// weight, it sinks and the nose drops (a game's stall warning).
    pub stalled: bool,
    /// The free box it rests on.
    pub on_box: Option<usize>,
    /// Times it came down, and the fastest it was sinking when it did (m/s).
    pub landings: u32,
    pub touchdown: f32,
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

/// What a touch does to a velocity: what it pushed pushes back, and it stops
/// against a wall.
fn hit(v: &mut V3, t: &Touch) {
    let into = (v[0] * t.wall[0] + v[1] * t.wall[1] + v[2] * t.wall[2]).min(0.0);
    for (v, (recoil, wall)) in v.iter_mut().zip(t.recoil.into_iter().zip(t.wall)) {
        *v += recoil - wall * into;
    }
}

impl Plane {
    /// Standing at `pos`, heading `yaw`.
    pub fn at(pos: V3, yaw: f32) -> Self {
        Self { pos, yaw, pitch: 0.0, roll: 0.0, speed: 0.0, sink: 0.0, throttle: 0.0, vel: [0.0; 3], grounded: true, stalled: false, on_box: None, landings: 0, touchdown: 0.0 }
    }

    /// Where its nose points.
    pub fn forward(&self) -> V3 {
        let c = cos(self.pitch);
        [sin(self.yaw) * c, sin(self.pitch), cos(self.yaw) * c]
    }

    /// Its middle and how it is turned.
    pub fn frame(&self) -> Frame {
        Frame::tilted([self.pos[0], self.pos[1] + HULL_Y, self.pos[2]], self.yaw, self.pitch, self.roll)
    }

    /// The share of its weight the wings carry at this speed (0 to 1).
    pub fn lift(&self, stall: f32) -> f32 {
        let s = (self.speed / stall.max(1.0)).clamp(0.0, 1.0);
        s * s
    }

    /// One fixed step.
    pub fn step(&mut self, zone: &mut Zone, c: &Controls, t: &Fly, dt: f32) {
        let lift = self.lift(t.stall);
        // The controls bite with the air over them.
        let bite = (self.speed / t.stall.max(1.0)).clamp(0.0, 1.0);
        let (cp, cr, cy) = (c.pitch.clamp(-1.0, 1.0), c.roll.clamp(-1.0, 1.0), c.yaw.clamp(-1.0, 1.0));
        self.throttle = (self.throttle + c.throttle.clamp(-1.0, 1.0) * t.lever * dt).clamp(0.0, 1.0);
        if self.grounded {
            // On its wheels: the nose lifts only so far, the wings stay
            // level, the rudder (or the stick) steers it once it rolls.
            self.pitch = (self.pitch + cp * t.pitch_rate * bite * dt).clamp(0.0, t.rotate.max(0.0));
            if cp <= 0.0 {
                self.pitch -= self.pitch * ease(NOSE_SETTLE, dt);
            }
            self.roll -= self.roll * ease(WINGS_SETTLE, dt);
            self.yaw = wrap(self.yaw - (cy + cr).clamp(-1.0, 1.0) * t.taxi * (self.speed / TAXI_FULL).clamp(0.0, 1.0) * dt);
            self.sink = 0.0;
        } else {
            // In the air: short of lift the nose drops; a bank turns it.
            let (max_pitch, max_bank) = (t.max_pitch.max(0.0), t.max_bank.max(0.0));
            self.pitch = (self.pitch + (cp * t.pitch_rate * bite - t.stall_drop * (1.0 - lift)) * dt).clamp(-max_pitch, max_pitch);
            self.roll = (self.roll + cr * t.roll_rate * bite * dt).clamp(-max_bank, max_bank);
            // It rolls level by itself as far as the stick is let go (a
            // half-held stick holds half the pull back to level).
            self.roll -= self.roll * ease(t.level, dt) * (1.0 - cr.abs());
            self.yaw = wrap(self.yaw - (cy * t.yaw_rate * bite + t.bank_turn * sin(self.roll) * lift) * dt);
            // What the wings don't carry pulls it down; with the lift back, the sink dies away.
            self.sink = (self.sink - t.gravity * (1.0 - lift) * dt) * (1.0 - ease(t.recover, dt) * lift);
        }
        // Along the nose: the throttle against the air, and against the climb.
        let climb = if self.grounded { 0.0 } else { t.gravity * sin(self.pitch) };
        self.speed += (t.thrust * self.throttle - t.drag * self.speed - climb) * dt;
        if self.grounded && self.throttle <= 0.0 {
            self.speed = toward_zero(self.speed, t.rolling * dt);
        }
        self.speed = self.speed.max(0.0);
        let f = self.forward();
        let mut vel = [f[0] * self.speed, f[1] * self.speed + self.sink, f[2] * self.speed];
        if self.grounded && (lift < 1.0 || cp <= 0.0) {
            // Not flying yet, or the stick is not held back: it stays on its
            // wheels. Only a pull at flying speed lifts it off, so a
            // touchdown above the stall speed with the nose still up settles
            // onto the wheels instead of springing back into the air.
            vel[1] = vel[1].min(0.0);
        }
        for (p, v) in self.pos.iter_mut().zip(vel) {
            *p += v * dt;
        }
        if self.pos[1] > t.ceiling {
            self.pos[1] = t.ceiling;
            self.pitch = self.pitch.min(0.0);
        }

        // The wheels stand on the ground and on box tops; the nose and the
        // wing tips are kept out of everything. Whatever touches the ground
        // on the way down lands it.
        let reach = if self.grounded && vel[1] <= 0.0 { SNAP } else { 0.0 };
        let mut wheels = [self.pos[0], self.pos[1] + GEAR_R - reach, self.pos[2]];
        let w = zone.stand(&mut wheels, GEAR_R, vel, t.mass);
        if !w.grounded {
            wheels[1] += reach;
        }
        self.pos = [wheels[0], wheels[1] - GEAR_R, wheels[2]];
        let down = vel[1] <= 0.0;
        let mut landed = w.grounded && down;
        // On the ground itself, not on a box it clipped: only that is a landing.
        let mut on_ground = landed && w.on_box.is_none();
        let mut v = vel;
        hit(&mut v, &w);
        let fr = self.frame();
        let span = PLANE_HALF_SPAN - TIP_R;
        for (local, r) in [([0.0, 0.0, 1.3], HULL_R), ([span, 0.1, 0.3], TIP_R), ([-span, 0.1, 0.3], TIP_R)] {
            let at = fr.point(local);
            let mut c3 = at;
            let touch = zone.bump(&mut c3, r, v, t.mass);
            for k in 0..3 {
                self.pos[k] += c3[k] - at[k];
            }
            landed |= touch.grounded && down;
            on_ground |= touch.grounded && down && touch.on_box.is_none();
            hit(&mut v, &touch);
        }
        // Only what the touches changed counts against its speed: held on its
        // wheels with the nose up, its velocity is flatter than its nose, and
        // that must not cost it speed.
        let lost = (v[0] - vel[0]) * f[0] + (v[1] - vel[1]) * f[1] + (v[2] - vel[2]) * f[2];
        self.speed = (self.speed + lost).max(0.0);
        if landed {
            if !self.grounded && on_ground {
                self.landings += 1;
                self.touchdown = self.touchdown.max(-vel[1]);
            }
            self.pitch = self.pitch.max(0.0);
            self.sink = 0.0;
        }
        self.grounded = landed;
        self.stalled = !landed && self.speed < t.stall;
        self.on_box = if landed { w.on_box } else { None };
        self.vel = v;
    }
}

/// What the run showed of the spec, for its report: the fastest it went,
/// its time in the air, its stalls and how far the nose fell in them, its
/// steepest bank, and the lowest the point under its wheels got (never
/// under the ground).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Log {
    pub top_speed: f32,
    pub airborne_s: f32,
    pub stalls: u32,
    pub stall_nose_drop: f32,
    pub max_bank: f32,
    pub lowest: f32,
    /// The nose's pitch as the current stall began.
    stall_from: Option<f32>,
}

impl Default for Log {
    fn default() -> Self {
        Self { top_speed: 0.0, airborne_s: 0.0, stalls: 0, stall_nose_drop: 0.0, max_bank: 0.0, lowest: f32::MAX, stall_from: None }
    }
}

impl Log {
    /// Take one step's plane in.
    pub fn observe(&mut self, p: &Plane, dt: f32) {
        self.top_speed = self.top_speed.max(p.speed);
        if !p.grounded {
            self.airborne_s += dt;
        }
        self.max_bank = self.max_bank.max(p.roll.abs());
        self.lowest = self.lowest.min(p.pos[1]);
        self.stall_from = match (p.stalled, self.stall_from) {
            (true, None) => {
                self.stalls += 1;
                Some(p.pitch)
            }
            (true, Some(from)) => {
                self.stall_nose_drop = self.stall_nose_drop.max(from - p.pitch);
                Some(from)
            }
            (false, _) => None,
        };
    }
}

/// The starter's state.
pub struct Flight {
    actions: Actions,
    tune: Tune,
    pub plane: Plane,
    pub cam: Chase,
    view: [f32; 3],
    pub log: Log,
}

/// The touch layout: the stick on the left (roll and pitch); the throttle up
/// and down and the rudder left and right on the right; the pause button.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::two_axis("stick", "roll", "pitch").at(Anchor::BottomLeft, 8.0, 16.0).label("Stick"))
        .button(Button::hold("throttle_up", "throttle_up", "Thr +").primary().at(Anchor::BottomRight, 4.0, 6.0))
        .button(Button::hold("throttle_down", "throttle_down", "Thr -").at(Anchor::BottomRight, 22.0, 6.0))
        .button(Button::hold("yaw_right", "yaw", "Yaw R").at(Anchor::BottomRight, 4.0, 28.0))
        .button(Button::hold("yaw_left", "yaw", "Yaw L").value(-1.0).at(Anchor::BottomRight, 22.0, 28.0))
        .pause("pause")
}

/// Register the starter under `prefix` (parameters `<prefix>.flight.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Flight, PluginError> {
    let actions = Actions {
        pitch: action(kit, ActionDef::axis("pitch", &["keys:KeyW/KeyS", "pad:axis:1"]), "Pitch: forward pushes the nose down, back pulls it up.")?,
        roll: action(kit, ActionDef::axis("roll", &["keys:KeyA/KeyD", "pad:axis:0"]), "Roll left and right.")?,
        yaw: action(kit, ActionDef::axis("yaw", &["keys:KeyQ/KeyE", "pad:axis:2"]), "Rudder left and right.")?,
        throttle_up: action(kit, ActionDef::button("throttle_up", &["key:ShiftLeft", "key:ShiftRight", "key:KeyR", "pad:button:7"]), "Open the throttle (it stays where it is left).")?,
        throttle_down: action(kit, ActionDef::button("throttle_down", &["key:KeyZ", "key:KeyF", "pad:button:6"]), "Close the throttle.")?,
    };
    kit.touch_controls(touch_layout())?;
    let d = Fly::default();
    let p = |n: &str| format!("{prefix}.flight.{n}");
    let tune = Tune {
        thrust: kit.param_f32(ParamDef::f32(&p("thrust"), d.thrust).range(1.0, 40.0).unit("m/s2").describe("Full throttle's push (the top speed is this over the drag)"))?,
        drag: kit.param_f32(ParamDef::f32(&p("drag"), d.drag).range(0.02, 2.0).unit("1/s").describe("Share of its speed the air takes each second"))?,
        stall: kit.param_f32(ParamDef::f32(&p("stall_speed"), d.stall).range(2.0, 60.0).unit("m/s").describe("Below this speed the wings carry less than its weight: it sinks and the nose drops"))?,
        gravity: kit.param_f32(ParamDef::f32(&p("gravity"), d.gravity).range(1.0, 30.0).unit("m/s2").describe("The pull down on the plane"))?,
        pitch_rate: kit.param_f32(ParamDef::f32(&p("pitch_rate"), d.pitch_rate).range(0.1, 4.0).unit("rad/s").describe("How fast the stick lifts and lowers the nose"))?,
        roll_rate: kit.param_f32(ParamDef::f32(&p("roll_rate"), d.roll_rate).range(0.1, 6.0).unit("rad/s").describe("How fast the stick banks it"))?,
        yaw_rate: kit.param_f32(ParamDef::f32(&p("yaw_rate"), d.yaw_rate).range(0.0, 3.0).unit("rad/s").describe("How fast the rudder turns it in the air"))?,
        bank_turn: kit.param_f32(ParamDef::f32(&p("bank_turn"), d.bank_turn).range(0.0, 4.0).unit("rad/s").describe("How fast a full bank turns it"))?,
        level: kit.param_f32(ParamDef::f32(&p("level_rate"), d.level).range(0.0, 10.0).unit("1/s").describe("How fast it rolls level with the stick let go (0: it holds its bank)"))?,
        stall_drop: kit.param_f32(ParamDef::f32(&p("stall_drop"), d.stall_drop).range(0.0, 4.0).unit("rad/s").describe("How fast the nose drops in a stall"))?,
        recover: kit.param_f32(ParamDef::f32(&p("sink_recovery"), d.recover).range(0.2, 20.0).unit("1/s").describe("How fast the sink dies away once the wings carry it again (higher: it stops sinking sooner after a stall)"))?,
        max_bank: kit.param_f32(ParamDef::f32(&p("max_bank"), d.max_bank).range(0.1, 1.5).unit("rad").describe("The steepest it banks (a steeper bank turns it faster)"))?,
        max_pitch: kit.param_f32(ParamDef::f32(&p("max_pitch"), d.max_pitch).range(0.1, 1.5).unit("rad").describe("The most its nose tilts up or down in the air"))?,
        rotate: kit.param_f32(ParamDef::f32(&p("rotate_angle"), d.rotate).range(0.05, 0.6).unit("rad").describe("The most the nose lifts on its wheels for take-off"))?,
        ceiling: kit.param_f32(ParamDef::f32(&p("ceiling"), d.ceiling).range(10.0, 400.0).unit("m").describe("The highest it flies"))?,
        lever: kit.param_f32(ParamDef::f32(&p("throttle_rate"), d.lever).range(0.1, 5.0).unit("1/s").describe("How fast the throttle lever moves"))?,
        rolling: kit.param_f32(ParamDef::f32(&p("wheel_brake"), d.rolling).range(0.0, 20.0).unit("m/s2").describe("What stops it on its wheels with the throttle closed"))?,
        taxi: kit.param_f32(ParamDef::f32(&p("taxi_turn"), d.taxi).range(0.0, 4.0).unit("rad/s").describe("How fast it steers on the ground"))?,
        mass: kit.param_f32(ParamDef::f32(&p("mass"), d.mass).range(50.0, 5000.0).unit("kg").describe("Its weight against the boxes it hits"))?,
        cam_distance: kit.param_f32(ParamDef::f32(&p("cam_distance"), 13.0).range(3.0, 40.0).unit("m").describe("How far behind the chase camera sits"))?,
        cam_height: kit.param_f32(ParamDef::f32(&p("cam_height"), 4.0).range(0.5, 20.0).unit("m").describe("How high the chase camera sits"))?,
        cam_lag: kit.param_f32(ParamDef::f32(&p("cam_lag"), 3.0).range(0.5, 30.0).unit("1/s").describe("How fast the camera swings round behind the plane (higher: tighter)"))?,
        fov: kit.param_f32(ParamDef::f32(&p("fov_y"), FOV_Y).range(20.0, 100.0).unit("deg").describe("The vertical field of view"))?,
    };
    Ok(Flight { actions, tune, plane: Plane::at(START, 0.0), cam: Chase::behind(START, 0.0), view: [13.0, 4.0, FOV_Y], log: Log::default() })
}

const HOLD: Controls = Controls { pitch: 0.0, roll: 0.0, yaw: 0.0, throttle: 0.0 };
const PULL: Controls = Controls { pitch: 1.0, ..HOLD };
const PUSH: Controls = Controls { pitch: -1.0, ..HOLD };

/// The automatic run, every spec line in turn (the story test below holds it
/// to these words):
///
/// 1. Take-off: open the throttle and roll down the runway; at flying speed
///    pull the nose up, lift off and level out low.
/// 2. The row: fly through the row of stacks past the runway's end, low
///    enough to knock boxes over; climb a little.
/// 3. The turn: bank right and hold it, so it turns back, then roll level.
/// 4. The stall: pull the nose up and close the throttle; the speed bleeds
///    away below the stall speed and, with the stick let go, the nose drops
///    by itself and it sinks. Open the throttle in the dive, and once the
///    speed is back pull out, well above the ground.
/// 5. The landing: a steady descent with the throttle part closed, a flare
///    a metre up with the throttle closed; it floats, slows below the stall
///    speed and settles onto its wheels (a soft touchdown, no bounce) and
///    rolls to a stop on the open ground.
const SCRIPT: &[(u32, Controls)] = &[
    // 1. Take-off.
    (20, HOLD),
    (75, Controls { throttle: 1.0, ..HOLD }),
    (120, HOLD),
    (12, PULL),
    (12, HOLD),
    (12, PUSH),
    // 2. Low through the row, then up a little.
    (270, HOLD),
    (16, PULL),
    (30, HOLD),
    (16, PUSH),
    (105, HOLD),
    // 3. The turn back.
    (230, Controls { roll: 1.0, ..HOLD }),
    (41, Controls { roll: -1.0, ..HOLD }),
    // 4. The stall and the way out of it.
    (30, PULL),
    (75, Controls { throttle: -1.0, ..HOLD }),
    (120, HOLD),
    (60, Controls { throttle: 1.0, ..HOLD }),
    (15, HOLD),
    (40, PULL),
    // 5. The approach, the flare, the touchdown and the roll out.
    (7, PUSH),
    (23, Controls { throttle: -1.0, ..HOLD }),
    (174, HOLD),
    (11, PULL),
    (60, Controls { throttle: -1.0, ..HOLD }),
    (300, HOLD),
];

impl Mechanic for Flight {
    fn id(&self) -> &'static str {
        "flight"
    }

    fn scene(&self) -> Scene {
        Scene::Airfield
    }

    fn reset(&mut self, _zone: &mut Zone) {
        self.plane = Plane::at(START, 0.0);
        self.cam = Chase::behind(START, 0.0);
        self.log = Log::default();
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let (t, lag) = {
            let r = s.world.res::<ParamRegistry>();
            self.view = [r.f32(self.tune.cam_distance), r.f32(self.tune.cam_height), r.f32(self.tune.fov)];
            (self.tune.values(&r), r.f32(self.tune.cam_lag))
        };
        let controls = match s.auto {
            Some(step) => script_at(SCRIPT, step).unwrap_or_default(),
            None => {
                let i = s.world.res::<Input>();
                let a = self.actions;
                Controls { pitch: i.value(a.pitch), roll: i.value(a.roll), yaw: i.value(a.yaw), throttle: f32::from(u8::from(i.down(a.throttle_up))) - f32::from(u8::from(i.down(a.throttle_down))) }
            }
        };
        self.plane.step(s.zone, &controls, &t, s.dt);
        self.log.observe(&self.plane, s.dt);
        self.cam.follow(self.plane.pos, self.plane.yaw, lag, s.dt);
    }

    fn player(&self) -> Player {
        Player { pos: self.plane.pos, on_box: self.plane.on_box }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn draw(&self, d: &mut Draw<'_>) {
        d.rw.camera = self.cam.pose(self.view[0], self.view[1], self.view[2]);
        plane(d.rw, &d.paint, &self.plane.frame());
        // Its shadow on the ground, to read its height by.
        d.rw.draw_blob_cast([self.plane.pos[0], 0.0, self.plane.pos[2]], 2.6, 1.0);
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        let (p, l) = (&self.plane, &self.log);
        vec![
            ("top_speed", l.top_speed),
            ("speed", p.speed),
            ("airborne_s", l.airborne_s),
            ("stalls", l.stalls as f32),
            ("stall_nose_drop", l.stall_nose_drop),
            ("max_bank", l.max_bank),
            ("lowest", if l.lowest == f32::MAX { 0.0 } else { l.lowest }),
            ("landings", p.landings as f32),
            ("touchdown", p.touchdown),
            ("on_wheels", f32::from(u8::from(p.grounded))),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn fly(p: &mut Plane, z: &mut Zone, c: Controls, seconds: f32) {
        let t = Fly::default();
        for _ in 0..(seconds * 60.0) as u32 {
            p.step(z, &c, &t, DT);
            z.step(DT);
        }
    }

    /// In the air, level, at `speed`, over open ground, with room to turn
    /// right (towards -x) without reaching the airfield's edge.
    fn airborne(speed: f32, height: f32) -> Plane {
        let mut p = Plane::at([60.0, height, -100.0], 0.0);
        p.grounded = false;
        p.speed = speed;
        p.throttle = 1.0;
        p
    }

    #[test]
    fn it_takes_off_from_the_runway_under_throttle_and_not_below_the_stall_speed() {
        let mut z = Zone::new(Scene::Airfield);
        let mut p = Plane::at(START, 0.0);
        // Nose up from the start, throttle opening: it stays on its wheels until it has the speed.
        let up = Controls { pitch: 1.0, throttle: 1.0, ..HOLD };
        let mut left_at = None;
        let t = Fly::default();
        for k in 0..600 {
            p.step(&mut z, &up, &t, DT);
            if !p.grounded && left_at.is_none() {
                left_at = Some((k, p.speed));
            }
        }
        let (_, speed) = left_at.expect("it took off");
        assert!(speed >= 14.0 - 0.3, "not before the stall speed: {speed}");
        assert!(p.pos[1] > 5.0 && p.pos[2] > START[2] + 30.0, "{p:?}");
    }

    #[test]
    fn lift_grows_with_speed_and_below_the_stall_speed_the_nose_drops() {
        let t = Fly::default();
        let mut p = airborne(20.0, 40.0);
        assert_eq!(p.lift(t.stall), 1.0);
        p.speed = 7.0;
        assert!((p.lift(t.stall) - 0.25).abs() < 1e-6);
        // Level at full throttle above the stall speed: it holds its height.
        let mut z = Zone::new(Scene::Airfield);
        let mut p = airborne(22.0, 40.0);
        fly(&mut p, &mut z, HOLD, 2.0);
        assert!((p.pos[1] - 40.0).abs() < 0.05 && p.pitch == 0.0, "{p:?}");
        // Slow, throttle closed: it sinks and the nose goes down.
        let mut p = airborne(8.0, 40.0);
        p.throttle = 0.0;
        fly(&mut p, &mut z, HOLD, 1.0);
        assert!(p.pitch < -0.2 && p.pos[1] < 39.0, "{p:?}");
        // Nose down, it picks its speed up again and the sink dies away.
        fly(&mut p, &mut z, Controls { throttle: 1.0, ..HOLD }, 4.0);
        assert!(p.speed > 14.0 && p.sink > -0.5, "{p:?}");
    }

    #[test]
    fn a_banked_plane_turns_and_rolls_level_when_the_stick_is_let_go() {
        let mut z = Zone::new(Scene::Airfield);
        let mut p = airborne(24.0, 40.0);
        fly(&mut p, &mut z, Controls { roll: 1.0, ..HOLD }, 1.0);
        assert!(p.roll > 0.9, "banked to the right: {}", p.roll);
        let before = p.yaw;
        fly(&mut p, &mut z, Controls { roll: 1.0, ..HOLD }, 1.0);
        assert!(wrap(p.yaw - before) < -0.5, "a right bank lowers the heading: {} to {}", before, p.yaw);
        fly(&mut p, &mut z, HOLD, 3.0);
        assert!(p.roll.abs() < 0.05, "{}", p.roll);
        // The rudder alone turns it too, less. (Still at flying speed and
        // inside the airfield: at its edge it is held and the rudder has
        // little air to bite on.)
        use crate::scenes::airfield::HALF;
        assert!(p.speed > 20.0 && p.pos[0].abs() < HALF - 40.0 && p.pos[2].abs() < HALF - 40.0, "room to fly on: {p:?}");
        let before = p.yaw;
        fly(&mut p, &mut z, Controls { yaw: -1.0, ..HOLD }, 1.0);
        let turned = wrap(p.yaw - before);
        assert!(turned > 0.3 && turned < 0.6, "left rudder raises the heading, by less than a bank does: {turned} ({p:?})");
    }

    #[test]
    fn it_lands_without_going_through_the_ground_and_rolls_to_a_stop() {
        let mut z = Zone::new(Scene::Airfield);
        // A steep, fast descent into open ground.
        let mut p = airborne(22.0, 6.0);
        p.throttle = 0.0;
        p.pitch = -0.5;
        let t = Fly::default();
        let mut lowest = f32::MAX;
        for _ in 0..900 {
            p.step(&mut z, &HOLD, &t, DT);
            lowest = lowest.min(p.pos[1]);
        }
        assert!(lowest > -1e-3, "never under the ground: {lowest}");
        assert!(p.grounded && p.landings >= 1 && p.touchdown > 1.0, "{p:?}");
        assert!(p.speed == 0.0 && p.pitch >= 0.0 && p.pos[1].abs() < 1e-3, "stopped on its wheels: {p:?}");
    }

    #[test]
    fn a_touchdown_above_the_stall_speed_settles_on_its_wheels_and_only_a_pull_lifts_it_off_again() {
        let mut z = Zone::new(Scene::Airfield);
        let t = Fly::default();
        // Coming down at flying speed with the nose still a little up (a
        // flare that met the ground early), the stick let go.
        let mut p = airborne(20.0, 0.15);
        p.throttle = 0.3;
        p.pitch = 0.05;
        p.sink = -3.0;
        let mut touched = None;
        for k in 0..60 {
            p.step(&mut z, &HOLD, &t, DT);
            z.step(DT);
            if p.grounded && touched.is_none() {
                touched = Some(k);
            }
            if touched.is_some() {
                assert!(p.grounded && p.pos[1].abs() < 1e-3, "step {k}: it sprang back into the air: {p:?}");
            }
        }
        assert!(touched.is_some() && p.landings == 1, "it came down: {p:?}");
        assert!(p.speed > t.stall, "still at flying speed, and still on its wheels: {p:?}");
        // At flying speed a pull is the pilot's own touch-and-go.
        fly(&mut p, &mut z, PULL, 0.5);
        assert!(!p.grounded && p.pos[1] > 0.5, "{p:?}");
    }

    #[test]
    fn every_flight_value_is_a_live_parameter_with_a_range_a_unit_and_what_it_does() {
        use evani_core::App;
        use evani_core::params::ParamValue;
        use evani_core::play::PlayMode;

        use crate::MechanicsKit;
        use crate::telemetry::Telemetry;

        let mut a = App::new("t").with_play_mode(PlayMode::FreeRoam).with_kit(MechanicsKit::starter("flight"));
        a.start();
        {
            let reg = a.world.res::<ParamRegistry>();
            let mine: Vec<_> = reg.defs().iter().filter(|d| d.name.starts_with("kit.mechanics.flight.")).collect();
            for n in ["thrust", "drag", "stall_speed", "gravity", "pitch_rate", "roll_rate", "yaw_rate", "bank_turn", "level_rate", "stall_drop", "sink_recovery", "max_bank", "max_pitch", "rotate_angle", "ceiling", "throttle_rate", "wheel_brake", "taxi_turn", "mass", "cam_distance", "cam_height", "cam_lag", "fov_y"] {
                assert!(mine.iter().any(|d| d.name == format!("kit.mechanics.flight.{n}")), "{n} is a parameter");
            }
            for d in &mine {
                assert!(d.min > f32::MIN && d.max < f32::MAX && d.min < d.max, "{} has a range", d.name);
                assert!(!d.unit.is_empty() && !d.description.is_empty(), "{} has a unit and says what it does", d.name);
            }
        }
        // Two of them, each changed live in a game of its own, hold the
        // automatic run: a shallower bank, and a low ceiling.
        let run = |name: &str, v: f32| {
            let mut a = App::new("t").with_play_mode(PlayMode::FreeRoam).with_kit(MechanicsKit::starter("flight"));
            a.start();
            {
                let mut r = a.world.res_mut::<ParamRegistry>();
                r.set_by_name(name, ParamValue::F32(v)).unwrap();
                r.set_by_name("kit.mechanics.autoplay", ParamValue::F32(1.0)).unwrap();
            }
            for _ in 0..3000 {
                a.run_headless(1, 1000.0 / 60.0);
                if a.world.res::<Telemetry>().done {
                    break;
                }
            }
            let t = a.world.res::<Telemetry>().clone();
            assert!(t.done, "{name}: the script ended");
            t
        };
        let t = run("kit.mechanics.flight.max_bank", 0.4);
        let bank = t.extra.iter().find(|e| e.0 == "max_bank").map(|e| e.1).unwrap();
        assert!(bank <= 0.4 + 1e-5 && bank > 0.35, "banked to the limit and no further: {bank}");
        let t = run("kit.mechanics.flight.ceiling", 12.0);
        assert!(t.max_height_m <= 12.0 + 1e-3 && t.max_height_m > 11.0, "up to the ceiling and no higher: {}", t.max_height_m);
    }

    /// The script itself, leg by leg, held to its own words (printed with
    /// `--nocapture` to tune it).
    #[test]
    fn the_script_takes_off_flies_through_the_row_turns_back_stalls_recovers_and_lands() {
        use crate::scenes::airfield::{HALF, ROW_Z};
        let mut z = Zone::new(Scene::Airfield);
        let mut p = Plane::at(START, 0.0);
        let mut log = Log::default();
        let t = Fly::default();
        let (mut step, mut flew, mut low_pass) = (0u32, 0u32, f32::MAX);
        // Where the first stall began and where it flew again (heights), and
        // whether the stick was let go all through it.
        let (mut stall_at, mut flying_again, mut hands_off) = (None, None, true);
        for (leg, (n, c)) in SCRIPT.iter().enumerate() {
            for _ in 0..*n {
                let before = p.pos[2];
                p.step(&mut z, c, &t, DT);
                z.step(DT);
                log.observe(&p, DT);
                flew += u32::from(!p.grounded);
                if before < ROW_Z && p.pos[2] >= ROW_Z && low_pass == f32::MAX {
                    low_pass = p.pos[1];
                }
                if p.stalled && stall_at.is_none() {
                    stall_at = Some(p.pos[1]);
                }
                if stall_at.is_some() && flying_again.is_none() {
                    hands_off &= c.pitch == 0.0;
                    if !p.stalled && !p.grounded {
                        flying_again = Some(p.pos[1]);
                    }
                }
                assert!(p.pos[0].abs() <= HALF && p.pos[2].abs() <= HALF && p.pos[1] > -1e-3, "leg {leg}: {p:?}");
            }
            step += n;
            println!("leg {leg:2} to step {step:4}: pos {:7.1} {:5.2} {:7.1}  yaw {:6.3} pitch {:6.3} roll {:6.3}  speed {:5.2} sink {:6.2} thr {:4.2} {}  knocked {}", p.pos[0], p.pos[1], p.pos[2], p.yaw, p.pitch, p.roll, p.speed, p.sink, p.throttle, if p.grounded { "on wheels" } else { "flying" }, z.knocked());
        }
        println!("low pass {low_pass}, flew {flew} steps, stall from {stall_at:?} to {flying_again:?}, {log:?}, landings {} hardest {}", p.landings, p.touchdown);
        // 1 and 2: off the runway, low through the row.
        assert!(flew > 600, "it flew: {flew} steps in the air");
        assert!(low_pass > 0.5 && low_pass < 2.6, "through the row low, off the ground: {low_pass}");
        assert!(z.knocked() >= 1, "the row was hit");
        // 3: a held bank turned it back.
        assert!(log.max_bank > 1.0, "banked: {}", log.max_bank);
        assert!((wrap(p.yaw - core::f32::consts::PI)).abs() < 0.35, "it turned back: heading {}", p.yaw);
        // 4: a stall high up, the nose dropping by itself, and out of it well clear of the ground.
        let (Some(high), Some(out)) = (stall_at, flying_again) else { panic!("it stalled and flew out of it: {stall_at:?} {flying_again:?}") };
        assert!(high > 20.0 && out > 10.0, "stalled at {high} m, flying again at {out} m");
        assert!(hands_off && log.stall_nose_drop > 0.8, "the stick let go, the nose fell {} rad by itself", log.stall_nose_drop);
        // 5: one soft landing (the flare's own stall settles it), stopped on its wheels.
        assert_eq!(log.stalls, 2, "the stall up high and the one in the flare");
        assert!(p.grounded && p.speed == 0.0 && p.pos[1].abs() < 1e-3 && log.lowest > -1e-3, "down and stopped, never under the ground: {p:?}");
        assert!(p.touchdown > 0.1 && p.touchdown < 2.0, "a soft touchdown, not a dive: {} m/s down", p.touchdown);
        assert_eq!(p.landings, 1, "it came down once: clipping a box in the row is not a landing");
    }

    #[test]
    fn flying_low_into_a_stack_knocks_it_over_and_the_edge_holds_it_in() {
        use crate::scenes::airfield::{HALF, ROW_Z};
        let mut z = Zone::new(Scene::Airfield);
        let mut p = Plane::at([RUNWAY_X, 1.2, ROW_Z - 30.0], 0.0);
        p.grounded = false;
        p.speed = 24.0;
        p.throttle = 1.0;
        fly(&mut p, &mut z, HOLD, 2.0);
        for _ in 0..240 {
            z.step(DT);
        }
        assert!(z.knocked() >= 1 && z.moved() >= 2, "knocked {} moved {}", z.knocked(), z.moved());
        // On to the edge: held inside.
        let mut p = airborne(28.0, 30.0);
        p.pos = [0.0, 30.0, HALF - 40.0];
        fly(&mut p, &mut z, HOLD, 4.0);
        assert!(p.pos[2] <= HALF && p.pos[2] > HALF - 5.0, "{p:?}");
    }
}
