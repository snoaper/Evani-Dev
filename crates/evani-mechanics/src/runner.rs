//! Lane runner: the biped runs forward by itself; change lane, jump and
//! slide. The start of an endless runner.
//!
//! * A D (or the arrow keys, or the Left and Right buttons) change lane with
//!   a short glide; Space or W jumps; S slides under a bar.
//! * The pace rises slowly up to a top speed. Running into boxes knocks
//!   them over and costs pace, which it then wins back: a knock shoves what
//!   it ran into away at the top, so a tall box tips and a stack comes
//!   apart, and leaves the runner a share of its speed.
//! * A jump clears a low box; a slide passes under a bar that stops a
//!   standing biped (a lane change goes round it too).
//! * Nothing ends the run: past the far end of the track it starts again
//!   from the near end, at the pace it had, with every box back in place.
//!
//! The running, jumping and pushing is [`crate::foot`], with the speed set
//! each step; this file adds the lanes, the pace, the slide, the camera and
//! the script of the automatic run.

use evani_core::camera::CameraPose;
use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, TouchLayout};
use evani_physics::bodies::V3;

use crate::camera::{FOV_Y, MIN_EYE, action, ease};
use crate::foot::{CHEST_R, CHEST_Y, DUCK_Y, Foot, FootInput, Walker};
use crate::placeholder::{biped, biped_sliding, rotate};
use crate::scenes::track::{BAR, BAR_TOP, END_Z, LANES, START_Z};
use crate::telemetry::Player;
use crate::zone::{Scene, Zone};
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where a run starts: the middle lane, at the near end of the track.
pub const START: V3 = [LANES[1], 0.0, START_Z];
/// The slowest a knock leaves the pace (m/s).
pub const SLOWEST: f32 = 2.0;
/// A fall of its forward speed by this much in one step is a knock (m/s).
const KNOCK: f32 = 0.5;
/// A knock is one stumble: for this long after it, what it goes on running
/// into is not another (s).
const STAGGER: f32 = 0.4;
/// A free box whose ground plan comes this near the runner's middle is one it
/// ran into (m): its spheres' radius and a little.
const REACH: f32 = 0.5;
// A bar's underside is over a sliding biped's chest and under a standing
// one's; its top is over a standing biped's head, so the chest meets the
// bar's face and is stopped, not lifted over it.
const _: () = assert!(BAR > DUCK_Y + CHEST_R && BAR < CHEST_Y + CHEST_R && BAR_TOP >= CHEST_Y + CHEST_R);

/// The runner's actions.
#[derive(Debug, Clone, Copy)]
pub struct Actions {
    pub left: ActionId,
    pub right: ActionId,
    pub jump: ActionId,
    pub slide: ActionId,
}

/// The runner's values, as numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Run {
    /// The pace a run starts at and the most it rises to (m/s), and how
    /// fast it rises (m/s2).
    pub start: f32,
    pub top: f32,
    pub rise: f32,
    /// How fast the pace comes back after a knock (m/s2), and the share of
    /// the speed a knock left it that the pace falls to (0 to 1). At 1 it
    /// kept pace with what it had hit and shoved it along upright; lower,
    /// the box runs on ahead of it and goes over.
    pub recover: f32,
    pub knock_keep: f32,
    /// The shove a knock gives each box it ran into, at the box's top: this
    /// share of the runner's weight times its speed (0: none; its feet and
    /// chest alone push a box low and in the middle, which shoved a tall box
    /// and a stack along upright).
    pub knock_shove: f32,
    /// How fast it glides sideways to the next lane (m/s).
    pub lane_speed: f32,
    /// How fast it reaches the speed asked of it (m/s2).
    pub accel: f32,
    /// Take-off speed of a jump (m/s) and the pull back down (m/s2).
    pub jump: f32,
    pub gravity: f32,
    /// How long a slide lasts (s).
    pub slide: f32,
    /// Its weight against the boxes it runs into (kg).
    pub mass: f32,
}

