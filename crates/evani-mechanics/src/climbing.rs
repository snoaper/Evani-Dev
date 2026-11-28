//! Climbing: grab ledges, pull up and climb a wall. The start of a climbing
//! or parkour game.
//!
//! * W A S D or the left stick move; Shift runs; Space jumps. E grabs what
//!   is ahead.
//! * A ledge within reach (the top of a box or a block, from knee height to
//!   as high as its hands go): E grabs it and the biped pulls itself up onto
//!   the top. That is how it gets onto a box too high to jump on.
//! * The climbing wall (a block marked climbable, too high to reach the top
//!   of): E takes hold of it. On it the stick moves up, down and sideways,
//!   and stamina runs down; at the top it pulls itself up. Space, or no
//!   stamina left, lets go, and it falls under gravity.
//! * On the ground stamina comes back.
//!
//! The walking is [`crate::foot`]; this file adds finding the face ahead,
//! the climb and the pull-up (both kinematic), stamina, the props of its own
//! and the script of the automatic run.

use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, LookPad, Stick, TouchLayout, Zone as TouchZone};
use evani_physics::bodies::{Body, V3};
use evani_physics::collide::trig::{atan2, cos, sin};

use crate::camera::{FOV_Y, LOOK_PAD_SENSITIVITY, LookActions, Orbit, OrbitTune, action, look_actions, orbit_tune};
use crate::foot::{FEET_R, Foot, FootActions, FootInput, FootTune, Walker, foot_actions, foot_tune};
use crate::placeholder::{biped, rotate};
use crate::telemetry::Player;
use crate::zone::Zone;
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where the biped starts: facing the big box, the wall behind it.
pub const START: V3 = [16.0, 0.0, -15.0];
/// A box with this tag can be climbed.
pub const CLIMBABLE: u32 = 900;
/// The props of its own, in a corner of the zone: the climbing wall (its
/// middle and half sizes), the big box (too high to jump on) and the tall
/// thin box on the wall's top. The tall box stands on the line a pull-up
/// over the wall's near face leads to ([`ONTO`] in from the edge), so a walk
/// along the top from there runs into it; on the wall's middle line it was
/// passed by 5 cm.
pub const WALL: (V3, V3) = ([16.0, 3.0, -8.0], [2.5, 3.0, 1.0]);
pub const BIG_BOX: (V3, V3) = ([16.0, 0.9, -12.3], [0.9, 0.9, 0.9]);
pub const TOP_BOX: (V3, V3) = ([14.6, 6.9, WALL.0[2] - WALL.1[2] + ONTO], [0.25, 0.9, 0.25]);
/// The big box's weight (kg) as the starter sets it (the parameter
/// `big_box_mass`): too heavy for the biped to shove. Its push (70 kg stopped
/// against the box, step after step) moved a 300 kg box half a metre in a
/// second and a half of walking and jumping at it; the ground's friction
/// holds this one.
pub const BIG_BOX_MASS: f32 = 1500.0;
/// The big box's and the tall box's own numbers in the zone.
const BIG_BOX_TAG: u32 = 901;
const TOP_BOX_TAG: u32 = 902;
/// How far above its feet its hands hold a ledge while it climbs (m).
pub const HANDS: f32 = 1.9;
/// How far from the edge it stands after a pull-up (m).
pub const ONTO: f32 = 0.45;
/// The camera looks at this height on the biped (m).
const LOOK_AT: f32 = 1.3;

/// A face ahead of the biped: the side of an upright box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    /// The box in the zone.
    pub index: usize,
    /// The height of its top (m).
    pub top: f32,
    /// The nearest point of its side, on the ground plan (x, z).
    pub point: [f32; 2],
    /// The way out of the face (x, z), a unit vector.
    pub normal: [f32; 2],
    /// Marked climbable.
    pub climbable: bool,
}

