//! Ball game: dribble, pass and shoot a ball at a goal with a teammate and
//! against one opponent. The start of a football or other team ball game.
//!
//! * The ball is the starter's own sphere ([`Ball`]): it rolls with
//!   friction, bounces off the ground, the blocks and the boxes with a set
//!   bounce, and a free box it hits is pushed ([`Zone::roll`]).
//! * A player close to a loose ball takes it and dribbles it ahead at its
//!   feet, a touch each stride. Space (Pass) sends it along the ground to the
//!   teammate, led to where the teammate is running. Held Left click (Shoot)
//!   charges a shot; let go, it goes toward the goal, harder the longer it was
//!   held; the move stick across the pitch moves its aim along the goal line,
//!   past a post if pushed all the way. E (Switch) gives the player the other
//!   biped of its side. Shift sprints.
//! * The pitch is marked on the zone's open side (z under -4, clear of the
//!   shared zone's boxes): touchlines, goal lines, a halfway line, a centre
//!   circle and two boxes. A grey goal (a frame of blocks) stands at each end,
//!   and a stack of three light boxes beside the goal the player attacks. A
//!   ball wholly past a goal line, between the posts and under the bar,
//!   scores: play holds a moment while it rolls into the goal, then the ball
//!   goes back to the centre spot and the three bipeds to their places.
//! * The teammate and the opponent are simple AI bipeds. The teammate runs
//!   into space ahead of the ball on the side of the pitch away from it, goes
//!   to meet a pass, and with the ball plays it back to the player (a
//!   one-two). The opponent goes for the ball and takes it when close (off a
//!   carrier too, once the ball has been on its feet for the take cooldown);
//!   with it, it runs at the other goal and shoots once in range. An AI
//!   biped with the ball steps round a biped of the other side in its way.
//!   The player and the teammate take it back the same way.
//! * The camera is side-on: a broadcast camera on a rail along the near
//!   touchline, high up, that follows the ball along the pitch.
//!
//! Not in it: full teams, fouls, a match clock or rules beyond a goal (a
//! ball over a line elsewhere stays in play, held in by the zone's kerb).
//!
//! The walking is [`crate::foot`] (no jump here); this file adds the ball,
//! the pitch, the goals, the two AI bipeds, the camera and the script of the
//! automatic run. Deterministic: the fixed step, the engine's own sin, cos and
//! atan2, no randomness.

use core::f32::consts::{FRAC_PI_2, PI, TAU};

use evani_core::camera::CameraPose;
use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, Stick, TouchLayout, Zone as TouchZone};
use evani_physics::bodies::{Body, Quat, V3};
use evani_physics::collide::trig::{atan2, cos, sin};
use evani_render::math::{quat_axis_angle, quat_mul};
use evani_render::{MeshId, MeshInstance, RenderWorld};

use crate::camera::{FOV_Y, MIN_EYE, action, ease};
use crate::foot::{Foot, FootInput, Walker};
use crate::placeholder::{Frame, biped};
use crate::telemetry::Player;
use crate::zone::{MARK, Paint, Zone, mark};
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// The pitch's middle line runs along x at this z (m): the open side of the
/// shared zone, clear of its ramp, steps and boxes.
pub const PITCH_Z: f32 = -16.0;
/// The goal lines are at x = -GOAL_X and x = +GOAL_X (m).
pub const GOAL_X: f32 = 21.0;
/// The touchlines are this far either side of the middle line (m).
pub const HALF_WIDTH: f32 = 10.0;
/// The goal mouth: half its width inside the posts, the underside of the
/// bar, and how deep the goal is behind its line (m).
pub const GOAL_HALF_W: f32 = 2.5;
pub const GOAL_H: f32 = 2.0;
pub const GOAL_DEPTH: f32 = 1.6;
/// Half the thickness of a post or a bar (m).
pub const BAR: f32 = 0.1;
/// The most parts a loose ball's step is cut into (a 50 m/s shot of the
/// smallest ball needs 21).
const MAX_PARTS: u32 = 32;
/// The stack of three beside the goal the player's side attacks (+x): the
/// middle of its foot, its boxes' half size (m) and their mass (kg, light
/// enough for a ball to knock off).
pub const STACK_AT: [f32; 2] = [GOAL_X + 0.4, PITCH_Z - 5.0];
pub const STACK_HALF: f32 = 0.35;
pub const STACK_MASS: f32 = 3.0;
/// Tags of the starter's own boxes (the shared zone's free boxes are 1 to 14).
pub const GOAL_TAG: u32 = 200;
pub const STACK_TAG: u32 = 100;

/// The three bipeds, by index: the player's side has two (it controls one,
/// the other is its AI teammate), the other side one, the AI opponent.
pub const HOME_A: usize = 0;
pub const HOME_B: usize = 1;
pub const AWAY: usize = 2;
/// Where each stands at a kickoff (feet) and the way it faces. The first is
/// beside the ball on the centre spot, so it has it at once.
pub const STARTS: [(V3, f32); 3] = [([-0.8, 0.0, PITCH_Z], FRAC_PI_2), ([3.0, 0.0, PITCH_Z + 6.0], FRAC_PI_2), ([11.0, 0.0, PITCH_Z], -FRAC_PI_2)];

/// A kicked ball can't be taken back by its kicker for this long (s): it
/// leaves from inside the kicker's own take distance.
pub const KICK_GRACE: f32 = 0.3;
/// A ball meeting a surface slower than this (m/s) stops against it instead
/// of bouncing: it settles and rolls.
pub const REST_SPEED: f32 = 0.6;
/// How fast a dribbled ball closes on its spot ahead of the feet (1/s).
pub const DRIBBLE_GRIP: f32 = 18.0;
/// A dribbled ball held this much further than its spot (a box in the way)
/// is knocked loose (m).
pub const LOSE_GAP: f32 = 0.8;
/// How far out a touch takes the ball, as a share of the dribble distance,
/// and how many touches a metre walked.
pub const TOUCH: f32 = 0.25;
pub const TOUCH_RATE: f32 = 1.6;
/// Bipeds keep this far apart (m, feet to feet).
pub const SPACING: f32 = 0.8;
/// The teammate's space is this far across the pitch from the middle line,
/// on the side away from the ball (m).
pub const SPACE_ACROSS: f32 = 6.0;
/// An AI biped slows as it comes within this of where it is going (m).
pub const ARRIVE: f32 = 1.5;
/// An AI biped with the ball steps round a biped of the other side ahead of
/// it within this (m).
pub const AVOID: f32 = 3.0;
/// Inside a goal the ball loses its speed at this rate (1/s): the back of
/// the goal takes it the way a net would, so a goal stays in.
pub const NET_DRAG: f32 = 6.0;

/// The two sides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The player's: it attacks the goal at +x.
    Home,
    /// The opponent's: it attacks the goal at -x.
    Away,
}

/// The side of biped `i`.
pub fn side(i: usize) -> Side {
    if i == AWAY { Side::Away } else { Side::Home }
}

/// The goal line a side attacks (x, m).
pub fn attacks(s: Side) -> f32 {
    match s {
        Side::Home => GOAL_X,
        Side::Away => -GOAL_X,
    }
}

/// The ball game's actions.
#[derive(Debug, Clone, Copy)]
pub struct Actions {
    pub move_x: ActionId,
    pub move_y: ActionId,
    pub sprint: ActionId,
    pub pass: ActionId,
    pub shoot: ActionId,
    pub switch: ActionId,
}

