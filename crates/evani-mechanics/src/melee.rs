//! Melee combat: fight up close with light and heavy attacks in combos, a
//! block, a dodge and a lock-on, with stamina. The start of an action or
//! action-RPG game.
//!
//! * Attacks are data ([`Attack`], [`ATTACKS`]): a wind-up, an active window
//!   and a recovery, counted in fixed steps, and a hit area in front of the
//!   biped ([`in_reach`]: from [`HIT_NEAR`] out to the hit range ahead, the
//!   hit width to each side, from [`HIT_LOW`] to [`HIT_HIGH`] above its feet)
//!   that is live only in the active window. One swing hits a box once.
//! * Left click (or Attack) is a light attack. Pressed again within its combo
//!   window, counted from the end of its active window, it chains into the
//!   next of three; a press in the recovery waits for the recovery to end.
//!   Right click (or Heavy) is a heavy attack: a longer wind-up and recovery
//!   and a harder push. The chain's third blow pushes harder too.
//! * Shift (or Block) holds a guard in front: a hit from within the guard's
//!   arc is stopped and costs stamina; one from the side or behind, or with
//!   too little stamina left (the guard breaks), staggers the biped. Space
//!   (or Dodge) moves it a short way, where the stick points (straight back
//!   with the stick let go), and its first steps are invincible: a hit then
//!   does nothing.
//! * Stamina: attacks, hits blocked and dodges use it, and an action it
//!   cannot pay for does not start. It refills once the biped has been idle
//!   (no attack, guard, dodge or stagger) for a moment.
//! * Grey training dummies (tall boxes on a fixed stand, [`DUMMIES`]) take
//!   the hits with the zone's own boxes: a hit pushes a free box away from
//!   the biped at chest height, harder with the heavy attack and the chain's
//!   last blow, so a tall one rocks and, hit enough, tips off its stand.
//! * Tab (or Lock) locks on to the nearest standing free box in range: the
//!   biped keeps facing it and the camera swings round behind the biped to
//!   frame both. It lets go when the target is out of range, or on a second
//!   press.
//! * The camera is the Explore orbit camera ([`crate::camera::cam_tune`]): it
//!   turns on the mouse, the arrow keys and touch, and comes in front of a
//!   box between it and the biped.
//!
//! What hits the biped: this starter has no enemies (the catalogue: no enemy
//! attacks, no health). A game hands its own enemies' hits to
//! [`Melee::take_hit`]; on the grey zone a free box that runs into the biped
//! faster than the hit speed is a hit.
//!
//! The walking is [`crate::foot`] (no jump: Space dodges); everything here
//! is the fixed step and `+ - * /`, `sqrt` and the engine's own sin, cos and
//! atan2, so a run is the same every time.

use core::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2};

use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, LookPad, Stick, TouchLayout, Zone as TouchZone};
use evani_physics::bodies::{Body, V3};
use evani_physics::collide::trig::{atan2, cos, radians, sin};
use evani_render::math::{quat_axis_angle, quat_mul};
use evani_render::{MeshId, MeshInstance};

use crate::camera::{
    Cam, CamTune, FOV_Y, LOOK_PAD_SENSITIVITY, LookActions, Orbit, OrbitTune, action, cam_tune,
    ease, look_actions, orbit_tune, wrap,
};
use crate::foot::{Foot, FootInput, Walker};
use crate::placeholder::{Frame, biped, rotate};
use crate::telemetry::Player;
use crate::zone::{BODY, MARK, Zone};
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where the biped starts, and the way it faces (-x: the first dummy ahead,
/// the second beyond it to the left, the low wide box behind on the right).
pub const START: V3 = [-1.5, 0.0, -2.0];
pub const START_YAW: f32 = -FRAC_PI_2;

/// The training dummies' places on the ground (x, z): each a tall free box
/// standing on a low fixed stand.
pub const DUMMIES: [[f32; 2]; 2] = [[-7.0, -2.0], [-7.6, -5.6]];
/// A dummy's stand and its box (half sizes, m), and the box's weight (kg).
pub const STAND_HALF: V3 = [0.4, 0.1, 0.4];
pub const DUMMY_HALF: V3 = [0.25, 0.8, 0.25];
pub const DUMMY_MASS: f32 = 12.0;

/// The hit area, in the biped's own frame (m): it starts this far ahead of
/// its feet and spans these heights above them.
pub const HIT_NEAR: f32 = 0.3;
pub const HIT_LOW: f32 = 0.3;
pub const HIT_HIGH: f32 = 1.9;
/// The height above its feet a blow lands at (m), held inside the box hit.
pub const HIT_Y: f32 = 1.3;
/// The biped as a box sees it when it runs into it: a sphere of this radius
/// this high above its feet (m).
pub const BODY_R: f32 = 0.55;
pub const BODY_Y: f32 = 0.9;
/// A box that hit the biped can hit it again only after this many steps.
pub const HIT_AGAIN: u32 = 30;

/// The four attacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The light chain: first, second and third (the last blow).
    Light1,
    Light2,
    Light3,
    Heavy,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Light1, Kind::Light2, Kind::Light3, Kind::Heavy];

    /// Its row in [`ATTACKS`] and in [`Combat::attacks`].
    pub fn index(self) -> usize {
        match self {
            Kind::Light1 => 0,
            Kind::Light2 => 1,
            Kind::Light3 => 2,
            Kind::Heavy => 3,
        }
    }

    /// The next light attack in the chain (none after the third, or for the heavy).
    pub fn next(self) -> Option<Kind> {
        match self {
            Kind::Light1 => Some(Kind::Light2),
            Kind::Light2 => Some(Kind::Light3),
            Kind::Light3 | Kind::Heavy => None,
        }
    }

    /// Its name in the parameters (`<prefix>.melee.<name>_windup`, ...).
    pub fn name(self) -> &'static str {
        match self {
            Kind::Light1 => "light1",
            Kind::Light2 => "light2",
            Kind::Light3 => "light3",
            Kind::Heavy => "heavy",
        }
    }
}

/// One attack, as data.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Attack {
    /// Steps before the hit area is live, while it is live, and after.
    pub windup: u32,
    pub active: u32,
    pub recovery: u32,
    /// How far ahead the hit area reaches, and how far to each side (m).
    pub reach: f32,
    pub width: f32,
    /// Its push on a box (kg m/s).
    pub impulse: f32,
    /// The stamina it costs.
    pub cost: f32,
}

impl Attack {
    /// Its steps from start to end.
    pub fn steps(&self) -> u32 {
        self.windup + self.active + self.recovery
    }

    /// The hit area is live at step `t` of the swing (0 is its first).
    pub fn live(&self, t: u32) -> bool {
        t >= self.windup && t < self.windup + self.active
    }

    /// Steps since its active window ended, at step `t` (none before then).
    pub fn since_active(&self, t: u32) -> Option<u32> {
        t.checked_sub(self.windup + self.active)
    }
}

/// The attacks as the starter has them before any tuning, in [`Kind::ALL`]'s
/// order. The reach, width and impulse here are the light blow's; the tuned
/// ones come from the parameters ([`Tune::combat`]). Steps are at 60 a second.
pub const ATTACKS: [Attack; 4] = [
    Attack {
        windup: 6,
        active: 4,
        recovery: 14,
        reach: 1.7,
        width: 0.7,
        impulse: 8.0,
        cost: 12.0,
    },
    Attack {
        windup: 5,
        active: 4,
        recovery: 14,
        reach: 1.7,
        width: 0.7,
        impulse: 8.0,
        cost: 12.0,
    },
    Attack {
        windup: 9,
        active: 5,
        recovery: 22,
        reach: 1.7,
        width: 0.7,
        impulse: 8.0 * FINISHER,
        cost: 12.0,
    },
    Attack {
        windup: 18,
        active: 6,
        recovery: 26,
        reach: 1.7,
        width: 0.7,
        impulse: 8.0 * HEAVY,
        cost: 28.0,
    },
];
/// How many times harder than a light blow the heavy attack and the chain's
/// last blow push (the parameters' defaults).
pub const HEAVY: f32 = 4.5;
pub const FINISHER: f32 = 2.0;