/// The nearest side of an upright box within `reach` of `pos` and ahead of
/// a biped facing `yaw`. Tipped boxes and slopes have no face to hold.
pub fn face_ahead(zone: &Zone, pos: V3, yaw: f32, reach: f32) -> Option<Face> {
    let ahead = [sin(yaw), cos(yaw)];
    let mut best: Option<(f32, Face)> = None;
    for (index, b) in zone.bodies.bodies.iter().enumerate() {
        if b.up()[1] < 0.99 {
            continue;
        }
        // The box's own axes along the ground, and the biped in them.
        let (ax, az) = (rotate(b.rot, [1.0, 0.0, 0.0]), rotate(b.rot, [0.0, 0.0, 1.0]));
        let d = [pos[0] - b.pos[0], pos[2] - b.pos[2]];
        let l = [d[0] * ax[0] + d[1] * ax[2], d[0] * az[0] + d[1] * az[2]];
        let q = [l[0].clamp(-b.half[0], b.half[0]), l[1].clamp(-b.half[2], b.half[2])];
        let out = [l[0] - q[0], l[1] - q[1]];
        let dist = (out[0] * out[0] + out[1] * out[1]).sqrt();
        if dist < 1e-4 || dist > reach || best.is_some_and(|(near, _)| near <= dist) {
            continue;
        }
        let n = [(ax[0] * out[0] + az[0] * out[1]) / dist, (ax[2] * out[0] + az[2] * out[1]) / dist];
        if -(ahead[0] * n[0] + ahead[1] * n[1]) < 0.5 {
            continue;
        }
        let point = [b.pos[0] + ax[0] * q[0] + az[0] * q[1], b.pos[2] + ax[2] * q[0] + az[2] * q[1]];
        best = Some((dist, Face { index, top: b.pos[1] + b.half[1], point, normal: n, climbable: b.tag == CLIMBABLE }));
    }
    best.map(|b| b.1)
}

/// What the biped is doing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    /// On foot (or falling).
    Walk,
    /// Holding the side of box `index`, whose face looks along `normal`.
    Climb { index: usize, normal: [f32; 2] },
    /// Pulling itself up from `from` onto `to`; `t` seconds in.
    Pull { from: V3, to: V3, t: f32 },
}

/// The climbing values, as numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Climb {
    /// How fast it moves on the wall (m/s).
    pub speed: f32,
    /// How far ahead it can grab (m), and the lowest and highest ledge it
    /// can pull up onto, above its feet (m).
    pub reach: f32,
    pub low: f32,
    pub high: f32,
    /// How long a pull-up takes (s).
    pub pull: f32,
    /// Stamina: the most, what a second on the wall costs and what a second
    /// on the ground gives back.
    pub stamina: f32,
    pub drain: f32,
    pub refill: f32,
}

impl Default for Climb {
    fn default() -> Self {
        Self { speed: 1.6, reach: 0.8, low: 0.5, high: 2.3, pull: 0.6, stamina: 100.0, drain: 8.0, refill: 25.0 }
    }
}

/// The climbing values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct Tune {
    speed: F32Param,
    reach: F32Param,
    low: F32Param,
    high: F32Param,
    pull: F32Param,
    stamina: F32Param,
    drain: F32Param,
    refill: F32Param,
}

impl Tune {
    fn values(&self, r: &ParamRegistry) -> Climb {
        Climb { speed: r.f32(self.speed), reach: r.f32(self.reach), low: r.f32(self.low), high: r.f32(self.high), pull: r.f32(self.pull), stamina: r.f32(self.stamina), drain: r.f32(self.drain), refill: r.f32(self.refill) }
    }
}

/// What the player (or the script) asks this step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Controls {
    /// The stick: x right, y down (up the wall is -1).
    pub x: f32,
    pub y: f32,
    /// The run button is down.
    pub run: bool,
    /// The jump button went down, and is down.
    pub jump: bool,
    pub held: bool,
    /// The grab button went down.
    pub grab: bool,
}

/// The climber.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Climber {
    pub walker: Walker,
    pub mode: Mode,
    pub stamina: f32,
    /// Pull-ups finished, and holds taken on a climbing wall.
    pub pulls: u32,
    pub holds: u32,
}

impl Climber {
    pub fn at(pos: V3, yaw: f32) -> Self {
        Self { walker: Walker::at(pos, yaw), mode: Mode::Walk, stamina: Climb::default().stamina, pulls: 0, holds: 0 }
    }