/// The values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct Tune {
    ball_friction: F32Param,
    ball_bounce: F32Param,
    ball_radius: F32Param,
    ball_mass: F32Param,
    dribble_distance: F32Param,
    pass_speed: F32Param,
    shot_speed: F32Param,
    shot_min: F32Param,
    shot_lift: F32Param,
    shot_aim: F32Param,
    shot_charge_time: F32Param,
    take_distance: F32Param,
    take_height: F32Param,
    take_cooldown: F32Param,
    ai_run_speed: F32Param,
    ai_hold: F32Param,
    ai_space_ahead: F32Param,
    ai_shot_range: F32Param,
    walk: F32Param,
    sprint: F32Param,
    accel: F32Param,
    turn: F32Param,
    mass: F32Param,
    goal_hold: F32Param,
    cam_height: F32Param,
    cam_distance: F32Param,
    cam_lag: F32Param,
    fov: F32Param,
}

/// The values, as numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Feel {
    /// How fast a rolling ball slows (m/s2).
    pub friction: f32,
    /// The share of its speed a ball keeps off what it meets square on.
    pub bounce: f32,
    /// The ball's radius (m) and mass (kg).
    pub radius: f32,
    pub mass: f32,
    /// How far ahead of the feet a dribbled ball is kept (m).
    pub dribble: f32,
    /// A pass's speed, a full shot's speed (m/s); a tapped shot's share of
    /// it, its rise as a share of its speed, how far across the goal line the
    /// stick moves its aim (m), and the hold for full power (s).
    pub pass: f32,
    pub shot: f32,
    pub shot_min: f32,
    pub lift: f32,
    pub aim: f32,
    pub charge: f32,
    /// How close a biped takes the ball (m, feet to ball, along the ground),
    /// the highest a loose ball is taken (m), and how long a ball stays on a
    /// carrier's feet before it can be taken off them (s).
    pub take: f32,
    pub take_height: f32,
    pub take_cooldown: f32,
    /// The AI bipeds' speed (m/s); how long the teammate keeps the ball
    /// before it plays it back (s); how far ahead of the ball it runs into
    /// space (m); how near the goal it attacks the opponent shoots (m).
    pub ai_speed: f32,
    pub ai_hold: f32,
    pub ai_ahead: f32,
    pub ai_range: f32,
    /// The player's walk and sprint (m/s), its acceleration (m/s2), turn
    /// (rad/s) and weight against the boxes (kg).
    pub walk: f32,
    pub sprint: f32,
    pub accel: f32,
    pub turn: f32,
    pub body_mass: f32,
    /// How long play holds after a goal (s).
    pub goal_hold: f32,
}

impl Default for Feel {
    fn default() -> Self {
        Self {
            friction: 2.0,
            bounce: 0.55,
            radius: 0.22,
            mass: 0.45,
            dribble: 0.75,
            pass: 12.0,
            shot: 24.0,
            shot_min: 0.35,
            lift: 0.2,
            aim: 5.0,
            charge: 0.8,
            take: 1.0,
            take_height: 0.9,
            take_cooldown: 0.8,
            ai_speed: 5.0,
            ai_hold: 0.3,
            ai_ahead: 7.0,
            ai_range: 13.0,
            walk: 4.5,
            sprint: 7.0,
            accel: 30.0,
            turn: 12.0,
            body_mass: 70.0,
            goal_hold: 1.2,
        }
    }
}

impl Tune {
    /// The values now.
    pub fn values(&self, r: &ParamRegistry) -> Feel {
        Feel {
            friction: r.f32(self.ball_friction),
            bounce: r.f32(self.ball_bounce),
            radius: r.f32(self.ball_radius),
            mass: r.f32(self.ball_mass),
            dribble: r.f32(self.dribble_distance),
            pass: r.f32(self.pass_speed),
            shot: r.f32(self.shot_speed),
            shot_min: r.f32(self.shot_min),
            lift: r.f32(self.shot_lift),
            aim: r.f32(self.shot_aim),
            charge: r.f32(self.shot_charge_time),
            take: r.f32(self.take_distance),
            take_height: r.f32(self.take_height),
            take_cooldown: r.f32(self.take_cooldown),
            ai_speed: r.f32(self.ai_run_speed),
            ai_hold: r.f32(self.ai_hold),
            ai_ahead: r.f32(self.ai_space_ahead),
            ai_range: r.f32(self.ai_shot_range),
            walk: r.f32(self.walk),
            sprint: r.f32(self.sprint),
            accel: r.f32(self.accel),
            turn: r.f32(self.turn),
            body_mass: r.f32(self.mass),
            goal_hold: r.f32(self.goal_hold),
        }
    }
}

fn len2(x: f32, z: f32) -> f32 {
    (x * x + z * z).sqrt()
}

fn unit(v: V3) -> V3 {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 1e-6 { [v[0] / l, v[1] / l, v[2] / l] } else { [0.0; 3] }
}

/// The along-the-ground distance from `a` to `b` (m).
pub fn apart(a: V3, b: V3) -> f32 {
    len2(b[0] - a[0], b[2] - a[2])
}

/// `a * b` for two turns (apply `b`, then `a`), normalised.
fn turn_by(a: Quat, b: Quat) -> Quat {
    let q = [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ];
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if l > 1e-6 { [q[0] / l, q[1] / l, q[2] / l, q[3] / l] } else { [0.0, 0.0, 0.0, 1.0] }
}

/// The ball.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ball {
    /// Its centre (m) and velocity (m/s).
    pub pos: V3,
    pub vel: V3,
    /// How it is turned as it rolls (it is drawn with a band round it).
    pub spin: Quat,
    /// The biped that has it at its feet; none: loose.
    pub owner: Option<usize>,
    /// The biped that last kicked it, and how long until it may take it back (s).
    pub kicker: Option<usize>,
    pub grace: f32,
    /// A pass on its way to this biped.
    pub pass_to: Option<usize>,
    /// It touches the ground (or a top) and rolls on it.
    pub rolling: bool,
}

impl Ball {
    /// Still on the centre spot, loose.
    pub fn on_spot(radius: f32) -> Self {
        Self { pos: [0.0, radius, PITCH_Z], vel: [0.0; 3], spin: [0.0, 0.0, 0.0, 1.0], owner: None, kicker: None, grace: 0.0, pass_to: None, rolling: true }
    }

    /// One fixed step of a loose ball: it falls by the zone's pull, moves,
    /// and is put out of what it ran into. A free box takes the push (with
    /// the bounce) and throws the ball back off it; off the ground, a block
    /// or the kerb it bounces by the way it was put out. On the ground it
    /// rolls and slows by the friction. True when it pushed a free box.
    ///
    /// A fast ball moves in equal parts of the step, none longer than half
    /// its radius, so its centre never gets inside a post or a bar (0.1 m
    /// thick) and comes out on the far side: a hard shot at a post bounces
    /// back off it.
    pub fn fly(&mut self, zone: &mut Zone, f: &Feel, dt: f32) -> bool {
        let speed = (self.vel[0] * self.vel[0] + self.vel[1] * self.vel[1] + self.vel[2] * self.vel[2]).sqrt();
        let part = (f.radius * 0.5).max(0.01);
        let n = ((speed * dt / part).ceil() as u32).clamp(1, MAX_PARTS);
        let mut hit = false;
        for _ in 0..n {
            hit |= self.fly_part(zone, f, dt / n as f32);
        }
        hit
    }

    fn fly_part(&mut self, zone: &mut Zone, f: &Feel, dt: f32) -> bool {
        for k in 0..3 {
            self.vel[k] += zone.config.gravity[k] * dt;
            self.pos[k] += self.vel[k] * dt;
        }
        let before = self.pos;
        let t = zone.roll(&mut self.pos, f.radius, self.vel, f.mass, f.bounce);
        // The free boxes' push back, bounce and all (Bodies::bounce_sphere).
        for k in 0..3 {
            self.vel[k] += t.recoil[k];
        }
        // The rest bounces off the way it was put out: square on it keeps
        // `bounce` of its speed, too slow it stops against it, and along it
        // nothing is lost here.
        let n = unit([self.pos[0] - before[0], self.pos[1] - before[1], self.pos[2] - before[2]]);
        let into = self.vel[0] * n[0] + self.vel[1] * n[1] + self.vel[2] * n[2];
        if into < 0.0 {
            let k = if -into > REST_SPEED { 1.0 + f.bounce } else { 1.0 };
            for (v, n) in self.vel.iter_mut().zip(n) {
                *v -= n * into * k;
            }
        }
        self.rolling = t.grounded;
        if t.grounded {
            let s = len2(self.vel[0], self.vel[2]);
            if s > 1e-6 {
                let k = (s - f.friction * dt).max(0.0) / s;
                self.vel[0] *= k;
                self.vel[2] *= k;
            }
        }
        self.roll_by(self.vel, f.radius, dt);
        t.recoil != [0.0; 3]
    }