/// The combat values, as numbers (read from the parameters each step).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Combat {
    pub attacks: [Attack; 4],
    /// Steps after a light attack's active window in which a press chains.
    pub combo_window: u32,
    /// Its speed while it attacks, as a share of its walking speed.
    pub attack_move: f32,
    /// The dodge: how far it goes (m), in how many steps, and how many of
    /// them, from its first, are invincible.
    pub dodge_distance: f32,
    pub dodge_steps: u32,
    pub dodge_invincible: u32,
    pub stamina_max: f32,
    pub dodge_cost: f32,
    pub block_cost: f32,
    /// Stamina a second it gets back once idle, after `refill_delay` seconds.
    pub refill: f32,
    pub refill_delay: f32,
    /// The guard stops hits within this angle each side of ahead (radians),
    /// and it walks at this share of its speed behind it.
    pub guard_arc: f32,
    pub guard_move: f32,
    /// A hit it takes: the steps it reels, and the shove (m/s).
    pub stagger_steps: u32,
    pub stagger_push: f32,
    /// A free box running into it faster than this is a hit (m/s).
    pub hit_speed: f32,
    /// Lock-on: how far a target may be (m), and how fast the camera swings
    /// round behind the biped (1/s).
    pub lock_range: f32,
    pub lock_turn: f32,
}

impl Default for Combat {
    fn default() -> Self {
        Self {
            attacks: ATTACKS,
            combo_window: 18,
            attack_move: 0.15,
            dodge_distance: 3.0,
            dodge_steps: 16,
            dodge_invincible: 10,
            stamina_max: 100.0,
            dodge_cost: 22.0,
            block_cost: 15.0,
            refill: 35.0,
            refill_delay: 0.6,
            guard_arc: radians(70.0),
            guard_move: 0.4,
            stagger_steps: 24,
            stagger_push: 3.0,
            hit_speed: 3.0,
            lock_range: 9.0,
            lock_turn: 6.0,
        }
    }
}

/// A swing under way: which attack, the step it is at (0 is its first), and
/// whether the next light attack is queued for when its recovery ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swing {
    pub kind: Kind,
    pub step: u32,
    pub queued: bool,
}

/// A dodge under way: the step it is at and the way it goes, (x, z).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dodge {
    pub step: u32,
    pub dir: [f32; 2],
}

/// What the player (or the script) asks of the fighter this step: the
/// buttons that went down (`light`, `heavy`, `dodge`, `lock`) and the one
/// held (`block`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Press {
    pub light: bool,
    pub heavy: bool,
    pub block: bool,
    pub dodge: bool,
    pub lock: bool,
}

/// How the biped moves this step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Motion {
    /// Walks freely.
    #[default]
    Free,
    /// Attacks: slowed, facing held.
    Attack,
    /// Guards: slowed, facing held.
    Guard,
    /// Dodges along `dir`; `last` on its final step.
    Dodge { dir: [f32; 2], last: bool },
    /// Reels from a hit: no input.
    Stagger,
}

/// What one step of the fighter did.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Beat {
    /// An attack started this step (its swing hits afresh).
    pub started: Option<Kind>,
    /// The attack whose hit area is live this step.
    pub live: Option<Kind>,
    /// A dodge started this step.
    pub dodged: bool,
    /// A press it had too little stamina for.
    pub refused: bool,
    pub motion: Motion,
}

/// How a hit on the biped came out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// In the invincible steps of a dodge: nothing happens.
    Dodged,
    /// Stopped by the guard (it cost stamina).
    Blocked,
    /// It got through: the biped reels.
    Taken,
}

/// The fighting state, apart from where the biped is: stamina, the swing,
/// the chain, the dodge, the guard and a stagger. Pure: no world, no zone,
/// so its rules are tested on their own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fighter {
    pub stamina: f32,
    pub swing: Option<Swing>,
    /// The last light attack that ended, and the steps since its active
    /// window ended: within the combo window a press chains to the next.
    pub chain: Option<(Kind, u32)>,
    pub dodge: Option<Dodge>,
    pub guard: bool,
    /// Steps left reeling from a hit.
    pub stagger: u32,
    /// Seconds idle (stamina refills after the delay).
    idle: f32,
}

impl Fighter {
    /// Fresh, with `stamina`.
    pub fn new(stamina: f32) -> Self {
        Self {
            stamina,
            swing: None,
            chain: None,
            dodge: None,
            guard: false,
            stagger: 0,
            idle: 0.0,
        }
    }

    /// In the invincible steps of a dodge.
    pub fn invincible(&self, c: &Combat) -> bool {
        self.dodge.is_some_and(|d| d.step < c.dodge_invincible)
    }

    fn start(&mut self, kind: Kind, c: &Combat, beat: &mut Beat) {
        let cost = c.attacks[kind.index()].cost;
        if self.stamina < cost {
            beat.refused = true;
            self.chain = None;
            return;
        }
        self.stamina -= cost;
        self.swing = Some(Swing {
            kind,
            step: 0,
            queued: false,
        });
        self.chain = None;
        beat.started = Some(kind);
    }

    /// One fixed step: start what `p` asks for (`dodge_dir` is the way a
    /// dodge would go), say what is live and how the biped moves, then move
    /// the swing, the dodge and the stamina on.
    pub fn tick(&mut self, p: &Press, dodge_dir: [f32; 2], c: &Combat, dt: f32) -> Beat {
        let mut beat = Beat::default();
        if self.stagger > 0 {
            self.stagger -= 1;
        } else {
            if p.dodge && self.swing.is_none() && self.dodge.is_none() {
                if self.stamina >= c.dodge_cost {
                    self.stamina -= c.dodge_cost;
                    self.dodge = Some(Dodge {
                        step: 0,
                        dir: dodge_dir,
                    });
                    self.chain = None;
                    beat.dodged = true;
                } else {
                    beat.refused = true;
                }
            }
            if self.dodge.is_none() {
                match &mut self.swing {
                    // A light press in a light attack's combo window queues the next.
                    Some(sw) => {
                        let a = c.attacks[sw.kind.index()];
                        if p.light
                            && sw.kind.next().is_some()
                            && a.since_active(sw.step).is_some_and(|n| n < c.combo_window)
                        {
                            sw.queued = true;
                        }
                    }
                    None if p.heavy => self.start(Kind::Heavy, c, &mut beat),
                    None if p.light => {
                        let kind = match self.chain {
                            Some((k, since)) if since < c.combo_window => {
                                k.next().unwrap_or(Kind::Light1)
                            }
                            _ => Kind::Light1,
                        };
                        self.start(kind, c, &mut beat);
                    }
                    None => {}
                }
            }
        }
        self.guard = p.block
            && self.swing.is_none()
            && self.dodge.is_none()
            && self.stagger == 0
            && self.stamina > 0.0;
        beat.motion = if self.stagger > 0 {
            Motion::Stagger
        } else if let Some(d) = self.dodge {
            Motion::Dodge {
                dir: d.dir,
                last: d.step + 1 >= c.dodge_steps,
            }
        } else if self.swing.is_some() {
            Motion::Attack
        } else if self.guard {
            Motion::Guard
        } else {
            Motion::Free
        };
        let acting = beat.motion != Motion::Free;
        // This step's part of the swing, then on to the next step.
        if let Some(sw) = self.swing {
            let a = c.attacks[sw.kind.index()];
            if a.live(sw.step) {
                beat.live = Some(sw.kind);
            }
            if sw.step + 1 >= a.steps() {
                self.swing = None;
                self.chain = sw.kind.next().map(|_| (sw.kind, a.recovery));
                if sw.queued
                    && let Some(next) = sw.kind.next()
                {
                    self.start(next, c, &mut beat);
                }
            } else {
                self.swing = Some(Swing {
                    step: sw.step + 1,
                    ..sw
                });
            }
        } else if let Some((k, since)) = self.chain {
            self.chain = (since + 1 < c.combo_window).then_some((k, since + 1));
        }
        if let Some(d) = self.dodge {
            self.dodge = (d.step + 1 < c.dodge_steps).then_some(Dodge {
                step: d.step + 1,
                ..d
            });
        }
        if acting {
            self.idle = 0.0;
        } else {
            self.idle += dt;
            if self.idle >= c.refill_delay {
                self.stamina = (self.stamina + c.refill * dt).min(c.stamina_max);
            }
        }
        beat
    }

    /// A hit on a biped facing `facing`, coming from `from` (the way from the
    /// biped to whatever hit it, (x, z), unit length).
    pub fn take_hit(&mut self, from: [f32; 2], facing: f32, c: &Combat) -> Outcome {
        if self.invincible(c) {
            return Outcome::Dodged;
        }
        let ahead = from[0] * sin(facing) + from[1] * cos(facing);
        if self.guard && ahead >= cos(c.guard_arc) {
            if self.stamina >= c.block_cost {
                self.stamina -= c.block_cost;
                self.idle = 0.0;
                return Outcome::Blocked;
            }
            // Too little stamina to hold it: the guard breaks.
            self.stamina = 0.0;
        }
        *self = Self {
            stagger: c.stagger_steps,
            ..Self::new(self.stamina)
        };
        Outcome::Taken
    }
}

/// The ground-plane frame of a biped at `feet` facing `yaw`: ahead and to
/// its side, (x, z) each.
fn frame(yaw: f32) -> ([f32; 2], [f32; 2]) {
    ([sin(yaw), cos(yaw)], [cos(yaw), -sin(yaw)])
}