impl Default for Run {
    fn default() -> Self {
        Self { start: 7.0, top: 12.0, rise: 0.15, recover: 3.0, knock_keep: 0.5, knock_shove: 0.1, lane_speed: 8.0, accel: 40.0, jump: 6.5, gravity: 18.0, slide: 0.7, mass: 70.0 }
    }
}

/// The runner's values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct Tune {
    start: F32Param,
    top: F32Param,
    rise: F32Param,
    recover: F32Param,
    knock_keep: F32Param,
    knock_shove: F32Param,
    lane_speed: F32Param,
    accel: F32Param,
    jump: F32Param,
    gravity: F32Param,
    slide: F32Param,
    mass: F32Param,
    cam_distance: F32Param,
    cam_height: F32Param,
    cam_lag: F32Param,
    fov: F32Param,
}

impl Tune {
    fn values(&self, r: &ParamRegistry) -> Run {
        Run {
            start: r.f32(self.start),
            top: r.f32(self.top),
            rise: r.f32(self.rise),
            recover: r.f32(self.recover),
            knock_keep: r.f32(self.knock_keep),
            knock_shove: r.f32(self.knock_shove),
            lane_speed: r.f32(self.lane_speed),
            accel: r.f32(self.accel),
            jump: r.f32(self.jump),
            gravity: r.f32(self.gravity),
            slide: r.f32(self.slide),
            mass: r.f32(self.mass),
        }
    }
}

/// What the player (or the script) asks this step: each is a press.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Controls {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub slide: bool,
}

/// The runner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Runner {
    pub walker: Walker,
    /// The lane it runs in or glides to: 0 is its left, 2 its right.
    pub lane: usize,
    /// The pace it runs at now (m/s), and the pace it has built up to,
    /// which a knock does not take away.
    pub pace: f32,
    pub cruise: f32,
    /// Seconds of slide left (0: not sliding).
    pub slide: f32,
    /// Runs of the track finished, jumps and slides made, knocks taken.
    pub laps: u32,
    pub jumps: u32,
    pub slides: u32,
    pub knocks: u32,
    /// Seconds of its last knock's stumble left.
    stagger: f32,
    started: bool,
}

/// A knock's shove: every free box the runner at `at` has run into (its
/// ground plan within [`REACH`] of the runner's middle, and not behind it;
/// the whole of a stack) is pushed away from the runner with `impulse`
/// (kg m/s), at the box's top.
fn shove(zone: &mut Zone, at: V3, impulse: f32) {
    for i in 0..zone.bodies.bodies.len() {
        let b = zone.bodies.bodies[i];
        if b.is_fixed() {
            continue;
        }
        // How far the box reaches along x, y and z, whichever way it lies.
        let axes = [rotate(b.rot, [1.0, 0.0, 0.0]), rotate(b.rot, [0.0, 1.0, 0.0]), rotate(b.rot, [0.0, 0.0, 1.0])];
        let reach = |k: usize| axes.iter().zip(b.half).map(|(a, h)| (a[k] * h).abs()).sum::<f32>();
        let to = [b.pos[0] - at[0], b.pos[2] - at[2]];
        let gap = [(to[0].abs() - reach(0)).max(0.0), (to[1].abs() - reach(2)).max(0.0)];
        if to[1] < 0.0 || gap[0] * gap[0] + gap[1] * gap[1] > REACH * REACH {
            continue;
        }
        let far = (to[0] * to[0] + to[1] * to[1]).sqrt();
        let away = if far > 1e-3 { [to[0] / far, to[1] / far] } else { [0.0, 1.0] };
        zone.bodies.apply_impulse(i, [b.pos[0], b.pos[1] + reach(1) * 0.8, b.pos[2]], [away[0] * impulse, 0.0, away[1] * impulse]);
    }
}

impl Runner {
    /// At the start, in the middle lane; its first step sets the starting pace.
    pub fn at_start() -> Self {
        Self { walker: Walker::at(START, 0.0), lane: 1, pace: 0.0, cruise: 0.0, slide: 0.0, laps: 0, jumps: 0, slides: 0, knocks: 0, stagger: 0.0, started: false }
    }