    /// Turn it as if rolling at `vel` on the ground for `dt` (drawn only;
    /// in the air it keeps its turn).
    fn roll_by(&mut self, vel: V3, radius: f32, dt: f32) {
        let s = len2(vel[0], vel[2]);
        if !self.rolling || s < 1e-4 {
            return;
        }
        // Rolling along v on the ground turns it about up x v.
        let axis = [vel[2] / s, 0.0, -vel[0] / s];
        let half = s * dt / radius.max(0.01) * 0.5;
        let (sh, ch) = (sin(half), cos(half));
        self.spin = turn_by([axis[0] * sh, axis[1] * sh, axis[2] * sh, ch], self.spin);
    }
}

/// What a biped does this step: where it goes and whether it sprints.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Go {
    pub dir: [f32; 2],
    pub sprint: bool,
}

/// The way to `target` along the ground, slowing within [`ARRIVE`] of it.
pub fn toward(from: V3, target: [f32; 2]) -> [f32; 2] {
    let (dx, dz) = (target[0] - from[0], target[1] - from[2]);
    let d = len2(dx, dz);
    if d < 0.05 {
        return [0.0; 2];
    }
    let k = (d / ARRIVE).min(1.0) / d;
    [dx * k, dz * k]
}

/// A ball's velocity for a pass from `from` to `to` (moving at `to_vel`),
/// along the ground at `speed`, led to where `to` will be when it arrives.
pub fn pass_vel(from: V3, to: V3, to_vel: V3, speed: f32) -> V3 {
    let t = apart(from, to) / speed.max(0.1);
    let aim = [to[0] + to_vel[0] * t, to[2] + to_vel[2] * t];
    let (dx, dz) = (aim[0] - from[0], aim[1] - from[2]);
    let d = len2(dx, dz).max(1e-3);
    [dx / d * speed, 0.0, dz / d * speed]
}

/// A ball's velocity for a shot from `from` at the point `aim_z` of the goal
/// line `goal_x`, at `speed`, rising at `lift` times that.
pub fn shot_vel(from: V3, goal_x: f32, aim_z: f32, speed: f32, lift: f32) -> V3 {
    let (dx, dz) = (goal_x - from[0], aim_z - from[2]);
    let d = len2(dx, dz).max(1e-3);
    [dx / d * speed, speed * lift, dz / d * speed]
}

/// Whether a ball of radius `r` at `p` is a goal, and in which goal: wholly
/// past a goal line, between the posts and under the bar. The side that
/// scored.
pub fn goal_for(p: V3, r: f32) -> Option<Side> {
    let mouth = (p[2] - PITCH_Z).abs() < GOAL_HALF_W && p[1] < GOAL_H;
    let deep = GOAL_X + GOAL_DEPTH;
    if mouth && p[0] - r > GOAL_X && p[0] < deep {
        Some(Side::Home)
    } else if mouth && p[0] + r < -GOAL_X && p[0] > -deep {
        Some(Side::Away)
    } else {
        None
    }
}

/// The goal whose mouth a ball's centre went in through between `was` and
/// `now`: over the goal line from the pitch, between the posts and under the
/// bar where it crossed. None for a ball that came round a post into the
/// goal by its open side. The side that would score.
pub fn through_mouth(was: V3, now: V3) -> Option<Side> {
    for (s, side) in [(1.0f32, Side::Home), (-1.0, Side::Away)] {
        let (a, b) = (was[0] * s, now[0] * s);
        if a <= GOAL_X && b > GOAL_X {
            let t = (GOAL_X - a) / (b - a);
            let z = was[2] + (now[2] - was[2]) * t;
            let y = was[1] + (now[1] - was[1]) * t;
            if (z - PITCH_Z).abs() < GOAL_HALF_W && y < GOAL_H {
                return Some(side);
            }
        }
    }
    None
}

/// Whether a ball at `p` is inside either goal (behind its line, in its
/// mouth): where the net's drag ([`NET_DRAG`]) takes its speed.
pub fn in_goal(p: V3) -> bool {
    let x = p[0].abs();
    (p[2] - PITCH_Z).abs() < GOAL_HALF_W + BAR && p[1] < GOAL_H + BAR && x > GOAL_X && x < GOAL_X + GOAL_DEPTH
}

/// One run of the script: the move stick (x right, y down the picture), the
/// sprint, a pass press, the shoot button held, a switch press.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Auto {
    x: f32,
    y: f32,
    sprint: bool,
    pass: bool,
    shoot: bool,
    switch: bool,
}

const REST: Auto = Auto { x: 0.0, y: 0.0, sprint: false, pass: false, shoot: false, switch: false };
/// Up the pitch (to the right of the picture), sprinting.
const UP: Auto = Auto { x: 1.0, sprint: true, ..REST };

/// The automatic run, two plays from the same kickoff.
///
/// 1. Dribble up the pitch at the opponent, pass to the teammate out on the
///    near side before the opponent gets to the ball, run on past the
///    opponent, take the return (the teammate plays it back), and shoot from
///    the box with a short hold: low into the middle of the goal.
/// 2. Back at the kickoff after the goal: dribble up and out to the far
///    side away from the opponent, holding the shot to full power, and let it
///    go with the stick pushed to the far side: wide of the post, into the
///    stack beside the goal, which comes down.
///
/// Both plays end the same every time: the AI bipeds react to the same
/// moves on the same steps.
const SCRIPT: &[(u32, Auto)] = &[
    // Play 1.
    (40, UP),
    (1, Auto { pass: true, ..UP }),
    (66, UP),
    (16, Auto { shoot: true, ..UP }),
    (1, UP),
    // The goal: play holds, then the kickoff.
    (100, REST),
    // Play 2.
    (24, UP),
    (48, Auto { y: -0.7, shoot: true, ..UP }),
    (1, Auto { x: 0.0, y: -1.0, sprint: false, ..REST }),
    (130, REST),
];

/// The starter's state.
pub struct Ballgame {
    actions: Actions,
    tune: Tune,
    pub feel: Feel,
    /// The three bipeds ([`HOME_A`], [`HOME_B`], [`AWAY`]).
    pub bipeds: [Walker; 3],
    pub ball: Ball,
    /// The biped the player controls (one of the home side's two).
    pub ctrl: usize,
    /// How long the shoot button has been held with the ball (s).
    pub charge: f32,
    shoot_was: bool,
    /// How long the ball has been on its carrier's feet (s).
    pub held: f32,
    /// Play holds after a goal for this long (s); then the kickoff.
    pub hold: f32,
    /// Goals for the player's side and for the opponent.
    pub goals: [u32; 2],
    pub passes: u32,
    pub shots: u32,
    /// The ball taken (loose) and taken off a carrier of the other side.
    pub takes: u32,
    pub tackles: u32,
    pub switches: u32,
    /// Free boxes the loose ball ran into, counted once a meeting.
    pub box_hits: u32,
    /// How far the ball travelled (m).
    pub ball_moved: f32,
    /// Where the camera looks (it trails the ball) and how it is set:
    /// height, distance out from the middle line, field of view.
    focus: V3,
    view: [f32; 3],
    touching: bool,
    /// The goal whose mouth the ball came in through (its centre over the
    /// goal line between the posts and under the bar), until it goes back
    /// out onto the pitch: only such a ball scores, not one in by the side.
    pub mouth: Option<Side>,
}