/// The eight corners of box `b` in the world.
fn corners(b: &Body) -> [V3; 8] {
    let mut out = [[0.0; 3]; 8];
    for (k, c) in out.iter_mut().enumerate() {
        let s = |bit: usize, h: f32| if k & bit == 0 { -h } else { h };
        let r = rotate(b.rot, [s(1, b.half[0]), s(2, b.half[1]), s(4, b.half[2])]);
        *c = [b.pos[0] + r[0], b.pos[1] + r[1], b.pos[2] + r[2]];
    }
    out
}

/// Whether box `b` is in the hit area of a biped at `feet` facing `yaw`
/// whose attack reaches `reach` ahead and `width` to each side: on the
/// ground plane the area (from [`HIT_NEAR`] to `reach` ahead) and the box's
/// outline are not apart along any of their own sides' directions, and
/// their heights overlap (the area's: [`HIT_LOW`] to [`HIT_HIGH`]). Exact
/// for a box standing upright, a little generous for a tipped one.
pub fn in_reach(b: &Body, feet: V3, yaw: f32, reach: f32, width: f32) -> bool {
    let (ahead, side) = frame(yaw);
    let pts = corners(b);
    let (lo, hi) = pts.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| {
        (lo.min(p[1] - feet[1]), hi.max(p[1] - feet[1]))
    });
    if hi < HIT_LOW || lo > HIT_HIGH {
        return false;
    }
    let area: [[f32; 2]; 4] = [
        (HIT_NEAR, -width),
        (HIT_NEAR, width),
        (reach, -width),
        (reach, width),
    ]
    .map(|(f, s)| {
        [
            feet[0] + ahead[0] * f + side[0] * s,
            feet[2] + ahead[1] * f + side[1] * s,
        ]
    });
    // The box's own sides on the ground: its x and z axes, laid flat.
    let flat = |v: V3| {
        let l = (v[0] * v[0] + v[2] * v[2]).sqrt();
        (l > 1e-4).then(|| [v[0] / l, v[2] / l])
    };
    let axes = [
        Some(ahead),
        Some(side),
        flat(rotate(b.rot, [1.0, 0.0, 0.0])),
        flat(rotate(b.rot, [0.0, 0.0, 1.0])),
    ];
    axes.into_iter().flatten().all(|n| {
        let span = |pts: &mut dyn Iterator<Item = [f32; 2]>| {
            pts.fold((f32::MAX, f32::MIN), |(lo, hi), p| {
                (
                    lo.min(p[0] * n[0] + p[1] * n[1]),
                    hi.max(p[0] * n[0] + p[1] * n[1]),
                )
            })
        };
        let (a0, a1) = span(&mut area.iter().copied());
        let (b0, b1) = span(&mut pts.iter().map(|p| [p[0], p[2]]));
        a1 >= b0 && b1 >= a0
    })
}

/// How far point `p` is from box `b` (0 inside it).
fn distance_to(b: &Body, p: V3) -> f32 {
    let back = [-b.rot[0], -b.rot[1], -b.rot[2], b.rot[3]];
    let l = rotate(back, [p[0] - b.pos[0], p[1] - b.pos[1], p[2] - b.pos[2]]);
    let d: [f32; 3] = core::array::from_fn(|k| l[k] - l[k].clamp(-b.half[k], b.half[k]));
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

/// The nearest free box standing upright within `range` of `feet` on the
/// ground (none: nothing to lock on to).
pub fn nearest_target(zone: &Zone, feet: V3, range: f32) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, b) in zone.bodies.bodies.iter().enumerate() {
        if b.is_fixed() || b.up()[1] < FRAC_1_SQRT_2 {
            continue;
        }
        let d = ground_distance(feet, b.pos);
        if d <= range && best.is_none_or(|(_, n)| d < n) {
            best = Some((i, d));
        }
    }
    best.map(|b| b.0)
}

fn ground_distance(a: V3, b: V3) -> f32 {
    ((b[0] - a[0]) * (b[0] - a[0]) + (b[2] - a[2]) * (b[2] - a[2])).sqrt()
}

/// Put the training dummies into `zone` (a starter's own props, after the
/// scene's boxes); their boxes' indices.
pub fn add_dummies(zone: &mut Zone) -> [usize; 2] {
    DUMMIES.map(|[x, z]| {
        zone.add(Body::fixed([x, STAND_HALF[1], z], STAND_HALF));
        zone.add(Body::dynamic(
            [x, STAND_HALF[1] * 2.0 + DUMMY_HALF[1], z],
            DUMMY_HALF,
            DUMMY_MASS,
        ))
    })
}

/// The melee actions.
#[derive(Debug, Clone, Copy)]
pub struct Actions {
    pub move_x: ActionId,
    pub move_y: ActionId,
    pub light: ActionId,
    pub heavy: ActionId,
    pub block: ActionId,
    pub dodge: ActionId,
    pub lock: ActionId,
}

/// The combat values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct Tune {
    speed: F32Param,
    accel: F32Param,
    turn: F32Param,
    mass: F32Param,
    /// Wind-up, active and recovery steps of each attack, in [`Kind::ALL`]'s order.
    steps: [[F32Param; 3]; 4],
    combo_window: F32Param,
    hit_range: F32Param,
    hit_width: F32Param,
    hit_impulse: F32Param,
    heavy_multiplier: F32Param,
    finisher_multiplier: F32Param,
    attack_move: F32Param,
    dodge_distance: F32Param,
    dodge_steps: F32Param,
    dodge_invincible: F32Param,
    stamina_max: F32Param,
    light_cost: F32Param,
    heavy_cost: F32Param,
    dodge_cost: F32Param,
    block_cost: F32Param,
    stamina_refill: F32Param,
    refill_delay: F32Param,
    guard_arc: F32Param,
    guard_move: F32Param,
    stagger_steps: F32Param,
    stagger_push: F32Param,
    hit_speed: F32Param,
    lock_range: F32Param,
    lock_turn: F32Param,
}

/// A parameter that counts steps, as a whole number.
fn whole(r: &ParamRegistry, p: F32Param) -> u32 {
    r.f32(p).round().max(0.0) as u32
}

impl Tune {
    /// The walking values now (no jump: Space dodges).
    pub fn foot(&self, r: &ParamRegistry) -> Foot {
        let speed = r.f32(self.speed);
        Foot {
            walk: speed,
            run: speed,
            accel: r.f32(self.accel),
            turn: r.f32(self.turn),
            mass: r.f32(self.mass),
            ..Foot::default()
        }
    }

    /// The combat values now: the attacks' data with their tuned steps, hit
    /// area and push.
    pub fn combat(&self, r: &ParamRegistry) -> Combat {
        let (reach, width, impulse) = (
            r.f32(self.hit_range),
            r.f32(self.hit_width),
            r.f32(self.hit_impulse),
        );
        let attacks = Kind::ALL.map(|k| {
            let [w, a, rec] = self.steps[k.index()];
            let (power, cost) = match k {
                Kind::Light1 | Kind::Light2 => (1.0, r.f32(self.light_cost)),
                Kind::Light3 => (r.f32(self.finisher_multiplier), r.f32(self.light_cost)),
                Kind::Heavy => (r.f32(self.heavy_multiplier), r.f32(self.heavy_cost)),
            };
            Attack {
                windup: whole(r, w),
                active: whole(r, a).max(1),
                recovery: whole(r, rec),
                reach,
                width,
                impulse: impulse * power,
                cost,
            }
        });
        Combat {
            attacks,
            combo_window: whole(r, self.combo_window),
            attack_move: r.f32(self.attack_move),
            dodge_distance: r.f32(self.dodge_distance),
            dodge_steps: whole(r, self.dodge_steps).max(1),
            dodge_invincible: whole(r, self.dodge_invincible),
            stamina_max: r.f32(self.stamina_max),
            dodge_cost: r.f32(self.dodge_cost),
            block_cost: r.f32(self.block_cost),
            refill: r.f32(self.stamina_refill),
            refill_delay: r.f32(self.refill_delay),
            guard_arc: radians(r.f32(self.guard_arc)),
            guard_move: r.f32(self.guard_move),
            stagger_steps: whole(r, self.stagger_steps),
            stagger_push: r.f32(self.stagger_push),
            hit_speed: r.f32(self.hit_speed),
            lock_range: r.f32(self.lock_range),
            lock_turn: r.f32(self.lock_turn),
        }
    }
}

