//! Hover vehicle: a craft that floats above the ground on springs and
//! drifts through its turns. The start of a hover racing game.
//!
//! * W thrusts, S brakes and backs up; A D or the left stick turn; Space
//!   boosts for a short time, then needs a moment before the next.
//! * Two lift cushions, one under each end, hold it at its ride height over
//!   the ground and the ramp: each is a spring, so it dips, rises and
//!   settles, and its nose comes up as it climbs.
//! * Nothing grips the ground: it turns on the spot, and at speed it keeps
//!   sliding the way it was going, so a turn is a drift.
//! * It knocks the free boxes it hits away and loses the speed it gives
//!   them; fixed blocks stop it.
//!
//! The craft is kinematic: a velocity over the ground, a height and a rise
//! for each cushion, and one sphere per cushion for the zone. Deterministic:
//! the fixed step only.

use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, Stick, TouchLayout};
use evani_physics::bodies::V3;
use evani_physics::collide::trig::{atan2, cos, sin};

use crate::camera::{Chase, FOV_Y, action, ease, wrap};
use crate::placeholder::{Frame, hover_craft};
use crate::telemetry::Player;
use crate::zone::Zone;
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// Where the craft starts: a long run-up to the boxes ahead (the point of
/// the ground under its middle).
pub const START: V3 = [0.0, 0.0, -22.0];
/// How far each cushion is from the middle (m).
pub const CUSHION_HALF: f32 = 1.2;
/// The least room the hull keeps over what is under it, however hard it
/// lands (m).
pub const CLEARANCE: f32 = 0.2;

/// The hover craft's actions.
#[derive(Debug, Clone, Copy)]
pub struct Actions {
    pub turn: ActionId,
    pub thrust: ActionId,
    pub brake: ActionId,
    pub boost: ActionId,
}

/// The hover craft's values, as numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glide {
    /// The fans' push ahead and back (m/s2).
    pub thrust: f32,
    pub reverse: f32,
    /// Share of its speed the air takes each second: the top speed is the
    /// thrust over this.
    pub drag: f32,
    /// Share of its sideways slide lost each second (low: a long drift). At
    /// 1.0 a quarter turn at full speed with the thrust off leaves 53% of
    /// the speed as slide (at 1.2 it was 49%: under half was no drift to
    /// speak of).
    pub grip: f32,
    /// How fast it turns (rad/s).
    pub turn: f32,
    /// The height its hull rides at (m), how stiff its cushions are (1/s2)
    /// and how fast its bobbing dies down (1/s).
    pub ride: f32,
    pub spring: f32,
    pub damper: f32,
    /// The pull down (m/s2).
    pub gravity: f32,
    /// The boost: this many times the thrust, for this long (s), then this
    /// long before the next (s).
    pub boost: f32,
    pub boost_time: f32,
    pub boost_wait: f32,
    /// Its weight against the boxes (kg).
    pub mass: f32,
}

impl Default for Glide {
    fn default() -> Self {
        Self { thrust: 12.0, reverse: 6.0, drag: 0.6, grip: 1.0, turn: 2.0, ride: 0.7, spring: 60.0, damper: 6.0, gravity: 18.0, boost: 2.5, boost_time: 1.2, boost_wait: 3.0, mass: 600.0 }
    }
}

/// The hover craft's values, as live parameters.
#[derive(Debug, Clone, Copy)]
pub struct Tune {
    thrust: F32Param,
    reverse: F32Param,
    drag: F32Param,
    grip: F32Param,
    turn: F32Param,
    ride: F32Param,
    spring: F32Param,
    damper: F32Param,
    gravity: F32Param,
    boost: F32Param,
    boost_time: F32Param,
    boost_wait: F32Param,
    mass: F32Param,
    cam_distance: F32Param,
    cam_height: F32Param,
    cam_lag: F32Param,
    fov: F32Param,
}

impl Tune {
    fn values(&self, r: &ParamRegistry) -> Glide {
        Glide {
            thrust: r.f32(self.thrust),
            reverse: r.f32(self.reverse),
            drag: r.f32(self.drag),
            grip: r.f32(self.grip),
            turn: r.f32(self.turn),
            ride: r.f32(self.ride),
            spring: r.f32(self.spring),
            damper: r.f32(self.damper),
            gravity: r.f32(self.gravity),
            boost: r.f32(self.boost),
            boost_time: r.f32(self.boost_time),
            boost_wait: r.f32(self.boost_wait),
            mass: r.f32(self.mass),
        }
    }
}