/// The touch layout: a move stick on the left; Shoot (held for power),
/// Pass, Sprint and Switch on the right, and the pause button; all on the
/// actions the keys and the mouse drive.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::two_axis("move", "move_x", "move_y").dynamic(TouchZone::LEFT_HALF).at(Anchor::BottomLeft, 8.0, 16.0).label("Move"))
        .button(Button::hold("shoot", "shoot", "Shoot").primary().at(Anchor::BottomRight, 4.0, 6.0))
        .button(Button::tap("pass", "pass", "Pass").at(Anchor::BottomRight, 25.0, 6.0))
        .button(Button::hold("sprint", "sprint", "Sprint").at(Anchor::BottomRight, 4.0, 27.0))
        .button(Button::tap("switch", "switch", "Switch").at(Anchor::BottomRight, 25.0, 27.0))
        .pause("pause")
}

/// Register the starter under `prefix` (parameters `<prefix>.ballgame.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Ballgame, PluginError> {
    let actions = Actions {
        move_x: action(kit, ActionDef::axis("move_x", &["keys:KeyA/KeyD", "pad:axis:0"]), "Move along the pitch (left and right of the picture).")?,
        move_y: action(kit, ActionDef::axis("move_y", &["keys:KeyW/KeyS", "pad:axis:1"]), "Move across the pitch (up the picture is the far side); held while shooting, it moves the aim along the goal line.")?,
        sprint: action(kit, ActionDef::button("sprint", &["key:ShiftLeft", "key:ShiftRight", "pad:button:5"]), "Sprint while held.")?,
        pass: action(kit, ActionDef::button("pass", &["key:Space", "pad:button:0"]), "Pass along the ground to the teammate.")?,
        shoot: action(kit, ActionDef::button("shoot", &["mouse:0", "pad:button:2"]), "Shoot toward the goal: hold for power, let go to shoot.")?,
        switch: action(kit, ActionDef::button("switch", &["key:KeyE", "pad:button:3"]), "Control the other player of the side.")?,
    };
    kit.touch_controls(touch_layout())?;
    let p = |n: &str| format!("{prefix}.ballgame.{n}");
    let d = Feel::default();
    let tune = Tune {
        ball_friction: kit.param_f32(ParamDef::f32(&p("ball_friction"), d.friction).range(0.0, 10.0).unit("m/s2").describe("How fast a rolling ball slows on the ground"))?,
        ball_bounce: kit.param_f32(ParamDef::f32(&p("ball_bounce"), d.bounce).range(0.0, 1.0).unit("ratio").describe("The share of its speed the ball keeps bouncing square off the ground, a block or a box (0: dead, 1: all of it)"))?,
        ball_radius: kit.param_f32(ParamDef::f32(&p("ball_radius"), d.radius).range(0.08, 0.6).unit("m").describe("The ball's radius: its size, drawn and as it meets things"))?,
        ball_mass: kit.param_f32(ParamDef::f32(&p("ball_mass"), d.mass).range(0.05, 5.0).unit("kg").describe("The ball's weight against the boxes it hits (heavier: it pushes them harder)"))?,
        dribble_distance: kit.param_f32(ParamDef::f32(&p("dribble_distance"), d.dribble).range(0.3, 2.0).unit("m").describe("How far ahead of the feet a dribbled ball is kept"))?,
        pass_speed: kit.param_f32(ParamDef::f32(&p("pass_speed"), d.pass).range(3.0, 30.0).unit("m/s").describe("The speed a pass leaves at, along the ground"))?,
        shot_speed: kit.param_f32(ParamDef::f32(&p("shot_speed"), d.shot).range(5.0, 50.0).unit("m/s").describe("The speed of a shot held to full power"))?,
        shot_min: kit.param_f32(ParamDef::f32(&p("shot_min"), d.shot_min).range(0.0, 1.0).unit("ratio").describe("A tapped shot's share of the full shot speed"))?,
        shot_lift: kit.param_f32(ParamDef::f32(&p("shot_lift"), d.lift).range(0.0, 0.8).unit("ratio").describe("How steeply a shot rises: its upward speed as a share of its speed"))?,
        shot_aim: kit.param_f32(ParamDef::f32(&p("shot_aim"), d.aim).range(0.0, 10.0).unit("m").describe("How far along the goal line, either way, the move stick moves a shot's aim (past the post, 2.5 m out, it is wide)"))?,
        shot_charge_time: kit.param_f32(ParamDef::f32(&p("shot_charge_time"), d.charge).range(0.05, 3.0).unit("s").describe("How long the shoot button is held for a full-power shot"))?,
        take_distance: kit.param_f32(ParamDef::f32(&p("take_distance"), d.take).range(0.3, 3.0).unit("m").describe("How close (feet to ball, along the ground) a player takes the ball"))?,
        take_height: kit.param_f32(ParamDef::f32(&p("take_height"), d.take_height).range(0.2, 2.5).unit("m").describe("The highest a loose ball can be and still be taken (over it, it flies past)"))?,
        take_cooldown: kit.param_f32(ParamDef::f32(&p("take_cooldown"), d.take_cooldown).range(0.0, 5.0).unit("s").describe("How long the ball stays on a carrier's feet before the other side can take it off them"))?,
        ai_run_speed: kit.param_f32(ParamDef::f32(&p("ai_run_speed"), d.ai_speed).range(0.5, 12.0).unit("m/s").describe("The teammate's and the opponent's running speed"))?,
        ai_hold: kit.param_f32(ParamDef::f32(&p("ai_hold"), d.ai_hold).range(0.0, 3.0).unit("s").describe("How long the teammate keeps the ball before it plays it back to the player (a one-two)"))?,
        ai_space_ahead: kit.param_f32(ParamDef::f32(&p("ai_space_ahead"), d.ai_ahead).range(0.0, 20.0).unit("m").describe("How far ahead of the ball the teammate runs into space"))?,
        ai_shot_range: kit.param_f32(ParamDef::f32(&p("ai_shot_range"), d.ai_range).range(2.0, 40.0).unit("m").describe("How near the goal it attacks the opponent shoots from, with the ball"))?,
        walk: kit.param_f32(ParamDef::f32(&p("walk_speed"), d.walk).range(0.5, 12.0).unit("m/s").describe("The player's running speed without sprint"))?,
        sprint: kit.param_f32(ParamDef::f32(&p("sprint_speed"), d.sprint).range(0.5, 20.0).unit("m/s").describe("The player's speed while the sprint button is held"))?,
        accel: kit.param_f32(ParamDef::f32(&p("accel"), d.accel).range(2.0, 120.0).unit("m/s2").describe("How fast every biped reaches its speed and stops"))?,
        turn: kit.param_f32(ParamDef::f32(&p("turn_rate"), d.turn).range(1.0, 40.0).unit("rad/s").describe("How fast every biped turns to face where it goes (the ball at its feet turns with it)"))?,
        mass: kit.param_f32(ParamDef::f32(&p("mass"), d.body_mass).range(5.0, 300.0).unit("kg").describe("A biped's weight against the boxes it walks into"))?,
        goal_hold: kit.param_f32(ParamDef::f32(&p("goal_hold"), d.goal_hold).range(0.0, 5.0).unit("s").describe("How long play holds after a goal before the ball goes back to the middle"))?,
        cam_height: kit.param_f32(ParamDef::f32(&p("cam_height"), 9.0).range(3.5, 40.0).unit("m").describe("How high the broadcast camera stands"))?,
        cam_distance: kit.param_f32(ParamDef::f32(&p("cam_distance"), 20.0).range(4.0, 60.0).unit("m").describe("How far out from the pitch's middle line the camera's rail runs, on the near side"))?,
        cam_lag: kit.param_f32(ParamDef::f32(&p("cam_lag"), 3.0).range(0.5, 30.0).unit("1/s").describe("How fast the camera catches up with the ball along the pitch (higher: tighter)"))?,
        fov: kit.param_f32(ParamDef::f32(&p("fov_y"), FOV_Y).range(20.0, 100.0).unit("deg").describe("The vertical field of view"))?,
    };
    let mut g = Ballgame {
        actions,
        tune,
        feel: d,
        bipeds: STARTS.map(|(p, yaw)| Walker::at(p, yaw)),
        ball: Ball::on_spot(d.radius),
        ctrl: HOME_A,
        charge: 0.0,
        shoot_was: false,
        held: 0.0,
        hold: 0.0,
        goals: [0; 2],
        passes: 0,
        shots: 0,
        takes: 0,
        tackles: 0,
        switches: 0,
        box_hits: 0,
        ball_moved: 0.0,
        focus: [0.0, d.radius, PITCH_Z],
        view: [9.0, 20.0, FOV_Y],
        touching: false,
        mouth: None,
    };
    g.restart();
    Ok(g)
}