    /// One fixed step. True when it passed the end of the track and was put
    /// back at the start (every box is back in place too).
    pub fn step(&mut self, zone: &mut Zone, c: &Controls, t: &Run, dt: f32) -> bool {
        if !self.started {
            self.started = true;
            self.pace = t.start;
            self.cruise = t.start;
        }
        if c.left && self.lane > 0 {
            self.lane -= 1;
        }
        if c.right && self.lane + 1 < LANES.len() {
            self.lane += 1;
        }
        // A slide starts on the ground and lasts its time; no jump out of it.
        if c.slide && self.walker.grounded && self.slide <= 0.0 {
            self.slide = t.slide;
            self.slides += 1;
        }
        let sliding = self.slide > 0.0;
        self.slide = (self.slide - dt).max(0.0);
        self.walker.duck = sliding;
        // The pace: what it has built up rises slowly; after a knock the
        // pace comes back to it quickly.
        self.cruise = (self.cruise + t.rise * dt).clamp(t.start.min(t.top), t.top.max(t.start));
        self.pace = (self.pace + t.recover * dt).min(self.cruise);
        // Forward at the pace, sideways towards its lane's middle line.
        let side = ((LANES[self.lane] - self.walker.pos[0]) * 10.0).clamp(-t.lane_speed, t.lane_speed);
        let speed = (self.pace * self.pace + side * side).sqrt().max(1e-3);
        let foot = Foot { walk: speed, run: speed, accel: t.accel, air: 1.0, jump: t.jump, gravity: t.gravity, mass: t.mass, ..Foot::default() };
        let before = self.walker.vel[2];
        let was = self.walker.jumps;
        self.walker.step(zone, &FootInput { dir: [side / speed, self.pace / speed], run: false, jump: c.jump && !sliding, held: true, air_jumps: 0 }, &foot, dt);
        if self.walker.jumps > was {
            self.jumps += 1;
        }
        // A knock: it lost forward speed in a step that pushed it forward
        // (one stumble: not again until this one is over). What it ran into
        // is shoved away at the top, and the pace falls to a share of the
        // speed it kept.
        let kept = self.walker.vel[2];
        self.stagger = (self.stagger - dt).max(0.0);
        if kept < before - KNOCK && self.stagger <= 0.0 {
            self.pace = (kept * t.knock_keep.clamp(0.0, 1.0)).clamp(SLOWEST.min(self.cruise), self.cruise);
            self.knocks += 1;
            self.stagger = STAGGER;
            shove(zone, self.walker.pos, t.mass * before * t.knock_shove.max(0.0));
        }
        if self.walker.pos[2] <= END_Z {
            return false;
        }
        // Past the end: the track starts again, at the pace it had.
        zone.reset();
        let vel = [0.0, 0.0, self.walker.vel[2]];
        self.walker = Walker::at([LANES[self.lane], 0.0, START_Z], 0.0);
        self.walker.vel = vel;
        self.slide = 0.0;
        self.laps += 1;
        true
    }
}

/// The starter's state.
pub struct LaneRunner {
    actions: Actions,
    tune: Tune,
    pub runner: Runner,
    focus: V3,
    view: [f32; 3],
    top_speed: f32,
}

/// The touch layout: Left and Right on the left, Jump and Slide on the
/// right, the pause button; all on the actions the keys drive.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .button(Button::tap("left", "lane_left", "<").primary().at(Anchor::BottomLeft, 4.0, 6.0))
        .button(Button::tap("right", "lane_right", ">").primary().at(Anchor::BottomLeft, 26.0, 6.0))
        .button(Button::tap("jump", "jump", "Jump").primary().at(Anchor::BottomRight, 4.0, 6.0))
        .button(Button::tap("slide", "slide", "Slide").at(Anchor::BottomRight, 4.0, 28.0))
        .pause("pause")
}