/// What the pilot (or the script) asks of the craft this step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Controls {
    /// -1 (left) to 1 (right).
    pub turn: f32,
    /// 0 to 1.
    pub thrust: f32,
    pub brake: f32,
    /// The boost button went down this step.
    pub boost: bool,
}

/// The hover craft.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Craft {
    /// Its middle over the ground (x, z) (m).
    pub pos: [f32; 2],
    /// Its heading.
    pub yaw: f32,
    /// Its velocity over the ground, (x, z) (m/s).
    pub vel: [f32; 2],
    /// The hull's height at the front and the rear cushion (m), and how
    /// fast each rises.
    pub height: [f32; 2],
    pub rise: [f32; 2],
    /// Each cushion is pressed on something.
    pub lifted: [bool; 2],
    /// The free box a cushion rests on.
    pub on_box: Option<usize>,
    /// Seconds of boost left, and seconds until the next may start.
    pub boost: f32,
    pub boost_wait: f32,
    /// Boosts made.
    pub boosts: u32,
    /// Its lean as drawn (radians).
    pub lean: f32,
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

impl Craft {
    /// Hovering at rest over `pos`, heading `yaw`, at ride height `ride`.
    pub fn at(pos: V3, yaw: f32, ride: f32) -> Self {
        Self { pos: [pos[0], pos[2]], yaw, vel: [0.0; 2], height: [pos[1] + ride; 2], rise: [0.0; 2], lifted: [true; 2], on_box: None, boost: 0.0, boost_wait: 0.0, boosts: 0, lean: 0.0 }
    }

    /// Its speed along its heading (m/s; negative backing up).
    pub fn forward_speed(&self) -> f32 {
        self.vel[0] * sin(self.yaw) + self.vel[1] * cos(self.yaw)
    }

    /// Its slide across its heading (m/s).
    pub fn slide(&self) -> f32 {
        (self.vel[0] * cos(self.yaw) - self.vel[1] * sin(self.yaw)).abs()
    }

    /// The hull's middle in the world.
    pub fn place(&self) -> V3 {
        [self.pos[0], (self.height[0] + self.height[1]) * 0.5, self.pos[1]]
    }

    /// Nose up (radians), from the two cushions' heights.
    pub fn pitch(&self) -> f32 {
        atan2(self.height[0] - self.height[1], CUSHION_HALF * 2.0)
    }