    fn pull_onto(&mut self, f: &Face) {
        let to = [f.point[0] - f.normal[0] * ONTO, f.top, f.point[1] - f.normal[1] * ONTO];
        self.walker.yaw = atan2(-f.normal[0], -f.normal[1]);
        self.walker.vel = [0.0; 3];
        self.mode = Mode::Pull { from: self.walker.pos, to, t: 0.0 };
    }

    /// One fixed step: `dir` is the stick as a direction on the ground (for
    /// walking), `c` the raw controls.
    pub fn step(&mut self, zone: &mut Zone, c: &Controls, dir: [f32; 2], foot: &Foot, t: &Climb, dt: f32) {
        match self.mode {
            Mode::Walk => {
                self.walker.step(zone, &FootInput { dir, run: c.run, jump: c.jump, held: c.held, air_jumps: 0 }, foot, dt);
                if self.walker.grounded {
                    self.stamina = (self.stamina + t.refill * dt).min(t.stamina);
                }
                if c.grab
                    && let Some(f) = face_ahead(zone, self.walker.pos, self.walker.yaw, t.reach)
                {
                    let rise = f.top - self.walker.pos[1];
                    if rise >= t.low && rise <= t.high {
                        self.pull_onto(&f);
                    } else if f.climbable && rise > t.high && self.stamina > 0.0 {
                        // Onto the wall: held a foot's width off its face.
                        let gap = FEET_R + 0.05;
                        self.walker.pos = [f.point[0] + f.normal[0] * gap, self.walker.pos[1], f.point[1] + f.normal[1] * gap];
                        self.walker.yaw = atan2(-f.normal[0], -f.normal[1]);
                        self.walker.vel = [0.0; 3];
                        self.walker.grounded = false;
                        self.walker.on_box = None;
                        self.mode = Mode::Climb { index: f.index, normal: f.normal };
                        self.holds += 1;
                    }
                }
            }
            Mode::Climb { index, normal } => {
                let Some(b) = zone.bodies.bodies.get(index).copied().filter(|b| b.up()[1] >= 0.99) else {
                    self.mode = Mode::Walk;
                    return;
                };
                self.stamina = (self.stamina - t.drain * dt).max(0.0);
                if c.jump || self.stamina <= 0.0 {
                    // Let go, with a push off the wall: it falls.
                    self.walker.vel = [normal[0] * 2.0, 0.0, normal[1] * 2.0];
                    self.mode = Mode::Walk;
                    return;
                }
                // Along the wall (the stick's right is the climber's right,
                // facing it) and up and down it.
                let right = [normal[1], -normal[0]];
                let (x, y) = (c.x.clamp(-1.0, 1.0), c.y.clamp(-1.0, 1.0));
                let p = &mut self.walker.pos;
                p[0] += right[0] * x * t.speed * dt;
                p[2] += right[1] * x * t.speed * dt;
                p[1] -= y * t.speed * dt;
                self.walker.stride += (x.abs() + y.abs()).min(1.0) * t.speed * dt;
                // Not past the face's ends.
                let across = b.half[0].max(b.half[2]) - 0.3;
                let along = (p[0] - b.pos[0]) * right[0] + (p[2] - b.pos[2]) * right[1];
                let back = along.clamp(-across, across) - along;
                p[0] += right[0] * back;
                p[2] += right[1] * back;
                let (bottom, top) = (b.pos[1] - b.half[1], b.pos[1] + b.half[1]);
                if p[1] <= bottom {
                    p[1] = bottom;
                    // Climbed down to the foot of the wall: it stands again.
                    // A hold taken from the ground starts here too, and is
                    // kept until it moves down (or lets go).
                    if y > 0.0 {
                        self.walker.grounded = true;
                        self.mode = Mode::Walk;
                    }
                } else if top - p[1] <= HANDS {
                    // Its hands are on the top edge: up and over.
                    let point = [p[0] - normal[0] * (FEET_R + 0.05), p[2] - normal[1] * (FEET_R + 0.05)];
                    self.pull_onto(&Face { index, top, point, normal, climbable: true });
                }
            }
            Mode::Pull { from, to, t: so_far } => {
                let now = so_far + dt;
                let k = (now / t.pull.max(0.05)).min(1.0);
                // Up to the ledge's height first, then in over it.
                let (up, over) = ((k / 0.6).min(1.0), ((k - 0.6) / 0.4).clamp(0.0, 1.0));
                self.walker.pos = [from[0] + (to[0] - from[0]) * over, from[1] + (to[1] - from[1]) * up, from[2] + (to[2] - from[2]) * over];
                self.walker.grounded = false;
                self.walker.on_box = None;
                self.walker.stride += t.speed * dt;
                if k >= 1.0 {
                    let yaw = self.walker.yaw;
                    let stride = self.walker.stride;
                    self.walker = Walker::at(to, yaw);
                    self.walker.stride = stride;
                    self.mode = Mode::Walk;
                    self.pulls += 1;
                } else {
                    self.mode = Mode::Pull { from, to, t: now };
                }
            }
        }
    }
}