/// Register the starter under `prefix` (parameters `<prefix>.runner.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<LaneRunner, PluginError> {
    let actions = Actions {
        left: action(kit, ActionDef::button("lane_left", &["key:KeyA", "key:ArrowLeft", "pad:button:14"]), "Change to the lane on the left.")?,
        right: action(kit, ActionDef::button("lane_right", &["key:KeyD", "key:ArrowRight", "pad:button:15"]), "Change to the lane on the right.")?,
        jump: action(kit, ActionDef::button("jump", &["key:Space", "key:KeyW", "key:ArrowUp", "pad:button:0"]), "Jump.")?,
        slide: action(kit, ActionDef::button("slide", &["key:KeyS", "key:ArrowDown", "pad:button:1"]), "Slide under a bar.")?,
    };
    kit.touch_controls(touch_layout())?;
    let d = Run::default();
    let p = |n: &str| format!("{prefix}.runner.{n}");
    let tune = Tune {
        start: kit.param_f32(ParamDef::f32(&p("start_speed"), d.start).range(1.0, 20.0).unit("m/s").describe("The pace a run starts at"))?,
        top: kit.param_f32(ParamDef::f32(&p("top_speed"), d.top).range(1.0, 30.0).unit("m/s").describe("The most the pace rises to"))?,
        rise: kit.param_f32(ParamDef::f32(&p("speed_rise"), d.rise).range(0.0, 2.0).unit("m/s2").describe("How fast the pace rises as the run goes on"))?,
        recover: kit.param_f32(ParamDef::f32(&p("recover"), d.recover).range(0.1, 20.0).unit("m/s2").describe("How fast the pace comes back after running into something"))?,
        knock_shove: kit.param_f32(ParamDef::f32(&p("knock_shove"), d.knock_shove).range(0.0, 1.0).describe("The shove a knock gives each box it ran into, at the top of the box, as a share of the weight of the runner times its speed (0: none, and a tall box or a stack is pushed along upright)"))?,
        knock_keep: kit.param_f32(ParamDef::f32(&p("knock_keep"), d.knock_keep).range(0.0, 1.0).describe("The share of the speed a knock left it that the pace falls to (1: it keeps pace with what it hit and shoves it along; lower: the box runs on ahead and goes over)"))?,
        lane_speed: kit.param_f32(ParamDef::f32(&p("lane_speed"), d.lane_speed).range(1.0, 30.0).unit("m/s").describe("How fast it glides sideways to the next lane"))?,
        accel: kit.param_f32(ParamDef::f32(&p("accel"), d.accel).range(2.0, 120.0).unit("m/s2").describe("How fast it reaches the speed asked of it"))?,
        jump: kit.param_f32(ParamDef::f32(&p("jump_speed"), d.jump).range(0.0, 15.0).unit("m/s").describe("Take-off speed of a jump"))?,
        gravity: kit.param_f32(ParamDef::f32(&p("gravity"), d.gravity).range(1.0, 60.0).unit("m/s2").describe("The pull back down"))?,
        slide: kit.param_f32(ParamDef::f32(&p("slide_time"), d.slide).range(0.1, 3.0).unit("s").describe("How long a slide lasts"))?,
        mass: kit.param_f32(ParamDef::f32(&p("mass"), d.mass).range(5.0, 300.0).unit("kg").describe("Its weight against the boxes it runs into"))?,
        cam_distance: kit.param_f32(ParamDef::f32(&p("cam_distance"), 7.0).range(2.0, 30.0).unit("m").describe("How far behind the camera follows"))?,
        cam_height: kit.param_f32(ParamDef::f32(&p("cam_height"), 3.4).range(0.5, 15.0).unit("m").describe("How high above the biped the camera follows"))?,
        cam_lag: kit.param_f32(ParamDef::f32(&p("cam_lag"), 10.0).range(1.0, 60.0).unit("1/s").describe("How fast the camera catches up with the biped (higher: tighter)"))?,
        fov: kit.param_f32(ParamDef::f32(&p("fov_y"), FOV_Y).range(20.0, 100.0).unit("deg").describe("The vertical field of view"))?,
    };
    Ok(LaneRunner { actions, tune, runner: Runner::at_start(), focus: START, view: [7.0, 3.4, FOV_Y], top_speed: 0.0 })
}