    /// One fixed step.
    pub fn step(&mut self, zone: &mut Zone, c: &Controls, t: &Glide, dt: f32) {
        let (turn, thrust, brake) = (c.turn.clamp(-1.0, 1.0), c.thrust.clamp(0.0, 1.0), c.brake.clamp(0.0, 1.0));
        // The boost: a press starts one when the last is over and waited out.
        if c.boost && self.boost <= 0.0 && self.boost_wait <= 0.0 {
            self.boost = t.boost_time;
            self.boost_wait = t.boost_time + t.boost_wait;
            self.boosts += 1;
        }
        let boosting = self.boost > 0.0;
        self.boost = (self.boost - dt).max(0.0);
        self.boost_wait = (self.boost_wait - dt).max(0.0);
        // It turns whether it moves or not: nothing holds it to the ground.
        self.yaw = wrap(self.yaw - turn * t.turn * dt);
        let (f, left) = ([sin(self.yaw), cos(self.yaw)], [cos(self.yaw), -sin(self.yaw)]);
        let mut fwd = self.vel[0] * f[0] + self.vel[1] * f[1];
        let mut lat = self.vel[0] * left[0] + self.vel[1] * left[1];
        // Thrust along the new heading (the boost pushes on its own); the
        // brake stops it, then backs it up.
        fwd += t.thrust * if boosting { t.boost } else { thrust } * dt;
        if brake > 0.0 {
            fwd = if fwd > 0.5 { toward_zero(fwd, t.thrust * 1.5 * brake * dt) } else { fwd - t.reverse * brake * dt };
        }
        fwd -= fwd * ease(t.drag, dt);
        // What it was doing sideways it mostly keeps: the drift.
        lat -= lat * ease(t.grip, dt);
        self.vel = [f[0] * fwd + left[0] * lat, f[1] * fwd + left[1] * lat];
        self.pos[0] += self.vel[0] * dt;
        self.pos[1] += self.vel[1] * dt;

        // The cushions: each end falls, and is pushed up by how far its
        // cushion is pressed into what is under it. A cushion reaches the
        // ride height plus the dip that carries the craft's weight, so at
        // rest the hull sits at the ride height.
        let reach = t.ride + t.gravity / t.spring.max(1.0);
        let mut shift = [0.0f32; 2];
        self.on_box = None;
        for (k, side) in [1.0f32, -1.0].into_iter().enumerate() {
            let at = [self.pos[0] + f[0] * CUSHION_HALF * side, self.height[k], self.pos[1] + f[1] * CUSHION_HALF * side];
            let mut c3 = at;
            let touch = zone.stand(&mut c3, reach, [self.vel[0], self.rise[k], self.vel[1]], t.mass * 0.5);
            let pressed = c3[1] - at[1];
            self.lifted[k] = pressed > 0.0;
            let mut pull = -t.gravity;
            if pressed > 0.0 {
                pull += t.spring * pressed - t.damper * self.rise[k];
                self.on_box = self.on_box.or(touch.on_box);
            }
            self.rise[k] += pull * dt;
            self.height[k] += self.rise[k] * dt;
            // Landed harder than the cushion can take: the hull stops short of the surface.
            let floor = c3[1] - reach + CLEARANCE;
            if pressed > 0.0 && self.height[k] < floor {
                self.height[k] = floor;
                self.rise[k] = self.rise[k].max(0.0);
            }
            shift[0] += (c3[0] - at[0]) * 0.5;
            shift[1] += (c3[2] - at[2]) * 0.5;
            // What it pushed pushes back (half its weight is on each cushion); it stops against a wall.
            let into = (self.vel[0] * touch.wall[0] + self.vel[1] * touch.wall[2]).min(0.0);
            self.vel[0] += touch.recoil[0] * 0.5 - touch.wall[0] * into;
            self.vel[1] += touch.recoil[2] * 0.5 - touch.wall[2] * into;
        }
        self.pos[0] += shift[0];
        self.pos[1] += shift[1];
        // As drawn: it leans into the turn, more the faster it slides.
        let want = (turn * 0.12 + (self.vel[0] * left[0] + self.vel[1] * left[1]) * 0.02).clamp(-0.4, 0.4);
        self.lean += (want - self.lean) * ease(6.0, dt);
    }
}

/// The starter's state.
pub struct Hover {
    actions: Actions,
    tune: Tune,
    pub craft: Craft,
    pub cam: Chase,
    view: [f32; 3],
    top_speed: f32,
    most_slide: f32,
}

/// The touch layout: a turning stick on the left; Thrust, Brake and Boost
/// on the right; the pause button.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::horizontal("turn", "turn").at(Anchor::BottomLeft, 8.0, 16.0).label("Turn"))
        .button(Button::hold("thrust", "thrust", "Go").primary().at(Anchor::BottomRight, 4.0, 6.0))
        .button(Button::hold("brake", "brake", "Brake").at(Anchor::BottomRight, 20.0, 6.0))
        .button(Button::tap("boost", "boost", "Boost").at(Anchor::BottomRight, 4.0, 28.0))
        .pause("pause")
}