/// The goals and the stack, as boxes: each goal a frame of fixed blocks (two
/// posts, a bar, a bar back along each side at the top and on the ground,
/// and a back), the stack three light free boxes.
pub fn add_props(zone: &mut Zone) {
    for s in [1.0f32, -1.0] {
        let x = s * GOAL_X;
        let back = s * (GOAL_X + GOAL_DEPTH);
        let mid_x = s * (GOAL_X + GOAL_DEPTH * 0.5);
        let side = GOAL_HALF_W + BAR;
        let mut block = |pos: V3, half: V3| {
            zone.add(Body::fixed(pos, half).tagged(GOAL_TAG));
        };
        for z in [PITCH_Z - side, PITCH_Z + side] {
            // A post on the goal line, a bar back from its top and one on the ground.
            block([x, GOAL_H * 0.5 + BAR * 0.5, z], [BAR, GOAL_H * 0.5 + BAR * 0.5, BAR]);
            block([mid_x, GOAL_H + BAR, z], [GOAL_DEPTH * 0.5, BAR, BAR]);
            block([mid_x, BAR * 0.5, z], [GOAL_DEPTH * 0.5, BAR * 0.5, BAR * 0.5]);
        }
        // The bar across the top, and the back (in place of a net).
        block([x, GOAL_H + BAR, PITCH_Z], [BAR, BAR, side + BAR]);
        block([back, GOAL_H * 0.5 + BAR * 0.5, PITCH_Z], [BAR * 0.5, GOAL_H * 0.5 + BAR * 0.5, side + BAR]);
    }
    for k in 0..3 {
        let y = STACK_HALF * (1.0 + 2.0 * k as f32);
        zone.add(Body::dynamic([STACK_AT[0], y, STACK_AT[1]], [STACK_HALF; 3], STACK_MASS).tagged(STACK_TAG + k));
    }
}

impl Ballgame {
    /// The kickoff: the ball on the centre spot, every biped at its start.
    fn restart(&mut self) {
        self.bipeds = STARTS.map(|(p, yaw)| Walker::at(p, yaw));
        self.ball = Ball::on_spot(self.feel.radius);
        self.charge = 0.0;
        self.held = 0.0;
        self.hold = 0.0;
        self.touching = false;
        self.mouth = None;
    }

    /// The other biped of the controlled one's side: the AI teammate.
    pub fn mate(&self) -> usize {
        if self.ctrl == HOME_A { HOME_B } else { HOME_A }
    }

    /// Kick the ball from its carrier `from` at `vel` (a pass to `to`, or a
    /// shot).
    fn kick(&mut self, from: usize, vel: V3, to: Option<usize>) {
        self.ball.owner = None;
        self.ball.vel = vel;
        self.ball.kicker = Some(from);
        self.ball.grace = KICK_GRACE;
        self.ball.pass_to = to;
        self.held = 0.0;
        if to.is_some() {
            self.passes += 1;
        } else {
            self.shots += 1;
        }
    }

    /// A shot by `from` at its share `power` (0 to 1) of the full speed,
    /// aimed `across` (-1 to 1, the far to the near side) along the goal line.
    fn shoot(&mut self, from: usize, power: f32, across: f32) {
        let f = self.feel;
        let speed = f.shot * (f.shot_min + (1.0 - f.shot_min) * power.clamp(0.0, 1.0));
        let vel = shot_vel(self.ball.pos, attacks(side(from)), PITCH_Z + across.clamp(-1.0, 1.0) * f.aim, speed, f.lift);
        self.kick(from, vel, None);
    }

    /// The pass to `to` along the ground.
    fn pass(&mut self, from: usize, to: usize) {
        let w = &self.bipeds[to];
        let vel = pass_vel(self.ball.pos, w.pos, w.vel, self.feel.pass);
        self.kick(from, vel, Some(to));
    }

    /// `dir` for biped `me` with the ball, bent round each biped of the other
    /// side ahead of it within [`AVOID`]: a step to the side away from it,
    /// more the nearer and the more straight ahead it is.
    fn steer_clear(&self, me: usize, dir: [f32; 2]) -> [f32; 2] {
        let p = self.bipeds[me].pos;
        let mut out = dir;
        for (i, w) in self.bipeds.iter().enumerate() {
            let (dx, dz) = (w.pos[0] - p[0], w.pos[2] - p[2]);
            let d = len2(dx, dz);
            if side(i) == side(me) || !(1e-3..AVOID).contains(&d) {
                continue;
            }
            let o = [dx / d, dz / d];
            let ahead = (dir[0] * o[0] + dir[1] * o[1]) / len2(dir[0], dir[1]).max(1e-3);
            if ahead <= 0.0 {
                continue;
            }
            // Across the way it goes, on the side away from the other biped
            // (one fixed side when it is dead ahead).
            let across = [-dir[1], dir[0]];
            let s = if across[0] * o[0] + across[1] * o[1] <= 0.0 { 1.0 } else { -1.0 };
            let k = 1.5 * (1.0 - d / AVOID) * ahead * s;
            out = [out[0] + across[0] * k, out[1] + across[1] * k];
        }
        let l = len2(out[0], out[1]);
        if l > 1.0 { [out[0] / l, out[1] / l] } else { out }
    }

    /// The teammate's move: with the ball, on toward the goal until it plays
    /// it back; a pass on its way to it, to meet it; else into space ahead
    /// of the ball, on the side of the pitch away from it.
    fn mate_go(&mut self) -> Go {
        let (m, f, b) = (self.mate(), self.feel, self.ball);
        let me = self.bipeds[m].pos;
        if b.owner == Some(m) {
            if self.held >= f.ai_hold {
                self.pass(m, self.ctrl);
            }
            return Go { dir: self.steer_clear(m, toward(me, [attacks(Side::Home), PITCH_Z])), sprint: false };
        }
        if b.owner.is_none() && b.pass_to == Some(m) {
            return Go { dir: toward(me, [b.pos[0], b.pos[2]]), sprint: false };
        }
        let across = if b.pos[2] <= PITCH_Z { 1.0 } else { -1.0 };
        let x = (b.pos[0] + f.ai_ahead).clamp(-GOAL_X + 2.0, GOAL_X - 3.0);
        Go { dir: toward(me, [x, PITCH_Z + across * SPACE_ACROSS]), sprint: false }
    }

    /// The opponent's move: with the ball, at the goal it attacks, shooting
    /// once in range; else at the ball.
    fn away_go(&mut self) -> Go {
        let (f, b) = (self.feel, self.ball);
        let me = self.bipeds[AWAY].pos;
        let goal = attacks(Side::Away);
        if b.owner == Some(AWAY) {
            if (me[0] - goal).abs() < f.ai_range {
                self.shoot(AWAY, 1.0, 0.0);
            }
            return Go { dir: self.steer_clear(AWAY, toward(me, [goal, PITCH_Z])), sprint: false };
        }
        Go { dir: toward(me, [b.pos[0], b.pos[2]]), sprint: false }
    }