const RUN: Controls = Controls { left: false, right: false, jump: false, slide: false };
const LEFT: Controls = Controls { left: true, ..RUN };
const RIGHT: Controls = Controls { right: true, ..RUN };
const JUMP: Controls = Controls { jump: true, ..RUN };
const SLIDE: Controls = Controls { slide: true, ..RUN };

/// The automatic run: a jump over the low box, into the stack in the
/// middle lane (it goes over, and the pace falls), a change to the left
/// lane and a slide under the bar there, two changes across to the right
/// lane and into the tall box in it (it tips).
const SCRIPT: &[(u32, Controls)] = &[
    (103, RUN),
    (1, JUMP),
    (144, RUN),
    (1, LEFT),
    (109, RUN),
    (1, SLIDE),
    (46, RUN),
    (1, RIGHT),
    (24, RUN),
    (1, RIGHT),
    (69, RUN),
    (1, LEFT),
    (100, RUN),
];

impl Mechanic for LaneRunner {
    fn id(&self) -> &'static str {
        "runner"
    }

    fn scene(&self) -> Scene {
        Scene::Track
    }

    fn reset(&mut self, _zone: &mut Zone) {
        self.runner = Runner::at_start();
        self.focus = START;
        self.top_speed = 0.0;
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
                Controls { left: i.just_pressed(a.left), right: i.just_pressed(a.right), jump: i.just_pressed(a.jump), slide: i.just_pressed(a.slide) }
            }
        };
        if self.runner.step(s.zone, &controls, &t, s.dt) {
            // Back at the start: not a distance run, and the camera goes with it.
            s.warp = true;
            self.focus = self.runner.walker.pos;
        }
        self.top_speed = self.top_speed.max(self.runner.walker.vel[2]);
        let k = ease(lag, s.dt);
        let w = self.runner.walker.pos;
        self.focus.iter_mut().zip(w).for_each(|(f, t)| *f += (t - *f) * k);
    }

    fn player(&self) -> Player {
        Player { pos: self.runner.walker.pos, on_box: self.runner.walker.on_box }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn draw(&self, d: &mut Draw<'_>) {
        // From behind and above, looking down the track.
        let [dist, height, fov] = self.view;
        let f = self.focus;
        d.rw.camera = CameraPose { eye: [f[0] * 0.7, (f[1] + height).max(MIN_EYE), f[2] - dist], target: [f[0] * 0.7, f[1] + 1.0, f[2] + 5.0], up: [0.0, 1.0, 0.0], fov_y_deg: fov };
        let w = &self.runner.walker;
        if w.duck {
            biped_sliding(d.rw, &d.paint, w.pos, w.yaw);
        } else {
            biped(d.rw, &d.paint, w.pos, w.yaw, w.stride, w.speed(), !w.grounded);
        }
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        let r = &self.runner;
        vec![("speed", r.walker.vel[2]), ("top_speed", self.top_speed), ("pace", r.pace), ("lane", r.lane as f32), ("sliding", if r.slide > 0.0 { 1.0 } else { 0.0 }), ("jumps", r.jumps as f32), ("slides", r.slides as f32), ("knocks", r.knocks as f32), ("laps", r.laps as f32)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn run(r: &mut Runner, z: &mut Zone, c: Controls, steps: u32) -> bool {
        let t = Run::default();
        let mut lapped = false;
        for k in 0..steps {
            lapped |= r.step(z, if k == 0 { &c } else { &RUN }, &t, DT);
            z.step(DT);
        }
        lapped
    }

    #[test]
    fn it_runs_by_itself_and_the_pace_rises_slowly() {
        let mut z = Zone::new(Scene::Track);
        let mut r = Runner::at_start();
        run(&mut r, &mut z, RUN, 60);
        assert!((r.walker.vel[2] - 7.15).abs() < 0.1 && r.walker.pos[2] > START_Z + 5.0, "{r:?}");
        assert!(r.pace > 7.1 && r.pace < 7.2 && r.knocks == 0, "{r:?}");
    }

    #[test]
    fn a_lane_change_is_a_short_glide_and_the_outer_lanes_are_the_last() {
        let mut z = Zone::new(Scene::Track);
        let mut r = Runner::at_start();
        run(&mut r, &mut z, LEFT, 10);
        assert!(r.lane == 0 && r.walker.pos[0] > 0.3 && r.walker.pos[0] < LANES[0] - 0.5, "on its way: {r:?}");
        run(&mut r, &mut z, RUN, 35);
        assert!((r.walker.pos[0] - LANES[0]).abs() < 0.05, "in the left lane: {r:?}");
        run(&mut r, &mut z, LEFT, 10);
        assert_eq!(r.lane, 0, "no lane further left");
        run(&mut r, &mut z, RIGHT, 1);
        run(&mut r, &mut z, RIGHT, 1);
        run(&mut r, &mut z, RIGHT, 75);
        assert!(r.lane == 2 && (r.walker.pos[0] - LANES[2]).abs() < 0.05, "in the right lane: {r:?}");
    }

    #[test]
    fn a_jump_clears_the_low_box_and_the_stack_costs_pace() {
        // The low box in the middle lane at z -58: jumped, it stays where it is.
        let mut z = Zone::new(Scene::Track);
        let mut r = Runner::at_start();
        run(&mut r, &mut z, RUN, 103);
        run(&mut r, &mut z, JUMP, 60);
        assert!(r.walker.pos[2] > -57.0 && r.jumps == 1 && r.knocks == 0 && z.moved() == 0, "over it: {r:?}, {} moved", z.moved());
        // On into the stack at z -44: it goes over and the pace falls, then comes back.
        let before = r.pace;
        let mut low = before;
        for _ in 0..90 {
            run(&mut r, &mut z, RUN, 1);
            low = low.min(r.pace);
        }
        assert!(r.knocks >= 1 && low < before - 1.5, "the stack cost pace: {before} down to {low}, {r:?}");
        run(&mut r, &mut z, RUN, 120);
        assert!(z.knocked() >= 1 && r.pace > low + 1.0, "{} knocked over, pace back to {}", z.knocked(), r.pace);
    }

    #[test]
    fn a_slide_passes_under_the_bar_that_stops_it_standing() {
        // The first bar is over the left and the middle lane at z -30.
        let pass = |slide: bool| {
            let mut z = Zone::new(Scene::Track);
            let mut r = Runner::at_start();
            r.walker.pos = [LANES[0], 0.0, -36.0];
            r.lane = 0;
            run(&mut r, &mut z, RUN, 20);
            run(&mut r, &mut z, if slide { SLIDE } else { RUN }, 90);
            r
        };
        let (stood, slid) = (pass(false), pass(true));
        assert!(stood.walker.pos[2] < -30.0 && stood.walker.vel[2] < 0.5 && stood.knocks >= 1, "standing, the bar stops it: {stood:?}");
        assert!(slid.walker.pos[2] > -27.0 && slid.slides == 1 && slid.knocks == 0, "sliding, it passes under: {slid:?}");
    }

    #[test]
    fn past_the_end_the_track_starts_again_with_every_box_back() {
        let mut z = Zone::new(Scene::Track);
        let mut r = Runner::at_start();
        r.walker.pos = [LANES[2], 0.0, END_Z - 3.0];
        r.lane = 2;
        z.bodies.apply_impulse(0, [0.0, 0.3, -58.0], [0.0, 0.0, 400.0]);
        for _ in 0..30 {
            z.step(DT);
        }
        assert!(z.moved() >= 1);
        assert!(run(&mut r, &mut z, RUN, 60), "it passed the end");
        assert!(r.laps == 1 && r.walker.pos[2] < START_Z + 5.0 && r.walker.pos[0] == LANES[2] && r.walker.vel[2] > 6.0, "{r:?}");
        assert_eq!(z.moved(), 0, "every box is back in place");
    }
}