/// Register the starter under `prefix` (parameters `<prefix>.hover.*`).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Hover, PluginError> {
    let actions = Actions {
        turn: action(kit, ActionDef::axis("turn", &["keys:KeyA/KeyD", "keys:ArrowLeft/ArrowRight", "pad:axis:0"]), "Turn left and right.")?,
        thrust: action(kit, ActionDef::button("thrust", &["key:KeyW", "key:ArrowUp", "pad:button:7"]), "Thrust.")?,
        brake: action(kit, ActionDef::button("brake", &["key:KeyS", "key:ArrowDown", "pad:button:6"]), "Brake, then back up.")?,
        boost: action(kit, ActionDef::button("boost", &["key:Space", "pad:button:0"]), "Boost: more thrust for a short time.")?,
    };
    kit.touch_controls(touch_layout())?;
    let d = Glide::default();
    let p = |n: &str| format!("{prefix}.hover.{n}");
    let tune = Tune {
        thrust: kit.param_f32(ParamDef::f32(&p("thrust"), d.thrust).range(1.0, 60.0).unit("m/s2").describe("The fans' push ahead (the top speed is this over the drag)"))?,
        reverse: kit.param_f32(ParamDef::f32(&p("reverse_thrust"), d.reverse).range(0.0, 60.0).unit("m/s2").describe("The fans' push backing up"))?,
        drag: kit.param_f32(ParamDef::f32(&p("drag"), d.drag).range(0.05, 5.0).unit("1/s").describe("Share of its speed the air takes each second"))?,
        grip: kit.param_f32(ParamDef::f32(&p("side_grip"), d.grip).range(0.0, 20.0).unit("1/s").describe("Share of its sideways slide lost each second (lower: a longer drift)"))?,
        turn: kit.param_f32(ParamDef::f32(&p("turn_rate"), d.turn).range(0.2, 6.0).unit("rad/s").describe("How fast it turns"))?,
        ride: kit.param_f32(ParamDef::f32(&p("ride_height"), d.ride).range(0.3, 3.0).unit("m").describe("The height its hull rides at"))?,
        spring: kit.param_f32(ParamDef::f32(&p("spring"), d.spring).range(10.0, 400.0).unit("1/s2").describe("How stiff its lift cushions are (higher: a harder ride)"))?,
        damper: kit.param_f32(ParamDef::f32(&p("damper"), d.damper).range(0.0, 40.0).unit("1/s").describe("How fast its bobbing dies down"))?,
        gravity: kit.param_f32(ParamDef::f32(&p("gravity"), d.gravity).range(1.0, 60.0).unit("m/s2").describe("The pull down on the craft"))?,
        boost: kit.param_f32(ParamDef::f32(&p("boost"), d.boost).range(1.0, 6.0).unit("x").describe("The boost's thrust, as a multiple of the fans'"))?,
        boost_time: kit.param_f32(ParamDef::f32(&p("boost_time"), d.boost_time).range(0.1, 5.0).unit("s").describe("How long a boost lasts"))?,
        boost_wait: kit.param_f32(ParamDef::f32(&p("boost_wait"), d.boost_wait).range(0.0, 20.0).unit("s").describe("The wait from the end of one boost to the next"))?,
        mass: kit.param_f32(ParamDef::f32(&p("mass"), d.mass).range(50.0, 5000.0).unit("kg").describe("Its weight against the boxes it hits"))?,
        cam_distance: kit.param_f32(ParamDef::f32(&p("cam_distance"), 8.5).range(2.0, 30.0).unit("m").describe("How far behind the chase camera sits"))?,
        cam_height: kit.param_f32(ParamDef::f32(&p("cam_height"), 3.0).range(0.5, 15.0).unit("m").describe("How high the chase camera sits"))?,
        cam_lag: kit.param_f32(ParamDef::f32(&p("cam_lag"), 3.0).range(0.5, 30.0).unit("1/s").describe("How fast the camera swings round behind the craft (lower: the drift shows more)"))?,
        fov: kit.param_f32(ParamDef::f32(&p("fov_y"), FOV_Y).range(20.0, 100.0).unit("deg").describe("The vertical field of view"))?,
    };
    Ok(Hover { actions, tune, craft: Craft::at(START, 0.0, d.ride), cam: Chase::behind(START, 0.0), view: [8.5, 3.0, FOV_Y], top_speed: 0.0, most_slide: 0.0 })
}

const IDLE: Controls = Controls { turn: 0.0, thrust: 0.0, brake: 0.0, boost: false };
const GO: Controls = Controls { thrust: 1.0, ..IDLE };
const BRAKE: Controls = Controls { brake: 1.0, ..IDLE };