    /// Bipeds keep [`SPACING`] apart, each moved half the overlap.
    fn keep_apart(&mut self) {
        for i in 0..3 {
            for j in (i + 1)..3 {
                let (a, b) = (self.bipeds[i].pos, self.bipeds[j].pos);
                let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
                let d = len2(dx, dz);
                if d >= SPACING {
                    continue;
                }
                let (nx, nz) = if d > 1e-4 { (dx / d, dz / d) } else { (1.0, 0.0) };
                let push = (SPACING - d) * 0.5;
                self.bipeds[i].pos[0] -= nx * push;
                self.bipeds[i].pos[2] -= nz * push;
                self.bipeds[j].pos[0] += nx * push;
                self.bipeds[j].pos[2] += nz * push;
            }
        }
    }

    /// The ball at its carrier's feet: kept the dribble distance ahead of
    /// them, a touch out and back each stride, out of the boxes (pushing the
    /// free ones); held too far from its spot (a box in the way) it is
    /// knocked loose.
    fn dribble(&mut self, zone: &mut Zone, o: usize, dt: f32) {
        let f = self.feel;
        let w = self.bipeds[o];
        let reach = f.dribble * (1.0 + TOUCH * sin(w.stride * TOUCH_RATE * TAU));
        let spot = [w.pos[0] + sin(w.yaw) * reach, w.pos[1] + f.radius, w.pos[2] + cos(w.yaw) * reach];
        // It goes along with the feet, and closes the rest of the way to its
        // spot at the grip's rate (so it swings round as the biped turns).
        let old = self.ball.pos;
        let k = ease(DRIBBLE_GRIP, dt);
        let carried = [old[0] + w.vel[0] * dt, old[2] + w.vel[2] * dt];
        let mut at = [carried[0] + (spot[0] - carried[0]) * k, spot[1], carried[1] + (spot[2] - carried[1]) * k];
        let t = zone.roll(&mut at, f.radius, w.vel, f.mass, 0.0);
        let vel = [(at[0] - old[0]) / dt, (at[1] - old[1]) / dt, (at[2] - old[2]) / dt];
        self.ball.pos = at;
        self.ball.vel = vel;
        self.ball.rolling = true;
        self.ball.roll_by(vel, f.radius, dt);
        // Only a box holding it off its spot knocks it loose (a ball just
        // taken from the side is still on its way there).
        if t.hits > 0 && apart(at, spot) > LOSE_GAP {
            self.ball.owner = None;
            self.held = 0.0;
        }
    }

    /// Who takes the ball now: a loose one low enough goes to the nearest
    /// biped within the take distance (not its kicker, for a moment); one on
    /// a carrier's feet, once it has been there the take cooldown, to the
    /// nearest of the other side within it.
    fn takes(&mut self) {
        let f = self.feel;
        let b = self.ball;
        if b.owner.is_none() && b.pos[1] > f.take_height {
            return;
        }
        let mut best: Option<(usize, f32)> = None;
        for (i, w) in self.bipeds.iter().enumerate() {
            let d = apart(w.pos, b.pos);
            let may = match b.owner {
                None => !(b.kicker == Some(i) && b.grace > 0.0),
                Some(o) => side(o) != side(i) && self.held >= f.take_cooldown,
            };
            if may && d <= f.take && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((i, d));
            }
        }
        if let Some((i, _)) = best {
            if b.owner.is_some() {
                self.tackles += 1;
            } else {
                self.takes += 1;
            }
            self.ball.owner = Some(i);
            self.ball.kicker = None;
            self.ball.pass_to = None;
            self.held = 0.0;
            if i != self.ctrl {
                self.charge = 0.0;
            }
        }
    }

    /// The camera: on its rail along the near touchline, level with the ball
    /// along the pitch, looking at it.
    fn pose(&self) -> CameraPose {
        let [height, out, fov] = self.view;
        let f = self.focus;
        CameraPose { eye: [f[0], height.max(MIN_EYE), PITCH_Z + out], target: f, up: [0.0, 1.0, 0.0], fov_y_deg: fov }
    }
}