/// Register the combat parameters under `prefix` (`kit.<id>.melee`).
fn tune(kit: &mut PluginContext, prefix: &str) -> Result<Tune, PluginError> {
    let p = |n: &str| format!("{prefix}.{n}");
    let d = Combat::default();
    let f = Foot::default();
    let mut f32p = |name: &str, v: f32, lo: f32, hi: f32, unit: &str, what: &str| {
        let def = ParamDef::f32(&p(name), v).range(lo, hi).describe(what);
        kit.param_f32(if unit.is_empty() { def } else { def.unit(unit) })
    };
    let speed = f32p("speed", f.walk, 0.5, 12.0, "m/s", "Its walking speed")?;
    let accel = f32p(
        "accel",
        f.accel,
        2.0,
        120.0,
        "m/s2",
        "How fast it reaches its speed and stops",
    )?;
    let turn = f32p(
        "turn_rate",
        f.turn,
        1.0,
        40.0,
        "rad/s",
        "How fast it turns to face where it goes, or its target",
    )?;
    let mass = f32p(
        "mass",
        f.mass,
        5.0,
        300.0,
        "kg",
        "Its weight against the boxes it walks into",
    )?;
    let mut steps = Vec::with_capacity(4);
    for k in Kind::ALL {
        let a = ATTACKS[k.index()];
        let which = match k {
            Kind::Light1 => "the first light attack",
            Kind::Light2 => "the second light attack of the chain",
            Kind::Light3 => "the third light attack, the chain's last blow",
            Kind::Heavy => "the heavy attack",
        };
        let n = k.name();
        steps.push([
            kit.param_f32(
                ParamDef::f32(&p(&format!("{n}_windup")), a.windup as f32)
                    .range(0.0, 60.0)
                    .step(1.0)
                    .unit("steps")
                    .describe(&format!(
                        "Wind-up of {which}: steps (60 a second) before its hit area is live"
                    )),
            )?,
            kit.param_f32(
                ParamDef::f32(&p(&format!("{n}_active")), a.active as f32)
                    .range(1.0, 30.0)
                    .step(1.0)
                    .unit("steps")
                    .describe(&format!(
                        "Active window of {which}: steps its hit area is live"
                    )),
            )?,
            kit.param_f32(
                ParamDef::f32(&p(&format!("{n}_recovery")), a.recovery as f32)
                    .range(0.0, 90.0)
                    .step(1.0)
                    .unit("steps")
                    .describe(&format!(
                        "Recovery of {which}: steps after its active window before it can act again"
                    )),
            )?,
        ]);
    }
    let steps: [[F32Param; 3]; 4] = steps
        .try_into()
        .map_err(|_| PluginError::from("melee: four attacks".to_string()))?;
    let mut whole_p = |name: &str, v: u32, lo: f32, hi: f32, what: &str| {
        kit.param_f32(
            ParamDef::f32(&p(name), v as f32)
                .range(lo, hi)
                .step(1.0)
                .unit("steps")
                .describe(what),
        )
    };
    let combo_window = whole_p(
        "combo_window",
        d.combo_window,
        0.0,
        60.0,
        "Steps after a light attack's active window in which pressing again chains into the next of three (a press in the recovery waits for it to end)",
    )?;
    let dodge_steps = whole_p(
        "dodge_steps",
        d.dodge_steps,
        4.0,
        60.0,
        "How many steps a dodge takes to cover its distance",
    )?;
    let dodge_invincible = whole_p(
        "dodge_invincible",
        d.dodge_invincible,
        0.0,
        60.0,
        "Invincible steps at the start of a dodge: a hit then does nothing",
    )?;
    let stagger_steps = whole_p(
        "stagger_steps",
        d.stagger_steps,
        0.0,
        120.0,
        "Steps it reels after a hit it took: no attack, guard, dodge or walking",
    )?;
    let mut f32p = |name: &str, v: f32, lo: f32, hi: f32, unit: &str, what: &str| {
        let def = ParamDef::f32(&p(name), v).range(lo, hi).describe(what);
        kit.param_f32(if unit.is_empty() { def } else { def.unit(unit) })
    };
    let a = ATTACKS[0];
    Ok(Tune {
        speed,
        accel,
        turn,
        mass,
        steps,
        combo_window,
        hit_range: f32p(
            "hit_range",
            a.reach,
            0.6,
            4.0,
            "m",
            "How far ahead of the biped an attack's hit area reaches",
        )?,
        hit_width: f32p(
            "hit_width",
            a.width,
            0.1,
            2.0,
            "m",
            "How far to each side of the biped an attack's hit area reaches",
        )?,
        hit_impulse: f32p(
            "hit_impulse",
            a.impulse,
            0.0,
            200.0,
            "kg m/s",
            "A light blow's push on a free box, away from the biped",
        )?,
        heavy_multiplier: f32p(
            "heavy_multiplier",
            HEAVY,
            1.0,
            10.0,
            "x",
            "How many times harder than a light blow the heavy attack pushes",
        )?,
        finisher_multiplier: f32p(
            "finisher_multiplier",
            FINISHER,
            1.0,
            10.0,
            "x",
            "How many times harder than a light blow the chain's last (third) blow pushes",
        )?,
        attack_move: f32p(
            "attack_move",
            d.attack_move,
            0.0,
            1.0,
            "share",
            "Its speed while it attacks, as a share of its walking speed",
        )?,
        dodge_distance: f32p(
            "dodge_distance",
            d.dodge_distance,
            0.5,
            10.0,
            "m",
            "How far a dodge moves it",
        )?,
        dodge_steps,
        dodge_invincible,
        stamina_max: f32p(
            "stamina_max",
            d.stamina_max,
            1.0,
            1000.0,
            "pts",
            "The most stamina it has (it starts full)",
        )?,
        light_cost: f32p(
            "light_cost",
            a.cost,
            0.0,
            200.0,
            "pts",
            "Stamina a light attack costs",
        )?,
        heavy_cost: f32p(
            "heavy_cost",
            ATTACKS[3].cost,
            0.0,
            200.0,
            "pts",
            "Stamina the heavy attack costs",
        )?,
        dodge_cost: f32p(
            "dodge_cost",
            d.dodge_cost,
            0.0,
            200.0,
            "pts",
            "Stamina a dodge costs",
        )?,
        block_cost: f32p(
            "block_cost",
            d.block_cost,
            0.0,
            200.0,
            "pts",
            "Stamina a hit stopped by the guard costs (with less left, the guard breaks)",
        )?,
        stamina_refill: f32p(
            "stamina_refill",
            d.refill,
            0.0,
            500.0,
            "1/s",
            "Stamina a second it gets back while idle",
        )?,
        refill_delay: f32p(
            "refill_delay",
            d.refill_delay,
            0.0,
            5.0,
            "s",
            "How long it must be idle (no attack, guard, dodge or stagger) before stamina refills",
        )?,
        guard_arc: f32p(
            "guard_arc",
            70.0,
            5.0,
            180.0,
            "deg",
            "The guard stops hits coming from within this angle each side of ahead",
        )?,
        guard_move: f32p(
            "guard_move",
            d.guard_move,
            0.0,
            1.0,
            "share",
            "Its speed behind its guard, as a share of its walking speed",
        )?,
        stagger_steps,
        stagger_push: f32p(
            "stagger_push",
            d.stagger_push,
            0.0,
            20.0,
            "m/s",
            "How hard a hit it takes shoves it",
        )?,
        hit_speed: f32p(
            "hit_speed",
            d.hit_speed,
            0.5,
            30.0,
            "m/s",
            "A free box running into the biped faster than this is a hit (the grey zone's stand-in for an enemy's blow)",
        )?,
        lock_range: f32p(
            "lock_range",
            d.lock_range,
            1.0,
            40.0,
            "m",
            "How near a target must be to lock on to it; the lock lets go beyond it",
        )?,
        lock_turn: f32p(
            "lock_turn",
            d.lock_turn,
            0.5,
            30.0,
            "1/s",
            "How fast the camera swings round behind the biped to frame it and its target",
        )?,
    })
}

/// What the run did, counted.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Tally {
    /// Blows that landed, by attack ([`Kind::ALL`]'s order).
    pub hits: [u32; 4],
    /// Attacks started, by attack.
    pub swings: [u32; 4],
    /// The longest chain of light attacks (1 to 3).
    pub chain_best: u32,
    pub dodges: u32,
    pub blocked: u32,
    pub taken: u32,
    pub dodged_hits: u32,
    pub refused: u32,
    pub lock_ons: u32,
    /// Locks let go because the target was out of range.
    pub lock_lost: u32,
    /// The least stamina it had.
    pub stamina_low: f32,
}