/// The automatic run: it hovers a moment on its springs; a boost down the
/// lane into the low box and the tall box (the low one is shoved on, the
/// tall one goes over); the brake; a quarter turn to the left with the
/// thrust off, which it drifts through, sliding on sideways into the
/// pyramid; thrust out of the turn across the open ground; then the brake,
/// to a stop well inside the zone. (The first script kept the thrust on
/// through its turn at 25 m/s and slid into the zone's far edge: the zone
/// is 60 m across.)
const SCRIPT: &[(u32, Controls)] = &[(20, IDLE), (1, Controls { boost: true, ..GO }), (71, GO), (20, IDLE), (25, BRAKE), (TURN_STEPS, Controls { turn: -1.0, ..IDLE }), (60, GO), (60, IDLE), (18, BRAKE), (60, IDLE)];
/// The script's turn: a quarter turn at the turn rate (2 rad/s for 47 steps).
const TURN_STEPS: u32 = 47;
/// The script's step the turn starts on, and the step it is over.
pub const TURN_AT: (u32, u32) = (20 + 1 + 71 + 20 + 25, 20 + 1 + 71 + 20 + 25 + TURN_STEPS);

impl Mechanic for Hover {
    fn id(&self) -> &'static str {
        "hover"
    }

    fn reset(&mut self, _zone: &mut Zone) {
        self.craft = Craft::at(START, 0.0, Glide::default().ride);
        self.cam = Chase::behind(START, 0.0);
        self.top_speed = 0.0;
        self.most_slide = 0.0;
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
                Controls { turn: i.value(a.turn), thrust: i.value(a.thrust), brake: i.value(a.brake), boost: i.just_pressed(a.boost) }
            }
        };
        self.craft.step(s.zone, &controls, &t, s.dt);
        self.top_speed = self.top_speed.max(self.craft.forward_speed());
        self.most_slide = self.most_slide.max(self.craft.slide());
        let p = self.craft.place();
        self.cam.follow([p[0], p[1] - t.ride, p[2]], self.craft.yaw, lag, s.dt);
    }

    fn player(&self) -> Player {
        Player { pos: self.craft.place(), on_box: self.craft.on_box }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn draw(&self, d: &mut Draw<'_>) {
        d.rw.camera = self.cam.pose(self.view[0], self.view[1], self.view[2]);
        let c = &self.craft;
        let p = c.place();
        hover_craft(d.rw, &d.paint, &Frame::tilted(p, c.yaw, c.pitch(), c.lean), d.zone.floor_under(p));
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        let c = &self.craft;
        vec![("top_speed", self.top_speed), ("speed", c.forward_speed()), ("slide", c.slide()), ("most_slide", self.most_slide), ("heading", c.yaw), ("height", c.place()[1]), ("boosts", c.boosts as f32)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::Scene;

    const DT: f32 = 1.0 / 60.0;

    /// An open corner of the zone, away from every box.
    const OPEN: V3 = [18.0, 0.0, -27.0];

    fn fly(c: &mut Craft, z: &mut Zone, k: Controls, seconds: f32) {
        let t = Glide::default();
        for n in 0..(seconds * 60.0) as u32 {
            // A boost is one press.
            let k = if n > 0 { Controls { boost: false, ..k } } else { k };
            c.step(z, &k, &t, DT);
            z.step(DT);
        }
    }

    #[test]
    fn springs_hold_it_at_its_ride_height_over_the_ground_and_the_ramp() {
        let t = Glide::default();
        let mut z = Zone::new(Scene::Shared);
        // Dropped from a metre up: it dips under its ride height, comes back and settles on it.
        let mut c = Craft::at([OPEN[0], 1.0, OPEN[2]], 0.0, t.ride);
        let mut low = f32::MAX;
        for _ in 0..300 {
            c.step(&mut z, &IDLE, &t, DT);
            low = low.min(c.place()[1]);
        }
        assert!(low < t.ride - 0.05 && low >= CLEARANCE - 1e-3, "it dipped on its springs, never to the ground: {low}");
        assert!((c.place()[1] - t.ride).abs() < 0.01 && c.rise[0].abs() < 0.01, "and settled at its ride height: {c:?}");
        // Up the ramp (it rises 2 m over 8 m from z 6 to 14 at x -10): its nose comes up, and half
        // way it rides about its ride height above the slope.
        let mut c = Craft::at([-10.0, 0.0, 0.0], 0.0, t.ride);
        let mut nose_up = 0.0f32;
        let mut over_slope = None;
        for _ in 0..600 {
            c.step(&mut z, &Controls { thrust: 0.35, ..IDLE }, &t, DT);
            nose_up = nose_up.max(c.pitch());
            if over_slope.is_none() && c.pos[1] >= 10.0 {
                over_slope = Some(c.place()[1] - (c.pos[1] - 6.0) * 0.25);
            }
            // Both cushions on the platform (z 14 to 18).
            if c.pos[1] >= 15.6 {
                break;
            }
        }
        let over = over_slope.unwrap();
        assert!(nose_up > 0.12, "nose up on the ramp: {nose_up}");
        assert!((over - t.ride).abs() < 0.3, "over the slope by about its ride height: {over}");
        assert!(c.pos[1] >= 15.6 && (c.place()[1] - 2.0 - t.ride).abs() < 0.3, "and on up to the platform, 2 m up: {c:?}");
    }

    #[test]
    fn it_turns_on_the_spot_and_keeps_its_slide_through_a_turn() {
        let mut z = Zone::new(Scene::Shared);
        let mut c = Craft::at(OPEN, 0.0, 0.7);
        fly(&mut c, &mut z, Controls { turn: 1.0, ..IDLE }, 0.5);
        assert!(c.yaw < -0.9 && c.pos == [OPEN[0], OPEN[2]], "it turned where it stood: {c:?}");
        // At speed, a quarter turn with the thrust off: it now points across the way it goes.
        let mut c = Craft::at([-24.0, 0.0, -26.0], 0.0, 0.7);
        fly(&mut c, &mut z, GO, 1.5);
        let speed = c.forward_speed();
        fly(&mut c, &mut z, Controls { turn: 1.0, ..IDLE }, 0.785);
        assert!(speed > 10.0 && c.slide() > speed * 0.5, "it slides on sideways: {} m/s of slide after {speed} m/s ahead", c.slide());
        assert!(c.vel[1] > c.vel[0].abs(), "still going mostly the old way (+z): {:?}", c.vel);
        // The slide dies away, slowly.
        fly(&mut c, &mut z, IDLE, 3.0);
        assert!(c.slide() < 1.0, "{}", c.slide());
    }

    #[test]
    fn a_boost_adds_thrust_for_a_short_time_then_has_to_wait() {
        let run = |boost: bool| {
            let mut z = Zone::new(Scene::Shared);
            let mut c = Craft::at(OPEN, 0.0, 0.7);
            fly(&mut c, &mut z, Controls { boost, ..GO }, 1.0);
            c
        };
        let (plain, boosted) = (run(false), run(true));
        assert!(boosted.forward_speed() > plain.forward_speed() * 1.6 && boosted.boosts == 1, "{} against {}", boosted.forward_speed(), plain.forward_speed());
        // Pressed again at once: nothing; after the boost and the wait: a second one.
        let mut z = Zone::new(Scene::Shared);
        let mut c = boosted;
        c.pos = [OPEN[0], OPEN[2]];
        c.vel = [0.0; 2];
        fly(&mut c, &mut z, Controls { boost: true, ..IDLE }, 0.1);
        assert_eq!(c.boosts, 1, "not while one lasts");
        fly(&mut c, &mut z, IDLE, 3.5);
        fly(&mut c, &mut z, Controls { boost: true, ..IDLE }, 0.1);
        assert_eq!(c.boosts, 2, "{c:?}");
    }

    #[test]
    fn it_knocks_boxes_over_and_a_fixed_block_stops_it() {
        // Down the lane through the low box, the tall box and the pyramid.
        let mut z = Zone::new(Scene::Shared);
        let mut c = Craft::at([0.0, 0.0, -12.0], 0.0, 0.7);
        fly(&mut c, &mut z, GO, 3.0);
        for _ in 0..180 {
            z.step(DT);
        }
        assert!(z.knocked() >= 2 && z.moved() >= 3, "knocked {} moved {}", z.knocked(), z.moved());
        // Into the side of the tallest step (x 7.5 to 10.5 at z 5), from the +x side.
        let mut c = Craft::at([16.0, 0.0, 5.0], -core::f32::consts::FRAC_PI_2, 0.7);
        fly(&mut c, &mut z, GO, 2.0);
        assert!(c.pos[0] > 10.5 + CUSHION_HALF && c.forward_speed() < 1.0, "{c:?}");
    }
}