impl Mechanic for Ballgame {
    fn id(&self) -> &'static str {
        "ballgame"
    }

    fn reset(&mut self, zone: &mut Zone) {
        add_props(zone);
        self.restart();
        self.ctrl = HOME_A;
        self.goals = [0; 2];
        self.passes = 0;
        self.shots = 0;
        self.takes = 0;
        self.tackles = 0;
        self.switches = 0;
        self.box_hits = 0;
        self.ball_moved = 0.0;
        self.shoot_was = false;
        self.focus = self.ball.pos;
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let dt = s.dt;
        let (f, lag) = {
            let r = s.world.res::<ParamRegistry>();
            let t = &self.tune;
            self.view = [r.f32(t.cam_height), r.f32(t.cam_distance), r.f32(t.fov)];
            (t.values(&r), r.f32(t.cam_lag))
        };
        self.feel = f;
        let a = match s.auto {
            Some(step) => script_at(SCRIPT, step).unwrap_or_default(),
            None => {
                let i = s.world.res::<Input>();
                let k = self.actions;
                Auto { x: i.value(k.move_x).clamp(-1.0, 1.0), y: i.value(k.move_y).clamp(-1.0, 1.0), sprint: i.down(k.sprint), pass: i.just_pressed(k.pass), shoot: i.down(k.shoot), switch: i.just_pressed(k.switch) }
            }
        };
        // After a goal play holds (the bipeds stop, the ball rolls on into
        // the goal), then the kickoff.
        let playing = self.hold <= 0.0;
        if !playing {
            self.hold -= dt;
            if self.hold <= 0.0 {
                self.restart();
                s.warp = true;
            }
        }
        let a = if playing { a } else { REST };
        if a.switch {
            self.ctrl = self.mate();
            self.charge = 0.0;
            self.switches += 1;
            s.warp = true;
        }
        // The player's own kicks: a pass at once, a shot when the held
        // button is let go.
        let mine = self.ball.owner == Some(self.ctrl);
        if mine && a.pass {
            self.pass(self.ctrl, self.mate());
        } else if mine && a.shoot {
            self.charge = (self.charge + dt).min(f.charge);
        } else if mine && self.shoot_was && self.charge > 0.0 {
            self.shoot(self.ctrl, self.charge / f.charge.max(1e-3), a.y);
            self.charge = 0.0;
        } else if !mine {
            self.charge = 0.0;
        }
        self.shoot_was = a.shoot;
        // The AI bipeds' moves (and kicks).
        let (mate_go, away_go) = if playing { (self.mate_go(), self.away_go()) } else { (Go::default(), Go::default()) };
        let mut goes = [Go::default(); 3];
        goes[self.ctrl] = Go { dir: [a.x, a.y], sprint: a.sprint };
        goes[self.mate()] = mate_go;
        goes[AWAY] = away_go;
        for (i, go) in goes.iter().enumerate() {
            let speed = if i == self.ctrl { f.walk } else { f.ai_speed };
            let top = if i == self.ctrl { f.sprint } else { f.ai_speed };
            let foot = Foot { walk: speed, run: top, accel: f.accel, turn: f.turn, mass: f.body_mass, ..Foot::default() };
            self.bipeds[i].step(s.zone, &FootInput { dir: go.dir, run: go.sprint, jump: false, held: false, air_jumps: 0 }, &foot, dt);
        }
        self.keep_apart();
        // The ball: at its carrier's feet, or loose.
        let was = self.ball.pos;
        match self.ball.owner {
            Some(o) => self.dribble(s.zone, o, dt),
            None => {
                if in_goal(self.ball.pos) {
                    let k = 1.0 - ease(NET_DRAG, dt);
                    self.ball.vel.iter_mut().for_each(|v| *v *= k);
                }
                let hit = self.ball.fly(s.zone, &f, dt);
                if hit && !self.touching {
                    self.box_hits += 1;
                }
                self.touching = hit;
            }
        }
        if !s.warp {
            self.ball_moved += apart(was, self.ball.pos) + (self.ball.pos[1] - was[1]).abs();
        }
        self.ball.grace = (self.ball.grace - dt).max(0.0);
        if self.ball.owner.is_some() {
            self.held += dt;
        }
        if let Some(by) = through_mouth(was, self.ball.pos) {
            self.mouth = Some(by);
        } else if self.ball.pos[0].abs() <= GOAL_X {
            self.mouth = None;
        }
        if self.hold <= 0.0 {
            self.takes();
            if let Some(by) = goal_for(self.ball.pos, f.radius).filter(|by| self.mouth == Some(*by)) {
                self.mouth = None;
                self.goals[usize::from(by == Side::Away)] += 1;
                self.ball.owner = None;
                self.ball.pass_to = None;
                self.hold = f.goal_hold.max(dt);
            }
        }
        if s.warp {
            self.focus = self.ball.pos;
        }
        let k = ease(lag, dt);
        let b = self.ball.pos;
        self.focus.iter_mut().zip(b).for_each(|(c, t)| *c += (t - *c) * k);
    }

    fn player(&self) -> Player {
        let w = &self.bipeds[self.ctrl];
        Player { pos: w.pos, on_box: w.on_box }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn draw(&self, d: &mut Draw<'_>) {
        d.rw.camera = self.pose();
        pitch(d.rw, &d.paint);
        for (i, w) in self.bipeds.iter().enumerate() {
            biped(d.rw, &d.paint, w.pos, w.yaw, w.stride, w.speed(), !w.grounded);
            let f = Frame::facing(w.pos, w.yaw);
            if side(i) == Side::Away {
                // The opponent wears a dark band across its chest.
                f.part(d.rw, &d.paint, MeshId::CUBE, [0.0, 1.12, 0.0], [0.0, 0.0, 0.0, 1.0], [0.5, 0.14, 0.36], MARK);
            }
            if i == self.ctrl {
                // The controlled one: a dark cone over its head, point down.
                f.part(d.rw, &d.paint, MeshId::CONE, [0.0, 2.2, 0.0], quat_axis_angle([1.0, 0.0, 0.0], PI), [0.28, 0.3, 0.28], MARK);
            }
        }
        // The shot's power while it is held: a bar over the player.
        if self.charge > 0.0 {
            let w = &self.bipeds[self.ctrl];
            let c = self.charge / self.feel.charge.max(1e-3);
            let mut m = MeshInstance::new(MeshId::CUBE, [w.pos[0], w.pos[1] + 2.55, w.pos[2]]);
            m.scale = [0.1 + 0.9 * c, 0.08, 0.08];
            m.material = d.paint.material;
            m.color = d.paint.grey(0.92);
            d.rw.draw_mesh(m);
        }
        // The ball: near white, a dark band round it that turns as it rolls.
        let (b, r) = (self.ball, self.feel.radius);
        let mut m = MeshInstance::new(MeshId::SPHERE, b.pos);
        m.scale = [r * 2.0; 3];
        m.rotation = b.spin;
        m.material = d.paint.material;
        m.color = d.paint.grey(0.92);
        d.rw.draw_mesh(m);
        let mut band = MeshInstance::new(MeshId::SPHERE, b.pos);
        band.scale = [r * 2.04, r * 0.5, r * 2.04];
        band.rotation = quat_mul(b.spin, quat_axis_angle([0.0, 0.0, 1.0], FRAC_PI_2));
        band.material = d.paint.material;
        band.color = d.paint.grey(MARK);
        d.rw.draw_mesh(band);
        let under = d.zone.floor_under(b.pos);
        if b.pos[1] - under < 6.0 {
            d.rw.draw_blob([b.pos[0], under, b.pos[2]], r * 1.2);
        }
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        let owner = self.ball.owner.map_or(-1.0, |o| o as f32);
        vec![
            ("goals", self.goals[0] as f32),
            ("goals_against", self.goals[1] as f32),
            ("passes", self.passes as f32),
            ("shots", self.shots as f32),
            ("takes", self.takes as f32),
            ("tackles", self.tackles as f32),
            ("switches", self.switches as f32),
            ("box_hits", self.box_hits as f32),
            ("ball_moved_m", self.ball_moved),
            ("ball_speed", (self.ball.vel[0] * self.ball.vel[0] + self.ball.vel[1] * self.ball.vel[1] + self.ball.vel[2] * self.ball.vel[2]).sqrt()),
            ("ball_x", self.ball.pos[0]),
            ("ball_y", self.ball.pos[1]),
            ("ball_z", self.ball.pos[2]),
            ("owner", owner),
            ("controlled", self.ctrl as f32),
            ("charge", self.charge),
        ]
    }
}