/// The starter's state.
pub struct Melee {
    actions: Actions,
    look: LookActions,
    tune: Tune,
    orbit: OrbitTune,
    cam_tune: CamTune,
    pub walker: Walker,
    pub fighter: Fighter,
    /// The combat values last read (what [`Melee::take_hit`] goes by).
    pub combat: Combat,
    pub cam: Orbit,
    fov: f32,
    look_at: f32,
    /// The box locked on to.
    pub lock: Option<usize>,
    /// The dummies' boxes in the zone.
    pub dummies: [usize; 2],
    /// The boxes the swing under way has hit.
    struck: Vec<usize>,
    /// Boxes that hit the biped lately, and the steps until they may again.
    bumped: Vec<(usize, u32)>,
    /// The light chain under way (1 to 3; 0: none).
    chain_len: u32,
    pub tally: Tally,
}

/// The touch layout: a move stick on the left; on the right a look pad to
/// drag (the mouse's look actions) and a turn stick (the arrow keys'), the
/// Attack, Heavy, Block, Dodge and Lock buttons and the pause button. Every
/// action a key drives has a control here.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(
            Stick::two_axis("move", "move_x", "move_y")
                .dynamic(TouchZone::LEFT_HALF)
                .at(Anchor::BottomLeft, 8.0, 16.0)
                .label("Move"),
        )
        .look_pad(
            LookPad::new("look", "aim_x", "aim_y")
                .zone(TouchZone::RIGHT_HALF)
                .sensitivity(LOOK_PAD_SENSITIVITY),
        )
        .stick(
            Stick::two_axis("turn", "look_x", "look_y")
                .fixed()
                .at(Anchor::BottomRight, 44.0, 8.0)
                .label("Turn"),
        )
        .button(Button::tap("attack", "light", "Attack").primary().at(
            Anchor::BottomRight,
            4.0,
            6.0,
        ))
        .button(Button::tap("heavy", "heavy", "Heavy").at(Anchor::BottomRight, 25.0, 4.0))
        .button(Button::hold("block", "block", "Block").at(Anchor::BottomRight, 23.0, 21.0))
        .button(Button::tap("dodge", "dodge", "Dodge").at(Anchor::BottomRight, 4.0, 27.0))
        .button(Button::tap("lock", "lock", "Lock").at(Anchor::BottomRight, 4.0, 44.0))
        .pause("pause")
}

/// Register the starter under `prefix` (parameters `<prefix>.melee.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Melee, PluginError> {
    let actions = Actions {
        move_x: action(
            kit,
            ActionDef::axis("move_x", &["keys:KeyA/KeyD", "pad:axis:0"]),
            "Move left and right.",
        )?,
        move_y: action(
            kit,
            ActionDef::axis("move_y", &["keys:KeyW/KeyS", "pad:axis:1"]),
            "Move forward and back.",
        )?,
        light: action(
            kit,
            ActionDef::button("light", &["mouse:0", "pad:button:2"]),
            "Light attack; again within its combo window, the next of three.",
        )?,
        heavy: action(
            kit,
            ActionDef::button("heavy", &["mouse:2", "pad:button:3"]),
            "Heavy attack: slower, and it hits harder.",
        )?,
        block: action(
            kit,
            ActionDef::button(
                "block",
                &["key:ShiftLeft", "key:ShiftRight", "pad:button:4"],
            ),
            "Hold a guard in front.",
        )?,
        dodge: action(
            kit,
            ActionDef::button("dodge", &["key:Space", "pad:button:1"]),
            "Dodge a short way, invincible at first.",
        )?,
        lock: action(
            kit,
            ActionDef::button("lock", &["key:Tab", "pad:button:11"]),
            "Lock on to the nearest target; again to let go.",
        )?,
    };
    // The mouse turns the camera while held or through the pointer lock (a
    // click asks for it), as in Explore; the same click is a light attack.
    let look = look_actions(kit)?;
    kit.touch_controls(touch_layout())?;
    let p = format!("{prefix}.melee");
    let cam = Cam::default();
    let tune = tune(kit, &p)?;
    let combat = Combat::default();
    Ok(Melee {
        actions,
        look,
        tune,
        orbit: orbit_tune(kit, &p)?,
        cam_tune: cam_tune(kit, &p, cam)?,
        walker: Walker::at(START, START_YAW),
        fighter: Fighter::new(combat.stamina_max),
        combat,
        cam: start_cam(cam.look_height),
        fov: FOV_Y,
        look_at: cam.look_height,
        lock: None,
        dummies: [0; 2],
        struck: Vec::new(),
        bumped: Vec::new(),
        chain_len: 0,
        tally: Tally {
            stamina_low: combat.stamina_max,
            ..Tally::default()
        },
    })
}

fn focus(feet: V3, look_at: f32) -> V3 {
    [feet[0], feet[1] + look_at, feet[2]]
}

fn start_cam(look_at: f32) -> Orbit {
    Orbit::behind(focus(START, look_at), START_YAW)
}

/// One run of the script: the way to walk on the ground, (x, z) (the world's,
/// so the run does not hang on where the camera turned), and the buttons.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Auto {
    dir: [f32; 2],
    press: Press,
}

const REST: Auto = Auto {
    dir: [0.0; 2],
    press: Press {
        light: false,
        heavy: false,
        block: false,
        dodge: false,
        lock: false,
    },
};
const fn walk(x: f32, z: f32) -> Auto {
    Auto {
        dir: [x, z],
        ..REST
    }
}
const fn tap(press: Press) -> Auto {
    Auto {
        dir: [0.0; 2],
        press,
    }
}
const NONE: Press = REST.press;
const LIGHT: Auto = tap(Press {
    light: true,
    ..NONE
});
const HEAVY_PRESS: Auto = tap(Press {
    heavy: true,
    ..NONE
});
const DODGE: Auto = tap(Press {
    dodge: true,
    ..NONE
});
const LOCK: Auto = tap(Press { lock: true, ..NONE });
/// From where the dodge ends towards the row of cubes (x, z), unit length.
const TO_CUBES: [f32; 2] = [-0.588, 0.809];

/// The automatic run: walk up to the first training dummy and lock on to
/// it (the nearest standing box); a light combo of three into it (each
/// press in the last one's recovery, inside its combo window) until it tips
/// off its stand; dodge back (the stick let go) and let go of the lock; walk
/// round to the row of cubes, face along it from the side and a heavy attack
/// into its first two cubes, which tip; rest while they settle.
const SCRIPT: &[(u32, Auto)] = &[
    (20, REST),
    (62, walk(-1.0, 0.0)),
    (20, REST),
    (1, LOCK),
    (15, REST),
    (1, LIGHT),
    (13, REST),
    (1, LIGHT),
    (22, REST),
    (1, LIGHT),
    (70, REST),
    (1, DODGE),
    (30, REST),
    (1, LOCK),
    (10, REST),
    (51, walk(TO_CUBES[0], TO_CUBES[1])),
    (16, walk(0.0, 1.0)),
    (24, REST),
    (1, HEAVY_PRESS),
    (100, REST),
];

impl Melee {
    /// The biped, the camera and the fight at the start, the counts at zero.
    fn restart(&mut self) {
        self.walker = Walker::at(START, START_YAW);
        self.cam = start_cam(self.look_at);
        self.fighter = Fighter::new(self.combat.stamina_max);
        self.lock = None;
        self.struck.clear();
        self.bumped.clear();
        self.chain_len = 0;
        self.tally = Tally {
            stamina_low: self.combat.stamina_max,
            ..Tally::default()
        };
    }

    /// A hit on the biped from `from` (the way from it to the hitter, (x, z),
    /// unit length), as a game's enemy gives one: dodged in the invincible
    /// steps, stopped by a guard facing it (for stamina), otherwise taken:
    /// it reels for the stagger steps, shoved away from the hit.
    pub fn take_hit(&mut self, from: [f32; 2]) -> Outcome {
        let c = self.combat;
        let out = self.fighter.take_hit(from, self.walker.yaw, &c);
        match out {
            Outcome::Dodged => self.tally.dodged_hits += 1,
            Outcome::Blocked => self.tally.blocked += 1,
            Outcome::Taken => {
                self.tally.taken += 1;
                self.chain_len = 0;
                self.walker.vel[0] -= from[0] * c.stagger_push;
                self.walker.vel[2] -= from[1] * c.stagger_push;
            }
        }
        out
    }