/// The starter's state.
pub struct Climbing {
    actions: FootActions,
    hold: ActionId,
    look: LookActions,
    foot: FootTune,
    tune: Tune,
    orbit: OrbitTune,
    /// The big box's weight: the parameter, and the weight the box in the
    /// zone has now.
    box_mass: F32Param,
    built_mass: f32,
    pub climber: Climber,
    pub cam: Orbit,
    fov: f32,
    highest: f32,
    least_stamina: f32,
}

/// The touch layout: a move stick on the left, a look pad on the right,
/// Jump, Grab and Run buttons and the pause button, all on the actions the keys
/// drive.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::two_axis("move", "move_x", "move_y").dynamic(TouchZone::LEFT_HALF).at(Anchor::BottomLeft, 8.0, 16.0).label("Move"))
        .look_pad(LookPad::new("look", "aim_x", "aim_y").zone(TouchZone::RIGHT_HALF).sensitivity(LOOK_PAD_SENSITIVITY))
        .button(Button::hold("jump", "jump", "Jump").at(Anchor::BottomRight, 4.0, 6.0))
        .button(Button::tap("hold", "hold", "Grab").primary().at(Anchor::BottomRight, 4.0, 26.0))
        .button(Button::hold("run", "run", "Run").at(Anchor::BottomRight, 22.0, 6.0))
        .pause("pause")
}

/// Register the starter under `prefix` (parameters `<prefix>.climbing.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Climbing, PluginError> {
    let actions = foot_actions(kit, "Run while held.")?;
    let hold = action(kit, ActionDef::button("hold", &["key:KeyE", "pad:button:2"]), "Grab the ledge or the climbing wall ahead.")?;
    let look = look_actions(kit)?;
    kit.touch_controls(touch_layout())?;
    let d = Climb::default();
    let p = format!("{prefix}.climbing");
    let q = |n: &str| format!("{p}.{n}");
    let tune = Tune {
        speed: kit.param_f32(ParamDef::f32(&q("climb_speed"), d.speed).range(0.2, 6.0).unit("m/s").describe("How fast it moves on the wall"))?,
        reach: kit.param_f32(ParamDef::f32(&q("grab_reach"), d.reach).range(0.3, 2.0).unit("m").describe("How far ahead it can grab"))?,
        low: kit.param_f32(ParamDef::f32(&q("ledge_low"), d.low).range(0.0, 2.0).unit("m").describe("The lowest ledge it pulls up onto, above its feet"))?,
        high: kit.param_f32(ParamDef::f32(&q("ledge_high"), d.high).range(1.0, 4.0).unit("m").describe("The highest ledge it can reach, above its feet"))?,
        pull: kit.param_f32(ParamDef::f32(&q("pull_time"), d.pull).range(0.1, 3.0).unit("s").describe("How long a pull-up takes"))?,
        stamina: kit.param_f32(ParamDef::f32(&q("stamina_max"), d.stamina).range(10.0, 500.0).describe("The most stamina"))?,
        drain: kit.param_f32(ParamDef::f32(&q("stamina_drain"), d.drain).range(0.0, 100.0).unit("1/s").describe("What a second on the wall costs"))?,
        refill: kit.param_f32(ParamDef::f32(&q("stamina_refill"), d.refill).range(0.0, 200.0).unit("1/s").describe("What a second on the ground gives back"))?,
    };
    let box_mass = kit.param_f32(ParamDef::f32(&q("big_box_mass"), BIG_BOX_MASS).range(50.0, 5000.0).unit("kg").describe("The big box's weight: heavy enough that walking and jumping at it does not shove it (a 300 kg one was pushed half a metre)"))?;
    Ok(Climbing { actions, hold, look, foot: foot_tune(kit, &p, Foot::default())?, tune, orbit: orbit_tune(kit, &p)?, box_mass, built_mass: BIG_BOX_MASS, climber: Climber::at(START, 0.0), cam: start_cam(), fov: FOV_Y, highest: 0.0, least_stamina: d.stamina })
}