/// The pitch's lines, in a light grey: the touchlines, the goal lines, the
/// halfway line, the centre circle and spot, and a box at each end.
pub fn pitch(rw: &mut RenderWorld, paint: &Paint) {
    const W: f32 = 0.12;
    const GREY: f32 = 0.56;
    let (z0, z1) = (PITCH_Z - HALF_WIDTH, PITCH_Z + HALF_WIDTH);
    let line = |rw: &mut RenderWorld, a: [f32; 2], b: [f32; 2]| {
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let mut m = MeshInstance::new(MeshId::PLANE, [(a[0] + b[0]) * 0.5, 0.0, (a[1] + b[1]) * 0.5]);
        m.scale = [W, 1.0, len2(dx, dz)];
        m.rotation = quat_axis_angle([0.0, 1.0, 0.0], atan2(dx, dz));
        m.material = paint.material;
        m.color = paint.grey(GREY);
        rw.draw_decal(m);
    };
    for z in [z0, z1] {
        line(rw, [-GOAL_X, z], [GOAL_X, z]);
    }
    for x in [-GOAL_X, 0.0, GOAL_X] {
        line(rw, [x, z0], [x, z1]);
    }
    // The centre circle, in 24 straight pieces, and the spot.
    const R: f32 = 4.5;
    const PIECES: u32 = 24;
    for k in 0..PIECES {
        let (a, b) = (k as f32 / PIECES as f32 * TAU, (k + 1) as f32 / PIECES as f32 * TAU);
        line(rw, [sin(a) * R, PITCH_Z + cos(a) * R], [sin(b) * R, PITCH_Z + cos(b) * R]);
    }
    mark(rw, paint, [0.0, 0.0, PITCH_Z], [0.3, 0.3], GREY);
    // A box in front of each goal, 4.5 m deep and 12 m across.
    for s in [1.0f32, -1.0] {
        let (x, front) = (s * GOAL_X, s * (GOAL_X - 4.5));
        line(rw, [x, PITCH_Z - 6.0], [front, PITCH_Z - 6.0]);
        line(rw, [x, PITCH_Z + 6.0], [front, PITCH_Z + 6.0]);
        line(rw, [front, PITCH_Z - 6.0], [front, PITCH_Z + 6.0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::Scene;

    const DT: f32 = 1.0 / 60.0;

    fn zone() -> Zone {
        let mut z = Zone::new(Scene::Shared);
        add_props(&mut z);
        z
    }

    #[test]
    fn the_pitch_goals_and_stack_rest_as_built_clear_of_the_shared_zone() {
        let mut z = zone();
        assert_eq!(z.free_boxes(), 17, "the shared zone's 14 and the stack of three");
        for _ in 0..480 {
            z.step(DT);
        }
        assert_eq!((z.knocked(), z.moved()), (0, 0), "nothing falls or creeps on its own");
        // The pitch and the goals stand where the shared zone has nothing.
        let pitch = |b: &Body| b.tag < 100 && (b.pos[2] - PITCH_Z).abs() - b.half[0].max(b.half[2]) < HALF_WIDTH + 1.5;
        assert!(!z.bodies.bodies.iter().any(pitch), "no shared box on the pitch");
    }

    #[test]
    fn a_dropped_ball_bounces_lower_each_time_then_rolls_and_slows_to_a_stop() {
        let mut z = zone();
        let f = Feel::default();
        let mut b = Ball::on_spot(f.radius);
        b.pos = [-10.0, 3.0, PITCH_Z];
        let mut tops = Vec::new();
        let mut rising = false;
        for _ in 0..240 {
            let vy = b.vel[1];
            b.fly(&mut z, &f, DT);
            if rising && b.vel[1] <= 0.0 && vy > 0.0 {
                tops.push(b.pos[1]);
            }
            rising = b.vel[1] > 0.0;
        }
        assert!(tops.len() >= 2 && tops.windows(2).all(|w| w[1] < w[0]), "it bounces lower each time: {tops:?}");
        // The first bounce keeps the bounce's share of its speed: its height by the square.
        let first = (tops[0] - f.radius) / (3.0 - f.radius);
        assert!((first - f.bounce * f.bounce).abs() < 0.06, "{first} against {}", f.bounce * f.bounce);
        assert!(b.rolling && (b.pos[1] - f.radius).abs() < 1e-3 && b.vel[1] == 0.0, "it settles on the ground: {b:?}");
        // Rolling at 6 m/s it slows by the friction and stops after v2 / 2a.
        b.vel = [6.0, 0.0, 0.0];
        let from = b.pos[0];
        for _ in 0..300 {
            b.fly(&mut z, &f, DT);
        }
        let rolled = b.pos[0] - from;
        assert!(b.vel == [0.0; 3] && (rolled - 36.0 / (2.0 * f.friction)).abs() < 0.2, "rolled {rolled} m: {b:?}");
    }

    #[test]
    fn the_ball_bounces_off_a_post_and_pushes_a_box_it_hits() {
        let mut z = zone();
        let f = Feel::default();
        // Rolled at the near post of the +x goal from the pitch: it comes back.
        let mut b = Ball::on_spot(f.radius);
        b.pos = [GOAL_X - 2.0, f.radius, PITCH_Z + GOAL_HALF_W + BAR];
        b.vel = [8.0, 0.0, 0.0];
        for _ in 0..30 {
            b.fly(&mut z, &f, DT);
        }
        assert!(b.vel[0] < -2.0 && b.pos[0] < GOAL_X, "back off the post with the bounce: {b:?}");
        // Into a box as light as the stack's, on its own: the box is pushed
        // on, the ball comes back off it.
        let lone = z.add(Body::dynamic([-10.0, STACK_HALF, PITCH_Z], [STACK_HALF; 3], STACK_MASS));
        let mut b = Ball::on_spot(f.radius);
        b.pos = [-10.0, f.radius, PITCH_Z + 3.0];
        b.vel = [0.0, 0.0, -12.0];
        let mut hits = 0;
        for _ in 0..60 {
            hits += u32::from(b.fly(&mut z, &f, DT));
            z.step(DT);
        }
        assert!(hits >= 1 && b.vel[2] > 0.5, "the ball came back off the box: {b:?}");
        assert!(z.bodies.bodies[lone].pos[2] < PITCH_Z - 0.2, "the box was pushed: {:?}", z.bodies.bodies[lone].pos);
    }

    #[test]
    fn a_hard_shot_square_at_a_post_bounces_back_at_any_speed_and_never_goes_through() {
        let f = Feel::default();
        let post_z = PITCH_Z + GOAL_HALF_W + BAR;
        // Full power and above, at the post's middle and either side of it,
        // from starts a little apart so each meets it at another point of its step.
        for speed in [24.0f32, 36.0, 50.0] {
            for dz in [-0.04f32, 0.0, 0.04] {
                for k in 0..12 {
                    let mut z = zone();
                    let mut b = Ball::on_spot(f.radius);
                    b.pos = [GOAL_X - 3.0 - k as f32 * 0.037, f.radius, post_z + dz];
                    b.vel = [speed, 0.0, 0.0];
                    for _ in 0..40 {
                        b.fly(&mut z, &f, DT);
                    }
                    assert!(b.pos[0] < GOAL_X - BAR, "{speed} m/s, {dz} m off the middle, start {k}: through the post: {b:?}");
                }
            }
        }
    }

    #[test]
    fn only_a_ball_in_through_the_mouth_scores_not_one_round_a_post_by_the_open_side() {
        let r = 0.22;
        // Over the line between the posts: in through the mouth.
        assert_eq!(through_mouth([GOAL_X - 0.3, r, PITCH_Z], [GOAL_X + 0.3, r, PITCH_Z + 0.2]), Some(Side::Home));
        assert_eq!(through_mouth([-GOAL_X + 0.3, r, PITCH_Z], [-GOAL_X - 0.3, r, PITCH_Z]), Some(Side::Away));
        // Over the line wide of a post, or over the bar: not.
        assert_eq!(through_mouth([GOAL_X - 0.3, r, PITCH_Z + GOAL_HALF_W + 0.5], [GOAL_X + 0.3, r, PITCH_Z + GOAL_HALF_W + 0.5]), None);
        assert_eq!(through_mouth([GOAL_X - 0.3, GOAL_H + 0.3, PITCH_Z], [GOAL_X + 0.3, GOAL_H + 0.3, PITCH_Z]), None);
        // In by the open side, behind the line: never over it, so no mouth.
        assert_eq!(through_mouth([GOAL_X + 0.8, r, PITCH_Z + GOAL_HALF_W + 0.6], [GOAL_X + 0.8, r, PITCH_Z + 1.0]), None);
        // Back out onto the pitch is not in.
        assert_eq!(through_mouth([GOAL_X + 0.3, r, PITCH_Z], [GOAL_X - 0.3, r, PITCH_Z]), None);
    }

    #[test]
    fn a_goal_is_a_ball_wholly_past_the_line_between_the_posts_and_under_the_bar() {
        let r = 0.22;
        assert_eq!(goal_for([GOAL_X + r + 0.01, r, PITCH_Z], r), Some(Side::Home));
        assert_eq!(goal_for([GOAL_X + r - 0.01, r, PITCH_Z], r), None, "on the line is not past it");
        assert_eq!(goal_for([GOAL_X + 0.5, r, PITCH_Z + GOAL_HALF_W + 0.3], r), None, "wide of the post");
        assert_eq!(goal_for([GOAL_X + 0.5, GOAL_H + 0.2, PITCH_Z], r), None, "over the bar");
        assert_eq!(goal_for([-GOAL_X - r - 0.01, r, PITCH_Z - 1.0], r), Some(Side::Away));
        assert_eq!(goal_for([0.0, r, PITCH_Z], r), None);
    }

    #[test]
    fn a_pass_is_along_the_ground_and_led_and_a_shot_rises_toward_its_aim() {
        let v = pass_vel([0.0, 0.2, 0.0], [10.0, 0.0, 0.0], [0.0, 0.0, 5.0], 10.0);
        assert!(v[1] == 0.0 && (len2(v[0], v[2]) - 10.0).abs() < 1e-4 && v[2] > 3.0, "led toward where it runs: {v:?}");
        let s = shot_vel([11.0, 0.2, PITCH_Z], GOAL_X, PITCH_Z - 5.0, 20.0, 0.2);
        assert!((s[1] - 4.0).abs() < 1e-5 && s[0] > 0.0 && s[2] < 0.0 && (len2(s[0], s[2]) - 20.0).abs() < 1e-3, "{s:?}");
    }
}