    /// The swing's live hit area against every free box it has not hit yet:
    /// each one in it is pushed away from the biped, at chest height.
    fn strike(&mut self, zone: &mut Zone, kind: Kind) {
        let a = self.combat.attacks[kind.index()];
        let (feet, yaw) = (self.walker.pos, self.walker.yaw);
        let (ahead, _) = frame(yaw);
        for i in 0..zone.bodies.bodies.len() {
            let b = zone.bodies.bodies[i];
            if b.is_fixed()
                || self.struck.contains(&i)
                || !in_reach(&b, feet, yaw, a.reach, a.width)
            {
                continue;
            }
            let (dx, dz) = (b.pos[0] - feet[0], b.pos[2] - feet[2]);
            let l = (dx * dx + dz * dz).sqrt();
            let away = if l > 1e-3 { [dx / l, dz / l] } else { ahead };
            let (lo, hi) = corners(&b)
                .iter()
                .fold((f32::MAX, f32::MIN), |(lo, hi), p| {
                    (lo.min(p[1]), hi.max(p[1]))
                });
            let y = (feet[1] + HIT_Y).clamp(lo + 0.05, (hi - 0.05).max(lo + 0.05));
            zone.bodies.apply_impulse(
                i,
                [b.pos[0], y, b.pos[2]],
                [away[0] * a.impulse, 0.0, away[1] * a.impulse],
            );
            self.struck.push(i);
            self.tally.hits[kind.index()] += 1;
        }
    }

    /// Free boxes running into the biped faster than the hit speed: each is
    /// a hit from its side (then not again for [`HIT_AGAIN`] steps).
    fn hits_on_me(&mut self, zone: &Zone) {
        self.bumped.retain_mut(|(_, wait)| {
            *wait = wait.saturating_sub(1);
            *wait > 0
        });
        let feet = self.walker.pos;
        let body = [feet[0], feet[1] + BODY_Y, feet[2]];
        for (i, b) in zone.bodies.bodies.iter().enumerate() {
            if b.is_fixed() || b.asleep || self.bumped.iter().any(|(j, _)| *j == i) {
                continue;
            }
            let (dx, dz) = (feet[0] - b.pos[0], feet[2] - b.pos[2]);
            let l = (dx * dx + dz * dz).sqrt();
            if l < 1e-3 {
                continue;
            }
            let closing = (b.vel[0] * dx + b.vel[2] * dz) / l;
            if closing < self.combat.hit_speed || distance_to(b, body) > BODY_R {
                continue;
            }
            self.bumped.push((i, HIT_AGAIN));
            self.take_hit([-dx / l, -dz / l]);
        }
    }
}