fn focus(feet: V3) -> V3 {
    [feet[0], feet[1] + LOOK_AT, feet[2]]
}

fn start_cam() -> Orbit {
    Orbit::behind(focus(START), 0.0)
}

const REST: Controls = Controls { x: 0.0, y: 0.0, run: false, jump: false, held: false, grab: false };
const AHEAD: Controls = Controls { y: -1.0, ..REST };
const GRAB: Controls = Controls { grab: true, ..AHEAD };

/// The automatic run: walk up to the big box and pull up onto it, stand
/// there; walk off its far side to the wall and take hold; climb, part of
/// the way up and to the left at once; over the top; then along the top into
/// the tall box, which it shoves over the end of the wall; it stops on the
/// top and waits for the box to land.
const SCRIPT: &[(u32, Controls)] = &[
    (20, REST),
    (30, AHEAD),
    (1, GRAB),
    (45, REST),
    (30, REST),
    (80, AHEAD),
    (1, GRAB),
    (100, AHEAD),
    (40, Controls { x: -1.0, ..AHEAD }),
    (40, AHEAD),
    (50, REST),
    (46, Controls { x: 1.0, ..REST }),
    (90, REST),
];

impl Mechanic for Climbing {
    fn id(&self) -> &'static str {
        "climbing"
    }

    fn reset(&mut self, zone: &mut Zone) {
        self.climber = Climber::at(START, 0.0);
        self.cam = start_cam();
        self.highest = 0.0;
        self.least_stamina = self.climber.stamina;
        zone.add(Body::fixed(WALL.0, WALL.1).tagged(CLIMBABLE));
        zone.add(Body::dynamic(BIG_BOX.0, BIG_BOX.1, self.built_mass).tagged(BIG_BOX_TAG));
        zone.add(Body::dynamic(TOP_BOX.0, TOP_BOX.1, 12.0).tagged(TOP_BOX_TAG));
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let (foot, t, mass) = {
            let r = s.world.res::<ParamRegistry>();
            (self.foot.values(&r), self.tune.values(&r), r.f32(self.box_mass))
        };
        if (mass - self.built_mass).abs() > 1e-3 {
            // The big box's weight was changed: the same box, where it is and
            // moving as it was, at its new weight (a reset builds it so too).
            self.built_mass = mass;
            if let Some(b) = s.zone.bodies.bodies.iter_mut().find(|b| b.tag == BIG_BOX_TAG) {
                let mut heavy = Body::dynamic(b.pos, b.half, mass).rotated(b.rot).tagged(BIG_BOX_TAG);
                heavy.vel = b.vel;
                heavy.ang = b.ang;
                *b = heavy;
            }
        }
        let c = match s.auto {
            Some(step) => script_at(SCRIPT, step).unwrap_or_default(),
            None => {
                let i = s.world.res::<Input>();
                let a = self.actions;
                Controls { x: i.value(a.move_x).clamp(-1.0, 1.0), y: i.value(a.move_y).clamp(-1.0, 1.0), run: i.down(a.run), jump: i.just_pressed(a.jump), held: i.down(a.jump), grab: i.just_pressed(self.hold) }
            }
        };
        // On foot the stick is read from the camera (the script's from the start camera, which stands still).
        self.climber.step(s.zone, &c, self.cam.steer(c.x, c.y), &foot, &t, s.dt);
        self.highest = self.highest.max(self.climber.walker.pos[1]);
        self.least_stamina = self.least_stamina.min(self.climber.stamina);
        let look = if s.auto.is_some() { None } else { Some(&self.look) };
        self.fov = self.orbit.drive(s.world, &mut self.cam, look, focus(self.climber.walker.pos), s.dt);
    }

    fn player(&self) -> Player {
        Player { pos: self.climber.walker.pos, on_box: self.climber.walker.on_box }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn draw(&self, d: &mut Draw<'_>) {
        d.rw.camera = self.cam.pose(self.fov);
        let w = &self.climber.walker;
        // On the wall and in a pull-up its arms are up, as in the air.
        biped(d.rw, &d.paint, w.pos, w.yaw, w.stride, if self.climber.mode == Mode::Walk { w.speed() } else { 3.0 }, !w.grounded);
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        let c = &self.climber;
        vec![("pulls", c.pulls as f32), ("holds", c.holds as f32), ("stamina", c.stamina), ("least_stamina", self.least_stamina), ("highest", self.highest), ("height", c.walker.pos[1])]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::Scene;

    const DT: f32 = 1.0 / 60.0;

    fn zone() -> Zone {
        let mut z = Zone::new(Scene::Shared);
        z.add(Body::fixed(WALL.0, WALL.1).tagged(CLIMBABLE));
        z.add(Body::dynamic(BIG_BOX.0, BIG_BOX.1, BIG_BOX_MASS).tagged(BIG_BOX_TAG));
        z
    }

    fn run(c: &mut Climber, z: &mut Zone, k: Controls, steps: u32) {
        let (foot, t) = (Foot::default(), Climb::default());
        for n in 0..steps {
            // A grab and a jump are one press.
            let k = if n > 0 { Controls { grab: false, jump: false, ..k } } else { k };
            c.step(z, &k, [-k.x, -k.y], &foot, &t, DT);
            z.step(DT);
        }
    }

    #[test]
    fn it_finds_the_face_ahead_and_not_the_one_behind_or_a_slope() {
        let z = zone();
        // In front of the wall's south face (z -9), facing it.
        let f = face_ahead(&z, [16.0, 0.0, -9.4], 0.0, 0.8).unwrap();
        assert!(f.climbable && f.top == 6.0 && (f.point[1] + 9.0).abs() < 1e-5 && f.normal[1] < -0.99, "{f:?}");
        // With its back to it: nothing. Too far: nothing.
        assert_eq!(face_ahead(&z, [16.0, 0.0, -9.4], core::f32::consts::PI, 0.8), None);
        assert_eq!(face_ahead(&z, [16.0, 0.0, -11.0], 0.0, 0.8), None);
        // The ramp is a slope, not a face to hold (its foot is at x -10, z 6).
        assert_eq!(face_ahead(&z, [-10.0, 0.0, 5.6], 0.0, 0.8), None);
    }

    #[test]
    fn it_pulls_up_onto_a_box_too_high_to_jump_on() {
        let mut z = zone();
        let mut c = Climber::at([16.0, 0.0, -14.5], 0.0);
        // Walking and jumping at it gets nowhere.
        run(&mut c, &mut z, AHEAD, 40);
        run(&mut c, &mut z, Controls { jump: true, held: true, ..AHEAD }, 60);
        assert!(c.walker.pos[1] < 0.05 && c.walker.pos[2] < -13.2, "still at its foot: {c:?}");
        // A grab: up and onto the top, standing on the box.
        run(&mut c, &mut z, GRAB, 50);
        assert!(c.mode == Mode::Walk && c.pulls == 1 && (c.walker.pos[1] - 1.8).abs() < 0.02 && c.walker.on_box.is_some(), "{c:?}");
    }

    #[test]
    fn it_climbs_the_wall_every_way_spends_stamina_and_lets_go() {
        let mut z = zone();
        let mut c = Climber::at([16.0, 0.0, -9.4], 0.0);
        run(&mut c, &mut z, GRAB, 1);
        assert!(matches!(c.mode, Mode::Climb { .. }) && c.holds == 1, "{c:?}");
        // Up, then sideways (the stick's right is -x facing +z), then down a little.
        run(&mut c, &mut z, AHEAD, 60);
        let up = c.walker.pos;
        assert!((up[1] - 1.6).abs() < 0.05 && up[0] == 16.0, "{c:?}");
        run(&mut c, &mut z, Controls { x: 1.0, ..REST }, 30);
        assert!((c.walker.pos[0] - 15.2).abs() < 0.05 && c.walker.pos[1] == up[1], "{c:?}");
        run(&mut c, &mut z, Controls { y: 1.0, ..REST }, 15);
        assert!((c.walker.pos[1] - 1.2).abs() < 0.05 && c.stamina < 100.0 - 8.0 * 1.7, "{c:?}");
        // Space lets go: it falls to the ground, and stamina comes back there.
        run(&mut c, &mut z, Controls { jump: true, ..REST }, 60);
        assert!(c.mode == Mode::Walk && c.walker.grounded && c.walker.pos[1] < 0.01 && c.walker.pos[2] < -9.4, "{c:?}");
        run(&mut c, &mut z, REST, 120);
        assert_eq!(c.stamina, 100.0);
        // A hold taken from the ground with the stick at rest is kept: it hangs
        // on at the wall's foot (it used to let go on the next step).
        run(&mut c, &mut z, AHEAD, 30);
        run(&mut c, &mut z, GRAB, 1);
        c.stamina = 0.5;
        run(&mut c, &mut z, REST, 3);
        assert!(matches!(c.mode, Mode::Climb { .. }) && c.holds == 2 && c.walker.pos[1] == 0.0 && c.stamina > 0.0 && c.stamina < 0.2, "still holding, at rest at the foot: {c:?}");
        // With no stamina left it lets go by itself: 0.5 lasts four steps at 8 a second.
        run(&mut c, &mut z, REST, 1);
        assert!(c.mode == Mode::Walk && c.stamina == 0.0, "{c:?}");
        // Ten steps after the grab, where this was first looked at: it let go
        // at the wall's foot, so the six steps since were on the ground, which
        // has begun to give stamina back (25 a second).
        run(&mut c, &mut z, REST, 6);
        assert!(c.mode == Mode::Walk && c.walker.grounded && (c.stamina - 2.5).abs() < 0.01, "{c:?}");
        // Climbing down to the foot of the wall it stands again.
        run(&mut c, &mut z, REST, 120);
        run(&mut c, &mut z, AHEAD, 30);
        run(&mut c, &mut z, GRAB, 1);
        run(&mut c, &mut z, AHEAD, 15);
        assert!(matches!(c.mode, Mode::Climb { .. }) && (c.walker.pos[1] - 0.4).abs() < 0.01, "{c:?}");
        run(&mut c, &mut z, Controls { y: 1.0, ..REST }, 20);
        assert!(c.mode == Mode::Walk && c.walker.grounded && c.walker.pos[1] == 0.0 && c.holds == 3, "down at the foot it stands: {c:?}");
        // Held to the top, it goes up and over, and the stick is let go there
        // (held on for 220 steps it walked on across the top, 2 m deep, and
        // off its far side): 4.1 m of wall at 1.6 m/s, then a 0.6 s pull-up.
        let mut c = Climber::at([16.0, 0.0, -9.4], 0.0);
        run(&mut c, &mut z, GRAB, 1);
        let mut steps = 0;
        while c.pulls == 0 && steps < 220 {
            run(&mut c, &mut z, AHEAD, 1);
            steps += 1;
        }
        run(&mut c, &mut z, REST, 10);
        assert!((185..=195).contains(&steps), "up and over in {steps} steps");
        assert!(c.mode == Mode::Walk && c.pulls == 1 && c.walker.grounded && (c.walker.pos[1] - 6.0).abs() < 0.02 && c.walker.pos[2] > -9.0, "on the top: {c:?}");
    }
}