impl Mechanic for Melee {
    fn id(&self) -> &'static str {
        "melee"
    }

    fn reset(&mut self, zone: &mut Zone) {
        self.dummies = add_dummies(zone);
        self.restart();
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let (foot, c, cam, sens, rate) = {
            let r = s.world.res::<ParamRegistry>();
            (
                self.tune.foot(&r),
                self.tune.combat(&r),
                self.cam_tune.values(&r),
                r.f32(self.orbit.sens),
                r.f32(self.orbit.rate),
            )
        };
        self.combat = c;
        self.look_at = cam.look_height;
        let (dir, press) = match s.auto {
            Some(step) => {
                let a = script_at(SCRIPT, step).unwrap_or_default();
                (a.dir, a.press)
            }
            None => {
                let i = s.world.res::<Input>();
                let k = self.actions;
                let dir = self.cam.steer(
                    i.value(k.move_x).clamp(-1.0, 1.0),
                    i.value(k.move_y).clamp(-1.0, 1.0),
                );
                (
                    dir,
                    Press {
                        light: i.just_pressed(k.light),
                        heavy: i.just_pressed(k.heavy),
                        block: i.down(k.block),
                        dodge: i.just_pressed(k.dodge),
                        lock: i.just_pressed(k.lock),
                    },
                )
            }
        };
        let feet = self.walker.pos;

        // Lock on to the nearest standing box in range, or let go; out of range it lets go by itself.
        if press.lock {
            self.lock = match self.lock {
                Some(_) => None,
                None => nearest_target(s.zone, feet, c.lock_range),
            };
            self.tally.lock_ons += u32::from(self.lock.is_some());
        }
        if let Some(t) = self.lock
            && s.zone
                .bodies
                .bodies
                .get(t)
                .is_none_or(|b| ground_distance(feet, b.pos) > c.lock_range)
        {
            self.lock = None;
            self.tally.lock_lost += 1;
        }

        // The fight: a dodge goes where the stick points, straight back with it let go.
        let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
        let (ahead, _) = frame(self.walker.yaw);
        let dodge_dir = if len > 0.1 {
            [dir[0] / len, dir[1] / len]
        } else {
            [-ahead[0], -ahead[1]]
        };
        let beat = self.fighter.tick(&press, dodge_dir, &c, s.dt);
        if let Some(k) = beat.started {
            self.struck.clear();
            self.tally.swings[k.index()] += 1;
            self.chain_len = match k {
                Kind::Light1 => 1,
                Kind::Light2 | Kind::Light3 => self.chain_len + 1,
                Kind::Heavy => 0,
            };
            self.tally.chain_best = self.tally.chain_best.max(self.chain_len);
        }
        self.tally.dodges += u32::from(beat.dodged);
        self.tally.refused += u32::from(beat.refused);

        // Walking: slowed while it attacks or guards, a burst while it dodges, none while it reels.
        let facing = self.walker.yaw;
        let mut t = foot;
        let (mut way, mut hold_facing) = (dir, true);
        match beat.motion {
            Motion::Free => hold_facing = false,
            Motion::Attack => t.walk *= c.attack_move,
            Motion::Guard => t.walk *= c.guard_move,
            Motion::Dodge { dir, .. } => {
                way = dir;
                t.walk = c.dodge_distance / (c.dodge_steps as f32 * s.dt).max(1e-4);
                t.accel = t.walk / s.dt.max(1e-4);
            }
            Motion::Stagger => way = [0.0; 2],
        }
        t.run = t.walk;
        self.walker.step(
            s.zone,
            &FootInput {
                dir: way,
                run: false,
                jump: false,
                held: false,
                air_jumps: 0,
            },
            &t,
            s.dt,
        );
        if let Motion::Dodge { last: true, .. } = beat.motion {
            // The dodge ends where it got to: no slide on.
            self.walker.vel[0] = 0.0;
            self.walker.vel[2] = 0.0;
        }
        // It faces its target while locked on, and holds its facing through an attack, a guard, a dodge or a stagger.
        let target = self
            .lock
            .and_then(|i| s.zone.bodies.bodies.get(i))
            .map(|b| b.pos);
        if let Some(tp) = target {
            let (dx, dz) = (tp[0] - self.walker.pos[0], tp[2] - self.walker.pos[2]);
            let step = foot.turn * s.dt;
            if dx * dx + dz * dz > 0.01 {
                self.walker.yaw = wrap(facing + wrap(atan2(dx, dz) - facing).clamp(-step, step));
            } else {
                self.walker.yaw = facing;
            }
        } else if hold_facing {
            self.walker.yaw = facing;
        }

        if let Some(k) = beat.live {
            self.strike(s.zone, k);
        }
        self.hits_on_me(s.zone);
        if beat.started.is_none() && self.fighter.swing.is_none() && self.fighter.chain.is_none() {
            self.chain_len = 0;
        }
        self.tally.stamina_low = self.tally.stamina_low.min(self.fighter.stamina);

        // The camera: the Explore orbit camera; locked on, it swings round behind
        // the biped along the line to the target and frames both.
        let turn = if s.auto.is_some() {
            (0.0, 0.0)
        } else {
            self.look.turn(s.world, sens, rate, s.dt)
        };
        let me = focus(self.walker.pos, cam.look_height);
        let (aim, frame_out) = match target {
            Some(tp) => {
                let (dx, dz) = (tp[0] - me[0], tp[2] - me[2]);
                let sep = (dx * dx + dz * dz).sqrt();
                if sep > 0.1 {
                    self.cam.yaw = wrap(
                        self.cam.yaw + wrap(atan2(dx, dz) - self.cam.yaw) * ease(c.lock_turn, s.dt),
                    );
                }
                (
                    [
                        (me[0] + tp[0]) * 0.5,
                        (me[1] + tp[1]) * 0.5,
                        (me[2] + tp[2]) * 0.5,
                    ],
                    sep * 0.5,
                )
            }
            None => (me, 0.0),
        };
        let turn = if target.is_some() {
            (0.0, turn.1)
        } else {
            turn
        };
        self.cam
            .turn_within(turn, radians(cam.pitch_min), radians(cam.pitch_max));
        self.fov = self.orbit.drive(s.world, &mut self.cam, None, aim, s.dt);
        self.cam.dist += frame_out;
        self.cam.clear(&s.zone.bodies, cam.margin, cam.glide, s.dt);
    }

    fn player(&self) -> Player {
        Player {
            pos: self.walker.pos,
            on_box: self.walker.on_box,
        }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn draw(&self, d: &mut Draw<'_>) {
        d.rw.camera = self.cam.pose(self.fov);
        let w = &self.walker;
        biped(
            d.rw,
            &d.paint,
            w.pos,
            w.yaw,
            w.stride,
            w.speed(),
            !w.grounded,
        );
        let f = Frame::facing(w.pos, w.yaw);
        let no_turn = [0.0, 0.0, 0.0, 1.0];
        // The striking arm: drawn back in the wind-up, out to the hit range in
        // the active window (the live area marked on the ground), coming back in
        // the recovery. The heavy arm is thicker; the third blow comes from the left.
        if let Some(sw) = self.fighter.swing {
            let a = self.combat.attacks[sw.kind.index()];
            let t = sw.step as f32;
            let out = if a.live(sw.step) {
                1.0
            } else if sw.step < a.windup {
                -0.3 * t / a.windup.max(1) as f32
            } else {
                1.0 - (t - (a.windup + a.active) as f32) / a.recovery.max(1) as f32
            };
            let len = 0.3 + (a.reach - 0.3) * out.max(0.0);
            let side = if sw.kind == Kind::Light3 { 0.28 } else { -0.28 };
            let thick = if sw.kind == Kind::Heavy { 0.2 } else { 0.12 };
            f.part(
                d.rw,
                &d.paint,
                MeshId::CUBE,
                [side, HIT_Y, out.min(0.0) + len * 0.5],
                no_turn,
                [thick, thick, len],
                BODY * 0.7,
            );
            if a.live(sw.step) {
                let mid = f.point([0.0, 0.02, (HIT_NEAR + a.reach) * 0.5]);
                let mut m = MeshInstance::new(MeshId::PLANE, mid);
                m.rotation = f.rot;
                m.scale = [a.width * 2.0, 1.0, a.reach - HIT_NEAR];
                m.material = d.paint.material;
                m.color = d.paint.grey(MARK * 2.0);
                d.rw.draw_decal(m);
            }
        }
        // The guard: a slab held up in front.
        if self.fighter.guard {
            f.part(
                d.rw,
                &d.paint,
                MeshId::CUBE,
                [0.0, 1.15, 0.42],
                no_turn,
                [0.75, 0.9, 0.08],
                BODY * 0.6,
            );
        }
        // Invincible in a dodge: a pale mark on the ground under it.
        if self.fighter.invincible(&self.combat) {
            f.part(
                d.rw,
                &d.paint,
                MeshId::CYLINDER,
                [0.0, 0.02, 0.0],
                no_turn,
                [1.0, 0.03, 1.0],
                BODY,
            );
        }
        // The lock-on: a dark diamond over the target.
        if let Some(b) = self.lock.and_then(|i| d.zone.bodies.bodies.get(i)) {
            let top = corners(b).iter().fold(f32::MIN, |h, p| h.max(p[1]));
            let mut m = MeshInstance::new(MeshId::CUBE, [b.pos[0], top + 0.45, b.pos[2]]);
            m.rotation = quat_mul(
                quat_axis_angle([0.0, 1.0, 0.0], self.cam.yaw),
                quat_axis_angle([0.0, 0.0, 1.0], core::f32::consts::FRAC_PI_4),
            );
            m.scale = [0.2, 0.2, 0.06];
            m.material = d.paint.material;
            m.color = d.paint.grey(MARK);
            d.rw.draw_mesh(m);
        }
        // Stamina: a bar over its head, square to the camera, full to the right.
        let share = (self.fighter.stamina / self.combat.stamina_max.max(1e-3)).clamp(0.0, 1.0);
        let bar = Frame::facing([w.pos[0], w.pos[1] + 2.05, w.pos[2]], self.cam.yaw);
        bar.part(
            d.rw,
            &d.paint,
            MeshId::CUBE,
            [0.0, 0.0, 0.0],
            no_turn,
            [0.8, 0.07, 0.03],
            MARK * 2.0,
        );
        if share > 0.0 {
            bar.part(
                d.rw,
                &d.paint,
                MeshId::CUBE,
                [0.4 - 0.4 * share, 0.0, -0.01],
                no_turn,
                [0.8 * share, 0.09, 0.04],
                BODY,
            );
        }
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        let t = &self.tally;
        let n = |v: u32| v as f32;
        vec![
            ("light1_hits", n(t.hits[0])),
            ("light2_hits", n(t.hits[1])),
            ("light3_hits", n(t.hits[2])),
            ("heavy_hits", n(t.hits[3])),
            ("chain_best", n(t.chain_best)),
            ("heavies", n(t.swings[3])),
            ("dodges", n(t.dodges)),
            ("blocked", n(t.blocked)),
            ("taken", n(t.taken)),
            ("refused", n(t.refused)),
            ("lock_ons", n(t.lock_ons)),
            ("lock_lost", n(t.lock_lost)),
            ("locked", f32::from(u8::from(self.lock.is_some()))),
            ("stamina", self.fighter.stamina),
            ("stamina_low", t.stamina_low),
            ("heading", self.walker.yaw),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::Scene;

    const DT: f32 = 1.0 / 60.0;

    /// Tick a fighter `n` times with no buttons; how many of those steps a
    /// hit area was live.
    fn idle(f: &mut Fighter, c: &Combat, n: u32) -> u32 {
        (0..n)
            .map(|_| u32::from(f.tick(&Press::default(), [0.0, -1.0], c, DT).live.is_some()))
            .sum()
    }

    fn press(light: bool, heavy: bool) -> Press {
        Press {
            light,
            heavy,
            ..Press::default()
        }
    }

    #[test]
    fn an_attack_is_a_wind_up_an_active_window_and_a_recovery_and_its_area_is_live_only_in_the_window()
     {
        let c = Combat::default();
        let a = c.attacks[0];
        let mut f = Fighter::new(100.0);
        let mut live = Vec::new();
        let first = f.tick(&press(true, false), [0.0; 2], &c, DT);
        assert_eq!(first.started, Some(Kind::Light1));
        live.push(first.live.is_some());
        for _ in 1..a.steps() + 5 {
            live.push(f.tick(&Press::default(), [0.0; 2], &c, DT).live.is_some());
        }
        let on: Vec<usize> = live
            .iter()
            .enumerate()
            .filter(|(_, l)| **l)
            .map(|(k, _)| k)
            .collect();
        assert_eq!(
            on,
            (a.windup as usize..(a.windup + a.active) as usize).collect::<Vec<_>>(),
            "live in steps {}..{} only",
            a.windup,
            a.windup + a.active
        );
        assert!(f.swing.is_none(), "over after {} steps", a.steps());
        // The heavy one is slower: a longer wind-up, and longer to the end.
        let h = c.attacks[Kind::Heavy.index()];
        assert!(h.windup > a.windup && h.steps() > a.steps() && h.impulse > a.impulse);
    }

    #[test]
    fn a_light_press_in_the_combo_window_chains_into_the_next_of_three_and_a_late_one_starts_again()
    {
        let c = Combat::default();
        let mut f = Fighter::new(1000.0);
        let mut kinds = Vec::new();
        let mut go = |f: &mut Fighter, p: Press| {
            let b = f.tick(&p, [0.0; 2], &c, DT);
            if let Some(k) = b.started {
                kinds.push(k);
            }
        };
        go(&mut f, press(true, false));
        // In the wind-up a press does nothing.
        go(&mut f, press(true, false));
        for _ in 0..12 {
            go(&mut f, Press::default());
        }
        // Step 14 of the first: in its recovery and its combo window: queued.
        go(&mut f, press(true, false));
        for _ in 0..30 {
            go(&mut f, Press::default());
        }
        // The second started at the end of the first's recovery; now in its window.
        go(&mut f, press(true, false));
        for _ in 0..60 {
            go(&mut f, Press::default());
        }
        // After the third the chain starts again.
        go(&mut f, press(true, false));
        assert_eq!(
            kinds,
            vec![Kind::Light1, Kind::Light2, Kind::Light3, Kind::Light1],
            "{kinds:?}"
        );

        // A press after the window has passed starts the chain again too.
        let mut f = Fighter::new(1000.0);
        f.tick(&press(true, false), [0.0; 2], &c, DT);
        idle(&mut f, &c, c.attacks[0].steps() + c.combo_window);
        let b = f.tick(&press(true, false), [0.0; 2], &c, DT);
        assert_eq!(b.started, Some(Kind::Light1));
        // One just inside it, after the recovery, chains at once.
        let mut f = Fighter::new(1000.0);
        f.tick(&press(true, false), [0.0; 2], &c, DT);
        let a = c.attacks[0];
        idle(
            &mut f,
            &c,
            a.steps() - 1 + (c.combo_window - a.recovery) - 1,
        );
        let b = f.tick(&press(true, false), [0.0; 2], &c, DT);
        assert_eq!(b.started, Some(Kind::Light2), "{f:?}");
    }

    #[test]
    fn stamina_pays_for_attacks_and_dodges_refuses_what_it_cant_pay_and_refills_when_idle() {
        let c = Combat::default();
        let mut f = Fighter::new(30.0);
        f.tick(&press(true, false), [0.0; 2], &c, DT);
        assert_eq!(f.stamina, 30.0 - c.attacks[0].cost);
        idle(&mut f, &c, 40);
        // 18 left: a heavy (28) is refused, a dodge (22) too.
        let b = f.tick(&press(false, true), [0.0; 2], &c, DT);
        assert!(b.refused && b.started.is_none());
        let b = f.tick(
            &Press {
                dodge: true,
                ..Press::default()
            },
            [1.0, 0.0],
            &c,
            DT,
        );
        assert!(b.refused && f.dodge.is_none());
        // Idle: nothing for the delay, then the refill rate, up to the maximum.
        let mut f = Fighter::new(50.0);
        idle(&mut f, &c, (c.refill_delay * 60.0) as u32 - 2);
        assert_eq!(f.stamina, 50.0, "not before the delay");
        idle(&mut f, &c, 62);
        assert!(
            (f.stamina - (50.0 + c.refill)).abs() < 2.0,
            "about a second of refill: {}",
            f.stamina
        );
        idle(&mut f, &c, 600);
        assert_eq!(f.stamina, c.stamina_max);
        // Holding the guard is not idle.
        let mut f = Fighter::new(50.0);
        for _ in 0..120 {
            f.tick(
                &Press {
                    block: true,
                    ..Press::default()
                },
                [0.0; 2],
                &c,
                DT,
            );
        }
        assert!(f.guard && f.stamina == 50.0);
    }

    #[test]
    fn the_guard_stops_hits_from_the_front_a_dodge_is_invincible_at_first_and_anything_else_staggers()
     {
        let c = Combat::default();
        let facing = 0.0; // looking along +z
        let guarded = || {
            let mut f = Fighter::new(100.0);
            f.tick(
                &Press {
                    block: true,
                    ..Press::default()
                },
                [0.0; 2],
                &c,
                DT,
            );
            f
        };
        let mut f = guarded();
        assert_eq!(f.take_hit([0.0, 1.0], facing, &c), Outcome::Blocked);
        assert_eq!(f.stamina, 100.0 - c.block_cost);
        assert_eq!(
            f.take_hit([sin(radians(60.0)), cos(radians(60.0))], facing, &c),
            Outcome::Blocked,
            "inside the 70 degree arc"
        );
        let mut f = guarded();
        assert_eq!(
            f.take_hit([1.0, 0.0], facing, &c),
            Outcome::Taken,
            "from the side"
        );
        assert!(f.stagger == c.stagger_steps && !f.guard);
        // Reeling: no attack, no guard until it is over.
        let b = f.tick(
            &Press {
                light: true,
                block: true,
                ..Press::default()
            },
            [0.0; 2],
            &c,
            DT,
        );
        assert!(b.started.is_none() && b.motion == Motion::Stagger && !f.guard);
        let mut f = guarded();
        assert_eq!(
            f.take_hit([0.0, -1.0], facing, &c),
            Outcome::Taken,
            "from behind"
        );
        // Too little stamina: the guard breaks.
        let mut f = guarded();
        f.stamina = c.block_cost - 1.0;
        assert_eq!(f.take_hit([0.0, 1.0], facing, &c), Outcome::Taken);
        assert_eq!(f.stamina, 0.0);
        // Without the guard every hit is taken.
        let mut f = Fighter::new(100.0);
        assert_eq!(f.take_hit([0.0, 1.0], facing, &c), Outcome::Taken);
        // A dodge: invincible for its first steps, then not.
        let mut f = Fighter::new(100.0);
        let b = f.tick(
            &Press {
                dodge: true,
                ..Press::default()
            },
            [1.0, 0.0],
            &c,
            DT,
        );
        assert!(
            b.dodged
                && matches!(
                    b.motion,
                    Motion::Dodge {
                        dir: [1.0, 0.0],
                        last: false
                    }
                )
        );
        let mut invincible = 0;
        for _ in 0..c.dodge_steps {
            let mut probe = f;
            invincible += u32::from(probe.take_hit([0.0, 1.0], facing, &c) == Outcome::Dodged);
            f.tick(&Press::default(), [0.0; 2], &c, DT);
        }
        assert_eq!(
            invincible,
            c.dodge_invincible - 1,
            "the steps after the first that are still invincible"
        );
        assert!(f.dodge.is_none());
    }

    #[test]
    fn the_hit_area_is_ahead_of_the_biped_within_its_range_and_width() {
        let feet = [0.0; 3];
        let cube = |x: f32, z: f32| Body::dynamic([x, 0.5, z], [0.5; 3], 12.0);
        // Facing +z, reach 1.7, width 0.7.
        assert!(
            in_reach(&cube(0.0, 1.5), feet, 0.0, 1.7, 0.7),
            "straight ahead"
        );
        assert!(
            in_reach(&cube(1.1, 1.5), feet, 0.0, 1.7, 0.7),
            "its edge inside the width"
        );
        assert!(
            !in_reach(&cube(1.3, 1.5), feet, 0.0, 1.7, 0.7),
            "too far to the side"
        );
        assert!(
            !in_reach(&cube(0.0, 2.3), feet, 0.0, 1.7, 0.7),
            "beyond the range"
        );
        assert!(!in_reach(&cube(0.0, -1.0), feet, 0.0, 1.7, 0.7), "behind");
        assert!(
            in_reach(&cube(0.0, -1.0), feet, core::f32::consts::PI, 1.7, 0.7),
            "behind, once it turns round"
        );
        // A box lying flat on the ground is under the area; one high above is over it.
        assert!(!in_reach(
            &Body::dynamic([0.0, 0.1, 1.2], [0.5, 0.1, 0.5], 5.0),
            feet,
            0.0,
            1.7,
            0.7
        ));
        assert!(!in_reach(
            &Body::dynamic([0.0, 2.6, 1.2], [0.5, 0.5, 0.5], 5.0),
            feet,
            0.0,
            1.7,
            0.7
        ));
        // Turned 45 degrees about up: its corner reaches nearer than its middle.
        let q = quat_axis_angle([0.0, 1.0, 0.0], core::f32::consts::FRAC_PI_4);
        assert!(
            in_reach(&cube(0.0, 2.35).rotated(q), feet, 0.0, 1.7, 0.7),
            "its corner is 0.71 m out from its middle"
        );
        assert!(!in_reach(&cube(0.0, 2.45).rotated(q), feet, 0.0, 1.7, 0.7));
    }

    #[test]
    fn a_dummy_stands_still_on_its_stand_until_it_is_hit_and_one_light_blow_only_rocks_it() {
        let blow = |impulse: f32| {
            let mut z = Zone::new(Scene::Shared);
            let [d, _] = add_dummies(&mut z);
            let at = z.bodies.bodies[d].pos;
            for _ in 0..240 {
                z.step(DT);
            }
            let rest = z.bodies.bodies[d].pos;
            assert!(
                z.knocked() == 0
                    && (rest[0] - at[0]).abs() < 1e-3
                    && (rest[1] - at[1]).abs() < 0.01,
                "it stands on its stand: {at:?} to {rest:?}"
            );
            // A blow from the +x side (the biped at x -5.6), at chest height.
            z.bodies
                .apply_impulse(d, [rest[0], HIT_Y, rest[2]], [-impulse, 0.0, 0.0]);
            for _ in 0..240 {
                z.step(DT);
            }
            (z.knocked(), z.bodies.bodies[d].pos)
        };
        let light = blow(ATTACKS[0].impulse);
        assert_eq!(
            light.0, 0,
            "one light blow rocks it, it stays up: {light:?}"
        );
        let finisher = blow(ATTACKS[2].impulse);
        assert_eq!(
            finisher.0, 1,
            "the chain's last blow alone tips it: {finisher:?}"
        );
        assert!(
            finisher.1[0] < DUMMIES[0][0],
            "away from the biped: {finisher:?}"
        );
    }

    #[test]
    fn lock_on_takes_the_nearest_standing_box_in_range() {
        let mut z = Zone::new(Scene::Shared);
        let [a, b] = add_dummies(&mut z);
        assert_eq!(nearest_target(&z, [-5.6, 0.0, -2.0], 9.0), Some(a));
        assert_eq!(nearest_target(&z, [-7.6, 0.0, -4.4], 9.0), Some(b));
        assert_eq!(
            nearest_target(&z, [25.0, 0.0, -25.0], 9.0),
            None,
            "nothing within range"
        );
        // A tipped box is no target.
        z.bodies.bodies[a] =
            z.bodies.bodies[a].rotated(quat_axis_angle([0.0, 0.0, 1.0], FRAC_PI_2));
        assert_eq!(nearest_target(&z, [-5.6, 0.0, -2.0], 9.0), Some(b));
    }
}
